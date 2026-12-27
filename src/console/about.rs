use ferrum_files::FilesConfig;
use ferrum_tenancy::Tenancy;
use laravel::config::Config;
use laravel::console::{Console, command};

use crate::config::api::Api;
use crate::config::backup::Backup;
use crate::config::features::InstallationFeatures;
use crate::config::services::Sentry;
use crate::config::toggles::Toggles;

/// Resume esta instalación: entorno, drivers, toggles y servicios. No imprime secretos.
#[command("about")]
async fn about(console: &mut Console) {
    let config = laravel::config();

    console.table(["Aplicación", ""], application(&config));
    console.table(["Toggle", "Estado"], toggles(&config));
    console.table(["Servicio", "Estado"], services(&config));
}

fn application(config: &Config) -> Vec<[String; 2]> {
    vec![
        ["Nombre".into(), config.app.name.clone()],
        ["Versión".into(), env!("CARGO_PKG_VERSION").into()],
        ["Entorno".into(), config.app.env.to_string()],
        ["Debug".into(), state(config.app.debug)],
        ["URL".into(), config.app.url.clone()],
        ["Base de datos".into(), config.database.default.clone()],
        ["Caché".into(), config.cache.default.clone()],
        ["Cola".into(), config.queue.default.clone()],
        ["Correo".into(), config.mail.default.clone()],
    ]
}

fn toggles(config: &Config) -> Vec<[String; 2]> {
    config
        .section::<Toggles>()
        .entries()
        .into_iter()
        .chain([
            ("API_DOCS", config.section::<Api>().docs),
            ("TENANCY_ENABLED", config.section::<Tenancy>().enabled),
        ])
        .map(|(variable, enabled)| [variable.into(), state(enabled)])
        .collect()
}

fn services(config: &Config) -> Vec<[String; 2]> {
    let toggles = config.section::<Toggles>();
    let features = config.section::<InstallationFeatures>().entries();
    let sentry = config.section::<Sentry>().dsn.as_deref().unwrap_or_default();
    let when = |enabled: bool, detail: &str| if enabled { detail.into() } else { state(false) };

    vec![
        [
            "Copias de seguridad".into(),
            when(
                toggles.backup,
                if config.section::<Backup>().archive_password().is_some() {
                    "zip cifrado"
                } else {
                    "zip SIN cifrar"
                },
            ),
        ],
        [
            "Archivos".into(),
            when(
                toggles.files,
                &format!("disco {}", config.section::<FilesConfig>().disk),
            ),
        ],
        [
            "Licencia".into(),
            format!(
                "{} de {} características",
                features.iter().filter(|(_, enabled)| *enabled).count(),
                features.len()
            ),
        ],
        [
            "Sentry".into(),
            if sentry.is_empty() {
                "sin DSN"
            } else {
                "DSN configurado"
            }
            .into(),
        ],
    ]
}

fn state(enabled: bool) -> String {
    if enabled { "encendido" } else { "apagado" }.into()
}
