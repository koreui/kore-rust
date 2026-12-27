use ferrum_backup::BackupConfig;
use laravel::prelude::*;
use laravel::{cache, db, lang, str};
use serde_json::{Value, json};

use super::heartbeat::Heartbeat;
use crate::config::toggles::toggles;
use crate::models::HealthStatus;

const HEARTBEAT_MAX_AGE_MINUTES: i64 = 5;
const DISK_WARNING_PERCENT: u64 = 70;
const DISK_FAILURE_PERCENT: u64 = 90;

pub struct Check {
    pub name: &'static str,
    pub label: String,
    pub outcome: Outcome,
}

pub struct Outcome {
    pub status: HealthStatus,
    /// Qué hacer o qué pasa. Vacío si todo va bien.
    pub message: String,
    pub summary: String,
    pub meta: Value,
}

impl Outcome {
    fn ok(summary: impl Into<String>) -> Self {
        Self {
            status: HealthStatus::Ok,
            message: String::new(),
            summary: summary.into(),
            meta: json!({}),
        }
    }

    fn failed(summary: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            status: HealthStatus::Failed,
            message: message.into(),
            ..Self::ok(summary)
        }
    }

    fn meta(mut self, meta: Value) -> Self {
        self.meta = meta;
        self
    }
}

pub async fn run() -> Vec<Check> {
    let mut checks = vec![
        check("Database", lang::get!("Base de datos"), database().await),
        check("Cache", lang::get!("Caché"), cache_store().await),
        check("UsedDiskSpace", lang::get!("Disco"), disk_space()),
        check("Schedule", lang::get!("Agenda"), heartbeat(Heartbeat::Schedule).await),
        check("Queue", lang::get!("Cola"), heartbeat(Heartbeat::Queue).await),
    ];

    if toggles().backup {
        checks.push(check("Backups", lang::get!("Copias de seguridad"), backups().await));
    }

    checks
}

fn check(name: &'static str, label: String, outcome: laravel::Result<Outcome>) -> Check {
    let outcome = outcome.unwrap_or_else(|error| Outcome {
        status: HealthStatus::Crashed,
        message: error.to_string(),
        ..Outcome::ok(lang::get!("No terminó"))
    });

    Check { name, label, outcome }
}

async fn database() -> laravel::Result<Outcome> {
    db::query!("SELECT 1").scalar::<i32>().await?;

    Ok(Outcome::ok("Ok"))
}

async fn cache_store() -> laravel::Result<Outcome> {
    let key = format!("health:check:{}", str::uuid());
    cache::put(&key, true, 1.minute()).await?;

    Ok(if cache::pull::<bool>(&key).await? == Some(true) {
        Outcome::ok("Ok")
    } else {
        Outcome::failed(
            lang::get!("No guarda"),
            lang::get!("La caché no devuelve lo que se guarda en ella."),
        )
    })
}

fn disk_space() -> laravel::Result<Outcome> {
    let stat = rustix::fs::statvfs(&laravel::config().app.base_path)?;

    Ok(disk_usage(stat.f_blocks, stat.f_bfree, stat.f_bavail))
}

/// Como `df`: el espacio reservado a root no cuenta como disponible.
fn disk_usage(total: u64, free: u64, available: u64) -> Outcome {
    let used = total.saturating_sub(free);
    let percent = (used * 100).div_ceil((used + available).max(1));
    let summary = format!("{percent}%");
    let message = || lang::get!("El disco está al :percent%.", percent = percent);

    let outcome = if percent > DISK_FAILURE_PERCENT {
        Outcome::failed(summary, message())
    } else if percent > DISK_WARNING_PERCENT {
        Outcome {
            status: HealthStatus::Warning,
            ..Outcome::failed(summary, message())
        }
    } else {
        Outcome::ok(summary)
    };

    outcome.meta(json!({ "disk_space_used_percentage": percent }))
}

async fn heartbeat(heartbeat: Heartbeat) -> laravel::Result<Outcome> {
    let stopped = |message| Outcome::failed(lang::get!("Parada"), message);

    let Some(last) = heartbeat.last().await? else {
        return Ok(stopped(match heartbeat {
            Heartbeat::Schedule => lang::get!("La agenda no ha corrido todavía: arranca schedule:work."),
            Heartbeat::Queue => lang::get!("Ningún worker ha atendido la cola todavía: arranca queue:work."),
        }));
    };

    let minutes = (laravel::now().timestamp().as_second() - last.as_second()) / 60;

    if minutes <= HEARTBEAT_MAX_AGE_MINUTES {
        return Ok(Outcome::ok("Ok"));
    }

    Ok(stopped(match heartbeat {
        Heartbeat::Schedule => lang::get!("La agenda no corre desde hace :minutes minutos.", minutes = minutes),
        Heartbeat::Queue => lang::get!(
            "Ningún worker atiende la cola desde hace :minutes minutos.",
            minutes = minutes
        ),
    }))
}

/// Con el criterio de `backup:monitor`: una copia completa y reciente en cada disco.
async fn backups() -> laravel::Result<Outcome> {
    let config = laravel::config();
    let oldest = config
        .section::<BackupConfig>()
        .oldest_allowed(laravel::now().timestamp());
    let mut newest = Vec::new();

    for status in ferrum_backup::status().await {
        let disk = status.disk;

        let Some(made_at) = status.newest_full? else {
            return Ok(Outcome::failed(
                lang::get!("Ninguna"),
                lang::get!("No hay ninguna copia de seguridad completa en :disk.", disk = disk),
            ));
        };

        if made_at < oldest {
            return Ok(Outcome::failed(
                lang::get!("Antigua"),
                lang::get!(
                    "La última copia de seguridad completa de :disk es del :date.",
                    disk = disk,
                    date = made_at.strftime("%Y-%m-%d %H:%M UTC"),
                ),
            ));
        }

        newest.push((disk, made_at));
    }

    Ok(Outcome::ok("Ok").meta(json!({ "newest": newest })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[laravel::test(app = crate::testing::create)]
    async fn the_disk_warns_before_it_fails(_app: laravel::Application) {
        for (used, status) in [
            (70, HealthStatus::Ok),
            (71, HealthStatus::Warning),
            (90, HealthStatus::Warning),
            (91, HealthStatus::Failed),
        ] {
            assert_eq!(disk_usage(100, 100 - used, 100 - used).status, status, "{used}%");
        }
    }
}
