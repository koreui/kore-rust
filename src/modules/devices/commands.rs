use laravel::console::{Console, clap};
use laravel::db::{self, Builder, Condition, col};
use laravel::model::update;
use laravel::time::ToSpan;

use crate::config::devices::Devices;
use crate::models::Device;

/// Revoca los dispositivos abandonados y borra los revocados hace tiempo, con sus tokens.
#[derive(clap::Parser)]
#[command(name = "devices:cleanup")]
pub struct CleanupDevices {
    /// Enseña lo que haría y no escribe nada.
    #[arg(long)]
    dry_run: bool,
}

#[laravel::console::command]
impl CleanupDevices {
    async fn handle(self, console: &mut Console) -> laravel::Result<()> {
        let config = laravel::config().section::<Devices>().clone();
        let stale_days = config.stale_after_days.max(1);
        let prune_days = config.prune_after_days.max(1);

        let stale = || Device::query().filter(is_stale(stale_days));
        let prunable = || Device::query().filter(is_prunable(prune_days));

        if self.dry_run {
            console.warn(format!(
                "Simulacro (--dry-run): se revocarían {} dispositivo(s) con más de {stale_days} día(s) sin actividad, \
                 se borrarían {} token(s) y {} dispositivo(s) revocados hace más de {prune_days} día(s).",
                stale().count().await?,
                dead_tokens(stale_days).count().await?,
                prunable().count().await?,
            ));

            return Ok(());
        }

        let (revoked, tokens, purged) = db::transaction(async |_| {
            // Los tokens, primero: después de purgar ya no se sabría de quién eran...
            let tokens = dead_tokens(stale_days).delete().await?;
            let revoked = update!(stale() { revoked_at: laravel::now() }).await?;
            let purged = prunable().delete().await?;

            Ok((revoked, tokens, purged))
        })
        .await?;

        console.success(format!(
            "{revoked} revocado(s), {tokens} token(s) borrado(s), {purged} dispositivo(s) purgado(s).",
        ));

        Ok(())
    }
}

/// Quien se registró y no volvió cuenta desde que se registró.
fn is_stale(days: u32) -> Condition {
    let cutoff = laravel::now() - (i64::from(days) * 24).hours();

    Device::is_active()
        & (Device::last_seen_at.lt(cutoff.clone()) | (Device::last_seen_at.is_null() & Device::created_at.lt(cutoff)))
}

fn is_prunable(days: u32) -> Condition {
    Device::revoked_at.lt(laravel::now() - (i64::from(days) * 24).hours())
}

/// Los de dispositivos revocados o abandonados, y los caducados que aún cuelgan de alguno. Los que
/// no son de ningún dispositivo los retira `auth:prune-tokens`.
fn dead_tokens(stale_days: u32) -> Builder {
    let tokens_of = |devices: Builder<Device>| devices.select_column(Device::access_token_id);
    let gone = Device::query().filter(Device::revoked_at.is_not_null() | is_stale(stale_days));

    db::table("personal_access_tokens").filter(
        col("id").is_in(tokens_of(gone))
            | (col("expires_at").lt(laravel::now()) & col("id").is_in(tokens_of(Device::query()))),
    )
}
