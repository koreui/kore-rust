use std::collections::BTreeMap;

use laravel::config::Config;
use laravel::container::{Container, Registrar};
use laravel::context;
use laravel::event::Event as Dispatched;
use laravel::foundation::ServiceProvider;
use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel::schedule::TaskResult;
use laravel::schedule::events::ScheduledTaskFinished;
use sentry::protocol::{
    Envelope, Event, Exception, Frame, Level, MonitorCheckIn, MonitorCheckInStatus, MonitorConfig, MonitorSchedule,
    Stacktrace,
};
use sentry::types::Dsn;
use sentry::{ClientInitGuard, ClientOptions};

use crate::config::services::Sentry;

const REQUEST: &str = "sentry.request";

/// Envía a Sentry los errores 5xx y un aviso por cada tarea de la agenda. Sin `SENTRY_DSN` no
/// registra nada.
pub struct SentryProvider;

impl ServiceProvider for SentryProvider {
    fn register(&self, app: &mut Registrar) {
        let Some(dsn) = dsn(app.config()) else {
            return;
        };

        let options = options(app.config(), dsn);
        // El contenedor guarda la sesión para que lo pendiente se envíe antes de salir...
        app.singleton(move |_| {
            let options = options.clone();
            async move { Ok(sentry::init(options)) }
        });
        app.errors().capture_backtraces(true).report_all(|error| {
            sentry::capture_event(event(error));
        });
        app.events()
            .listen(async |finished: Dispatched<ScheduledTaskFinished>| {
                check_in(&finished.result);
            });
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        if dsn(app.config()).is_some() {
            app.resolve::<ClientInitGuard>().await?;
        }

        Ok(())
    }
}

/// Apunta la petición para que un error diga cuál falló. Viaja también a los trabajos que encole.
/// Sólo el patrón de la ruta: la dirección real puede llevar datos personales o enlaces firmados.
#[middleware]
pub async fn remember_request(request: Request, next: Next) -> Response {
    let route = request.current_route().map(|route| route.uri().to_owned());
    let tags: BTreeMap<&str, String> = [
        ("http.method", Some(request.method().to_string())),
        ("http.route", route),
        ("request_id", request.id().map(str::to_owned)),
    ]
    .into_iter()
    .filter_map(|(name, value)| Some((name, value?)))
    .collect();

    context::add_hidden(REQUEST, tags);

    next.run(request).await
}

/// Un DSN mal escrito no impide arrancar, pero se dice.
fn dsn(config: &Config) -> Option<&str> {
    let dsn = config.section::<Sentry>().dsn.as_deref()?.trim();

    if dsn.is_empty() {
        return None;
    }

    if let Err(error) = dsn.parse::<Dsn>() {
        tracing::warn!(%error, "SENTRY_DSN no es válido: no se enviarán errores");

        return None;
    }

    Some(dsn)
}

fn options(config: &Config, dsn: &str) -> ClientOptions {
    let sentry = config.section::<Sentry>();
    let filled = |value: &Option<String>| value.clone().filter(|value| !value.is_empty());

    ClientOptions::new()
        .dsn(dsn)
        .environment(filled(&sentry.environment).unwrap_or_else(|| config.app.env.to_string()))
        .maybe_release(
            filled(&sentry.release)
                .map(Into::into)
                .or_else(|| sentry::release_name!()),
        )
        .sample_rate(sentry.sample_rate)
        .send_default_pii(false)
}

fn event(error: &laravel::Error) -> Event<'static> {
    let frames = error
        .frames()
        .into_iter()
        .map(|frame| Frame {
            function: frame.function,
            filename: frame.file,
            lineno: frame.line.map(Into::into),
            colno: frame.column.map(Into::into),
            in_app: Some(frame.in_app),
            ..Frame::default()
        })
        // Sentry las quiere de la más antigua a la más reciente...
        .rev()
        .collect();

    Event {
        level: Level::Error,
        tags: context::get_hidden::<BTreeMap<String, String>>(REQUEST).unwrap_or_default(),
        exception: vec![Exception {
            ty: "laravel::Error".into(),
            value: Some(format!("{error:#}")),
            stacktrace: Some(Stacktrace {
                frames,
                ..Stacktrace::default()
            }),
            ..Exception::default()
        }]
        .into(),
        ..Event::default()
    }
}

/// Un solo aviso al terminar basta: si la agenda se para o una tarea se cuelga, Sentry echa en falta
/// el que tocaba.
fn check_in(result: &TaskResult) {
    let Some(client) = sentry::Hub::current().client() else {
        return;
    };

    let check_in = MonitorCheckIn {
        check_in_id: sentry::types::Uuid::new_v4(),
        monitor_slug: slug(&result.task.name),
        status: if result.succeeded() {
            MonitorCheckInStatus::Ok
        } else {
            MonitorCheckInStatus::Error
        },
        environment: client.options().environment.as_deref().map(str::to_owned),
        duration: Some(result.duration.as_secs_f64()),
        monitor_config: MonitorSchedule::from_crontab(&result.task.expression)
            .ok()
            .map(|schedule| MonitorConfig {
                schedule,
                checkin_margin: Some(5),
                max_runtime: None,
                timezone: Some("UTC".into()),
                failure_issue_threshold: None,
                recovery_threshold: None,
            }),
    };

    client.send_envelope(Envelope::from(check_in));
}

/// Sentry admite minúsculas, dígitos, guiones y 50 caracteres.
fn slug(name: &str) -> String {
    let slug = name
        .to_ascii_lowercase()
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join("-");

    slug.chars().take(50).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[laravel::test(app = crate::testing::create)]
    async fn an_error_says_which_request_failed(app: laravel::Application) {
        app.scope(async || {
            context::add_hidden(REQUEST, BTreeMap::from([("http.route", "/users/{user}")]));
            let event = event(&laravel::Error::msg("fallo"));

            assert_eq!(event.tags["http.route"], "/users/{user}");
        })
        .await;
    }

    #[test]
    fn a_task_name_becomes_a_monitor_slug() {
        assert_eq!(slug("queue:flush --hours=168"), "queue-flush-hours-168");
    }
}
