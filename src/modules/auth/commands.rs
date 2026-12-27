use laravel::console::{Console, command};
use laravel::prelude::*;

use crate::config::toggles::toggles;
use crate::models::InvitationCode;

/// Borra los códigos de invitación caducados hace más de N días.
#[command("invitations:prune")]
async fn prune_invitations(
    /// Días desde la caducidad antes de borrar.
    #[arg(long, default_value_t = 90, value_parser = laravel::console::clap::value_parser!(u32).range(1..))]
    days: u32,
    /// Cuenta lo que borraría, sin borrarlo.
    #[arg(long)]
    dry_run: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    if !toggles().invitations {
        console.error("Las invitaciones están apagadas (AUTH_INVITATIONS=false).");

        return Ok(1);
    }

    // Los que no caducan se quedan aunque estén agotados: son el rastro de quién entró por ellos...
    let cutoff = laravel::now() - (i64::from(days) * 24).hours();
    let expired = InvitationCode::query().filter(InvitationCode::expires_at.lt(cutoff));

    if dry_run {
        let count = expired.count().await?;
        console.info(format!(
            "Simulacro: se borrarían {count} código(s) de invitación caducados hace más de {days} días."
        ));
    } else {
        let count = expired.delete().await?;
        console.success(format!("{count} código(s) de invitación borrado(s)."));
    }

    Ok(0)
}
