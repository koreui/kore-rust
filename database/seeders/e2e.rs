use laravel::db::seeder;
use laravel::model::create;

use crate::config::toggles::toggles;
use crate::core::access::{Permission, PermissionSet, Role};
use crate::models::{InvitationCode, User};

/// Las cuentas de la suite de Playwright, una por nivel de acceso y todas con la contraseña
/// `password`, y el código con el que se registra. Ningún spec las modifica.
#[seeder(without_events)]
pub async fn e2e() -> laravel::Result<()> {
    if !toggles().e2e_harness {
        return Err(laravel::Error::msg(
            "El seeder `e2e` sólo corre con E2E_HARNESS=true, en un entorno y una base de pruebas",
        ));
    }

    let accounts: [(&str, &str, Role, &[Permission]); 4] = [
        ("E2E Superadmin", "superadmin@e2e.test", Role::Superadmin, &[]),
        (
            "E2E Editor",
            "editor@e2e.test",
            Role::User,
            &[Permission::UsersView, Permission::UsersCreate, Permission::UsersEdit],
        ),
        ("E2E Viewer", "viewer@e2e.test", Role::User, &[Permission::UsersView]),
        ("E2E Member", "member@e2e.test", Role::User, &[]),
    ];

    for (name, email, role, permissions) in accounts {
        create!(User {
            name,
            email,
            role,
            permissions: PermissionSet::from_iter(permissions.iter().copied()),
            password: "password",
            email_verified_at: laravel::now(),
            ..
        })
        .await?;
    }

    create!(InvitationCode {
        code: "E2E-INVITE",
        role: Role::User,
        note: "Código abierto de la suite E2E",
        ..
    })
    .await?;

    Ok(())
}
