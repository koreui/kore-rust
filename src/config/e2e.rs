//! Las salvaguardas del módulo E2e. Sus rutas crean usuarios y abren sesiones sin contraseña, así
//! que `E2E_HARNESS` no basta: hacen falta también un entorno conocido y una base de pruebas.

use laravel::config::app::Environment;
use laravel::config::database::{ConnectionConfig, Database, Host, Source};
use laravel::config::mail::MailerConfig;
use laravel::config::{Config, Section};

use super::toggles::Toggles;

/// El mailer que escribe en el buzón de la suite. Sólo existe con el harness abierto: con
/// `MAIL_MAILER=e2e` y alguna salvaguarda cerrada, la aplicación no arranca.
pub const MAILER: &str = "e2e";

/// Es una constante para que nadie la amplíe desde un `.env`.
const ENVIRONMENTS: &[&str] = &["e2e", "testing", "local"];

#[derive(Debug, Clone, Section)]
pub struct E2e {
    /// Dónde escribe los correos el mailer `e2e`, desde la raíz del proyecto.
    #[env("E2E_MAILBOX", default = "storage/logs/e2e-mail.jsonl")]
    pub mailbox: String,
}

/// Lo que impide abrir el harness a pesar de `E2E_HARNESS=true`.
#[derive(Debug, Clone)]
pub struct HarnessLocks {
    pub closed: Vec<String>,
}

/// Apaga `E2E_HARNESS` si falta cualquiera de las otras dos condiciones. El resto de la aplicación
/// sólo pregunta por el toggle.
pub(super) fn enforce(config: &mut Config) {
    let mut closed = Vec::new();

    if config.section::<Toggles>().e2e_harness {
        closed = closed_locks(&config.app.env, &config.database);

        if closed.is_empty() {
            config.mail.add_mailer(MAILER, MailerConfig::custom(MAILER));
        } else {
            config.section_mut::<Toggles>().e2e_harness = false;
        }
    }

    config.set(HarnessLocks { closed });
}

fn closed_locks(environment: &Environment, database: &Database) -> Vec<String> {
    let mut closed = Vec::new();

    if !ENVIRONMENTS.contains(&environment.as_str()) {
        closed.push(format!(
            "APP_ENV es «{environment}» y sólo valen {}.",
            ENVIRONMENTS.join(", ")
        ));
    }

    let names = database
        .connections
        .get(&database.default)
        .map(database_names)
        .unwrap_or_default();

    if names.is_empty() || !names.iter().all(|name| is_test_database(name)) {
        closed.push(format!(
            "La base «{}» no parece de pruebas: su nombre debe contener «e2e» o «test».",
            names.join(", ")
        ));
    }

    closed
}

/// La base de la conexión por defecto.
pub fn database_name(database: &Database) -> String {
    database
        .connections
        .get(&database.default)
        .and_then(|connection| database_names(connection).into_iter().next())
        .unwrap_or_default()
}

/// Todas las bases que puede tocar la conexión: la suya y las de `DB_WRITE_URL` y `DB_READ_URL`.
fn database_names(connection: &ConnectionConfig) -> Vec<String> {
    let source = match &connection.source {
        Source::Url(url) => name_in_url(url),
        Source::Postgres(options) => options.database.clone().unwrap_or_default(),
        _ => String::new(),
    };

    let endpoints = [&connection.write, &connection.read]
        .into_iter()
        .flatten()
        .flat_map(|endpoint| &endpoint.hosts)
        .filter_map(|host| match host {
            Host::Url(url) => Some(name_in_url(url)),
            Host::Address(_) => None,
        });

    std::iter::once(source).chain(endpoints).collect()
}

/// `?dbname=` manda sobre la ruta de la URL.
fn name_in_url(url: &str) -> String {
    let (address, query) = url.split_once('?').unwrap_or((url, ""));

    if let Some(name) = query.split('&').find_map(|pair| pair.strip_prefix("dbname=")) {
        return name.to_owned();
    }

    address
        .split_once("://")
        .and_then(|(_, rest)| rest.split_once('/'))
        .map(|(_, name)| name.to_owned())
        .unwrap_or_default()
}

fn is_test_database(name: &str) -> bool {
    let name = name.to_lowercase();

    name.contains("e2e") || name.contains("test")
}

#[cfg(test)]
mod tests {
    use laravel::config::database::Endpoint;

    use super::*;

    fn connected_to(url: &str) -> Database {
        let mut database = Database::default();
        let name = database.default.clone();
        database.add_connection(name, ConnectionConfig::new(url));

        database
    }

    fn closed(environment: &str, url: &str) -> Vec<String> {
        closed_locks(&environment.parse().expect("parsing never fails"), &connected_to(url))
    }

    #[test]
    fn known_environments_with_a_test_database_are_allowed() {
        for environment in ENVIRONMENTS {
            for database in [
                "kore_rust_e2e",
                "kore_rust_testing",
                "KORE_RUST_E2E",
                "test?sslmode=disable",
            ] {
                let url = format!("postgres://app:secret@db.internal:5432/{database}");

                assert_eq!(closed(environment, &url), Vec::<String>::new(), "{environment} {url}");
            }
        }
    }

    #[test]
    fn any_other_environment_is_refused() {
        for environment in ["production", "staging", "preview", "Local", ""] {
            let closed = closed(environment, "postgres://app@db/kore_rust_e2e");

            assert_eq!(closed.len(), 1, "{environment}");
            assert!(closed[0].contains(&format!("«{environment}»")), "{closed:?}");
        }
    }

    #[test]
    fn only_the_name_of_the_database_counts() {
        for url in [
            "postgres://app@db/kore_rust",
            "postgres://test:test@test.internal/kore_rust",
            "postgres://app@db/kore_rust?application_name=e2e",
            "postgres://app@db/kore_rust_e2e?dbname=kore_rust",
            "postgres://app@test",
            "postgres://app@db/",
            "",
        ] {
            assert_eq!(closed("e2e", url).len(), 1, "{url}");
        }
    }

    #[test]
    fn a_replica_or_writer_elsewhere_is_refused() {
        for write in [true, false] {
            let mut database = connected_to("postgres://app@db/kore_rust_e2e");
            let connection = database.connections.values_mut().next().expect("the connection");
            let endpoint = Some(Endpoint::new("postgres://app@db/kore_rust"));

            if write {
                connection.write = endpoint;
            } else {
                connection.read = endpoint;
            }

            assert_eq!(closed_locks(&Environment::Local, &database).len(), 1);
        }
    }

    #[test]
    fn every_closed_lock_is_named() {
        assert_eq!(closed("production", "postgres://app@db/kore_rust").len(), 2);
    }
}
