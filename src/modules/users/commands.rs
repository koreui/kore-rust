use laravel::console::{Console, command};
use laravel::model::update;
use laravel::prelude::*;

use crate::core::access::Role;
use crate::models::{Activity, User};

/// Asciende una cuenta existente a superadministrador.
#[command("users:promote")]
async fn promote(
    /// El correo de la cuenta.
    email: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(mut user) = User::first_where(User::email.eq(email.to_lowercase())).await? else {
        console.error(format!("No hay ninguna cuenta con el correo {email}."));

        return Ok(1);
    };

    update!(user { role: Role::Superadmin }).await?;
    console.success(format!("{} ya es superadministrador.", user.name));

    Ok(0)
}

/// Borra las entradas de la auditoría con más de N días.
#[command("activitylog:clean")]
async fn clean_activity_log(
    /// Días que se conservan.
    #[arg(long, default_value_t = 365, value_parser = laravel::console::clap::value_parser!(u32).range(1..))]
    days: u32,
    /// Cuenta lo que borraría, sin borrarlo.
    #[arg(long)]
    dry_run: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let cutoff = laravel::now() - (i64::from(days) * 24).hours();
    let old = Activity::query().filter(Activity::created_at.lt(cutoff));

    if dry_run {
        let count = old.count().await?;
        console.info(format!(
            "Simulacro: se borrarían {count} entrada(s) de la auditoría de hace más de {days} días."
        ));
    } else {
        let count = old.delete().await?;
        console.success(format!("{count} entrada(s) de la auditoría borrada(s)."));
    }

    Ok(())
}
