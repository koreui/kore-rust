mod e2e;
mod mx;

use laravel::db::seeder;
use laravel::model::create;

use crate::core::access::Role;
use crate::models::User;

pub use e2e::e2e;
pub use mx::mx_states;

/// Cuentas de demostración, todas con la contraseña `password`. Se puede repetir: una cuenta que
/// ya existe no se toca.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    if laravel::config().app.env.is_production() {
        return Err(laravel::Error::msg(
            "Las cuentas de demostración no se siembran en producción",
        ));
    }

    let accounts = [
        ("Superadmin", "superadmin@example.com", Role::Superadmin),
        ("Admin", "admin@example.com", Role::Admin),
        ("Usuario", "user@example.com", Role::User),
    ];

    for (name, email, role) in accounts {
        User::first_or_create(
            User::email.eq(email),
            create!(User {
                name,
                role,
                password: "password",
                email_verified_at: laravel::now(),
                ..
            }),
        )
        .await?;
    }

    Ok(())
}
