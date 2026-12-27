use laravel::console::{Console, command};
use laravel::model::update;

use crate::core::access::Role;
use crate::models::User;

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
