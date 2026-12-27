use laravel::model::{create, update};
use laravel::validation::InvalidInput;
use laravel::{event, lang};

use super::events::{UserCreated, UserDeleted, UserUpdated};
use super::input::{StoreUser, UpdateUser};
use crate::core::access::{Permission, PermissionSet, Role};
use crate::core::account::AccountStatus;
use crate::core::errors::Conflict;
use crate::models::User;
use crate::modules::auth::events::AccountActivated;

pub async fn create(actor: &User, input: StoreUser) -> laravel::Result<User> {
    ensure_can_grant(actor, input.role, &input.permissions)?;

    let user = create!(User {
        name: input.name,
        email: input.email,
        email_verified_at: laravel::now(),
        password: input.password,
        role: input.role,
        permissions: PermissionSet::from_iter(input.permissions),
    })
    .await?;

    event::dispatch(UserCreated { user: user.clone() }).await?;

    Ok(user)
}

pub async fn update(actor: &User, mut user: User, input: UpdateUser) -> laravel::Result<User> {
    ensure_can_grant(actor, input.role, &input.permissions)?;

    let permissions = PermissionSet::from_iter(input.permissions);

    // Una sola escritura: la cuenta nunca queda con el rol nuevo y la contraseña vieja...
    if let Some(password) = input.password {
        update!(user {
            name: input.name,
            email: input.email,
            role: input.role,
            permissions,
            password,
        })
        .await?;
    } else {
        update!(user {
            name: input.name,
            email: input.email,
            role: input.role,
            permissions,
        })
        .await?;
    }

    event::dispatch(UserUpdated { user: user.clone() }).await?;

    Ok(user)
}

pub async fn delete(user: User) -> laravel::Result<()> {
    user.clone().delete().await?;

    event::dispatch(UserDeleted { user }).await
}

/// Nadie cambia su propio estado: un superadministrador suspendido por sí mismo perdería la
/// pantalla con la que deshacerlo.
pub async fn change_status(actor: &User, mut user: User, status: AccountStatus) -> laravel::Result<User> {
    if actor.id == user.id {
        return Err(Conflict(lang::get!("No puedes cambiar el estado de tu propia cuenta.")).into());
    }

    if user.account_status == status {
        return Ok(user);
    }

    if status != AccountStatus::Active {
        update!(user { account_status: status }).await?;

        return Ok(user);
    }

    // Reactivar no borra la fecha en la que entró por primera vez...
    let activated_at = user.activated_at.unwrap_or_else(|| laravel::now().timestamp());
    update!(user {
        account_status: status,
        activated_at
    })
    .await?;

    event::dispatch(AccountActivated {
        user: user.clone(),
        activated_by: Some(actor.id),
    })
    .await?;

    Ok(user)
}

fn ensure_can_grant(actor: &User, role: Role, permissions: &[Permission]) -> laravel::Result<()> {
    let mut errors = InvalidInput::new();

    let missing: Vec<_> = role
        .permissions()
        .iter()
        .filter(|&&permission| !actor.has_permission(permission))
        .map(|permission| permission.name())
        .collect();

    if !missing.is_empty() {
        errors.add(
            "role",
            lang::get!(
                "No puedes asignar el rol «:role»: concede permisos que tú no tienes (:missing).",
                role = role.label(),
                missing = missing.join(", "),
            ),
        );
    }

    for (index, permission) in permissions.iter().enumerate() {
        if !actor.has_permission(*permission) {
            errors.add(
                format!("permissions.{index}"),
                lang::get!(
                    "No puedes conceder el permiso «:permission» porque tú no lo tienes.",
                    permission = permission.name(),
                ),
            );
        }
    }

    if errors.is_empty() { Ok(()) } else { Err(errors.into()) }
}
