use laravel::console::{Console, clap};

use super::delivery::{deliver, prunable};
use crate::config::webhooks::Webhooks;
use crate::models::WebhookDelivery;

/// Entrega los webhooks pendientes cuyo reintento ya venció.
#[derive(clap::Parser)]
#[command(name = "webhooks:dispatch")]
pub struct DispatchWebhooks {
    /// Cuántas entregas como máximo (por defecto, WEBHOOKS_DISPATCH_BATCH).
    #[arg(long)]
    limit: Option<u64>,
    /// Enseña lo que haría y no manda nada.
    #[arg(long)]
    dry_run: bool,
}

#[laravel::console::command]
impl DispatchWebhooks {
    async fn handle(self, console: &mut Console) -> laravel::Result<()> {
        let batch = laravel::config().section::<Webhooks>().dispatch_batch;
        let limit = self.limit.unwrap_or(batch).max(1);

        let due = WebhookDelivery::query()
            .filter(WebhookDelivery::is_due())
            .order_by(WebhookDelivery::next_attempt_at.asc())
            .limit(limit)
            .pluck(WebhookDelivery::id)
            .await?;

        if self.dry_run {
            console.warn(format!(
                "Simulacro (--dry-run): se intentarían {} entrega(s) vencida(s) (tope {limit}).",
                due.len(),
            ));

            return Ok(());
        }

        for &id in &due {
            deliver(id).await?;
        }

        console.success(format!("{} entrega(s) intentada(s).", due.len()));

        Ok(())
    }
}

/// Borra las entregas ya cerradas (entregadas o agotadas) más antiguas que --days.
#[derive(clap::Parser)]
#[command(name = "webhooks:prune")]
pub struct PruneWebhooks {
    /// Días de retención (por defecto, WEBHOOKS_PRUNE_DAYS).
    #[arg(long)]
    days: Option<u32>,
    /// Enseña lo que haría y no borra nada.
    #[arg(long)]
    dry_run: bool,
}

#[laravel::console::command]
impl PruneWebhooks {
    async fn handle(self, console: &mut Console) -> laravel::Result<()> {
        let retention = laravel::config().section::<Webhooks>().prune_after_days;
        let days = self.days.unwrap_or(retention).max(1);
        let closed = WebhookDelivery::query().filter(prunable(days));

        if self.dry_run {
            console.warn(format!(
                "Simulacro (--dry-run): se borrarían {} entrega(s) cerrada(s) con más de {days} día(s).",
                closed.count().await?,
            ));

            return Ok(());
        }

        console.success(format!(
            "{} entrega(s) borrada(s) con más de {days} día(s).",
            closed.delete().await?,
        ));

        Ok(())
    }
}
