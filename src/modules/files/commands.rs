use laravel::console::{Console, command};
use laravel::prelude::*;

use super::store;
use crate::config::toggles::toggles;
use crate::models::Media;

/// Borra las versiones archivadas de archivos reemplazadas hace más de N días.
#[command("files:cleanup")]
async fn cleanup(
    /// Días desde que la versión dejó de ser la vigente.
    #[arg(long, default_value_t = 30, value_parser = laravel::console::clap::value_parser!(u32).range(1..))]
    days: u32,
    /// Cuenta lo que borraría, sin borrarlo.
    #[arg(long)]
    dry_run: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    if !toggles().files {
        console.error("El módulo Files está apagado (FILES_ENABLED=false).");

        return Ok(1);
    }

    let cutoff = laravel::now() - (i64::from(days) * 24).hours();
    let expired = Media::query()
        .filter(Media::is_current.eq(false))
        .filter(Media::replaced_at.lt(cutoff))
        .get()
        .await?;
    let count = expired.len();

    if dry_run {
        console.info(format!(
            "Simulacro: se borrarían {count} versión(es) archivada(s) hace más de {days} días, con sus ficheros."
        ));

        return Ok(0);
    }

    for media in expired {
        store::delete(media).await?;
    }

    console.success(format!("{count} versión(es) archivada(s) borrada(s)."));

    Ok(0)
}
