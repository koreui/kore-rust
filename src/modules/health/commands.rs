use laravel::console::{Console, command};
use laravel::http::client;

use super::heartbeat::{Heartbeat, QueueHeartbeat};
use super::results;
use crate::config::health::Health;

/// Ejecuta las comprobaciones de salud y guarda sus resultados.
#[command("health:check")]
async fn check(
    /// Devuelve 1 si alguna falla.
    #[arg(long)]
    fail_command_on_failing_check: bool,
    /// No manda avisos.
    #[arg(long)]
    no_notification: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let results = results::refresh().await?;

    console.table(
        ["Comprobación", "Estado", "Resumen", "Mensaje"],
        results.iter().map(|result| {
            [
                result.check_label.clone(),
                format!("{:?}", result.status),
                result.short_summary.clone(),
                result.notification_message.clone(),
            ]
        }),
    );

    if !no_notification {
        results::notify(&results).await?;
    }

    let failing = results.iter().any(|result| result.status.is_failure());

    Ok(u8::from(failing && fail_command_on_failing_check))
}

/// Deja constancia de que la agenda sigue corriendo y de que hay un worker atendiendo la cola.
#[command("health:schedule-check-heartbeat")]
async fn heartbeat() -> laravel::Result<()> {
    Heartbeat::Schedule.beat().await?;
    QueueHeartbeat {}.dispatch().await?;

    let config = laravel::config();

    if let Some(url) = config
        .section::<Health>()
        .schedule_heartbeat_url
        .as_deref()
        .filter(|url| !url.is_empty())
    {
        client::get(url).await?.ensure_successful()?;
    }

    Ok(())
}
