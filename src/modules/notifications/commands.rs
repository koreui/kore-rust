use laravel::console::{Console, clap};
use laravel::time::ToSpan;

use crate::config::notifications::Notifications;
use crate::models::Notification;

/// Borra los avisos leídos hace más de --days. Los no leídos no caducan.
#[derive(clap::Parser)]
#[command(name = "notifications:prune")]
pub struct PruneNotifications {
    /// Días desde que se leyó (por defecto, NOTIFICATIONS_PRUNE_DAYS).
    #[arg(long)]
    days: Option<u32>,
    /// Enseña lo que haría y no borra nada.
    #[arg(long)]
    dry_run: bool,
}

#[laravel::console::command]
impl PruneNotifications {
    async fn handle(self, console: &mut Console) -> laravel::Result<()> {
        let retention = laravel::config().section::<Notifications>().prune_days;
        let days = self.days.unwrap_or(retention).max(1);
        let expired =
            Notification::query().filter(Notification::read_at.lt(laravel::now() - (i64::from(days) * 24).hours()));

        if self.dry_run {
            console.warn(format!(
                "Simulacro (--dry-run): se borrarían {} notificación(es) leídas hace más de {days} día(s).",
                expired.count().await?,
            ));

            return Ok(());
        }

        console.success(format!(
            "{} notificación(es) leídas borradas (más de {days} día(s)).",
            expired.delete().await?,
        ));

        Ok(())
    }
}
