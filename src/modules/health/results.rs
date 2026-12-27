use laravel::model::create;
use laravel::prelude::*;
use laravel::{cache, lang, str};

use super::checks;
use crate::config::health::Health;
use crate::core::alerts::alert;
use crate::models::{HealthCheckResult, HealthStatus};

const KEEP_HISTORY_DAYS: i64 = 5;
const ALERT_EVERY_MINUTES: i64 = 60;

/// Ejecuta las comprobaciones y guarda sus resultados.
pub async fn refresh() -> laravel::Result<Vec<HealthCheckResult>> {
    let batch = str::uuid();
    let mut results = Vec::new();

    for check in checks::run().await {
        results.push(
            create!(HealthCheckResult {
                check_name: check.name,
                check_label: check.label,
                status: check.outcome.status,
                notification_message: check.outcome.message,
                short_summary: check.outcome.summary,
                meta: check.outcome.meta,
                batch: batch,
                ended_at: laravel::now(),
            })
            .await?,
        );
    }

    HealthCheckResult::query()
        .filter(HealthCheckResult::created_at.lt(laravel::now() - (KEEP_HISTORY_DAYS * 24).hours()))
        .delete()
        .await?;

    Ok(results)
}

/// Los de la última pasada.
pub async fn latest() -> laravel::Result<Vec<HealthCheckResult>> {
    let Some(last) = HealthCheckResult::query()
        .order_by(HealthCheckResult::id.desc())
        .first()
        .await?
    else {
        return Ok(Vec::new());
    };

    HealthCheckResult::query()
        .filter(HealthCheckResult::batch.eq(last.batch))
        .order_by(HealthCheckResult::id.asc())
        .get()
        .await
}

/// Avisa de lo que no va bien, como mucho una vez por hora.
pub async fn notify(results: &[HealthCheckResult]) -> laravel::Result<()> {
    let config = laravel::config();
    let Some(to) = config
        .section::<Health>()
        .notification_mail
        .as_deref()
        .filter(|to| !to.is_empty())
    else {
        return Ok(());
    };

    let problems: Vec<String> = results
        .iter()
        .filter(|result| result.status != HealthStatus::Ok)
        .map(|result| format!("{}: {}", result.check_label, result.notification_message))
        .collect();

    if problems.is_empty() || !cache::add("health:alerted", true, ALERT_EVERY_MINUTES.minutes()).await? {
        return Ok(());
    }

    let title = lang::get!(":app: hay comprobaciones que fallan", app = config.app.name);

    alert(to, title, problems).await
}
