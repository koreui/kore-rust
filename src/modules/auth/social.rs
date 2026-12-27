use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str;
use laravel::{db, lang};

use super::{dashboard, sessions};
use crate::config::toggles::{Toggles, toggles};
use crate::core::access::Role;
use crate::core::account::AccountStatus;
use crate::models::{Passkey, User};

/// Los que muestra el login.
pub fn enabled(toggles: &Toggles) -> Vec<Provider> {
    if !toggles.social_login {
        return Vec::new();
    }

    [
        (toggles.social_google, Provider::GOOGLE),
        (toggles.social_github, Provider::GITHUB),
    ]
    .into_iter()
    .filter_map(|(enabled, provider)| enabled.then_some(provider))
    .collect()
}

pub async fn redirect(Params(provider): Params<Provider>) -> laravel::Result<Redirect> {
    ensure_enabled(&provider)?;

    social::redirect(provider)
}

pub async fn callback(Params(provider): Params<Provider>, auth: Auth<User>) -> laravel::Result<Redirect> {
    ensure_enabled(&provider)?;

    let profile = match social::user(provider).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => return Ok(redirect!(sessions::create)),
        Err(error) => return Err(error.into()),
    };

    let Some(user) = find_or_create(&profile).await? else {
        return Ok(redirect!(sessions::create).with(
            "status",
            lang::get!("Tu proveedor no confirmó que ese correo sea tuyo. Entra de otra forma."),
        ));
    };

    sessions::sign_in(&auth, &user, true).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

fn ensure_enabled(provider: &Provider) -> laravel::Result<()> {
    if enabled(&toggles()).contains(provider) {
        Ok(())
    } else {
        Err(laravel::abort(404))
    }
}

/// Sólo se vincula por un correo que el proveedor da por verificado: uno sin verificar puede ser
/// de cualquiera.
async fn find_or_create(profile: &social::User) -> laravel::Result<Option<User>> {
    let linked = User::first_where(User::provider.eq(&profile.provider) & User::provider_id.eq(&profile.id)).await?;

    if linked.is_some() {
        return Ok(linked);
    }

    let Some(email) = profile.verified_email().map(str::to_lowercase) else {
        return Ok(None);
    };

    if let Some(user) = User::first_where(User::email.eq(&email)).await? {
        return link(user, profile).await.map(Some);
    }

    let name = profile
        .name
        .as_deref()
        .or(profile.nickname.as_deref())
        .unwrap_or(&email);

    // Quien entra por aquí no trae código de invitación: alguien tiene que activarlo...
    let account_status = if toggles().invitations {
        AccountStatus::Pending
    } else {
        AccountStatus::Active
    };

    let user = create!(User {
        name,
        email: &email,
        email_verified_at: laravel::now(),
        password: unusable_password(),
        account_status,
        provider: &profile.provider,
        provider_id: &profile.id,
        role: Role::User,
    })
    .await?;

    Ok(Some(user))
}

async fn link(mut user: User, profile: &social::User) -> laravel::Result<User> {
    // Una cuenta sin verificar pudo prepararla otro con este correo: se retira todo con lo que
    // podría volver a entrar, o dejar fuera a su dueño...
    if user.email_verified_at.is_none() {
        return db::transaction(async move |_| {
            Passkey::query().filter(Passkey::user_id.eq(user.id)).delete().await?;

            update!(user {
                password: unusable_password(),
                two_factor: None,
                provider: &profile.provider,
                provider_id: &profile.id,
                email_verified_at: laravel::now(),
            })
            .await?;

            Ok(user)
        })
        .await;
    }

    if user.provider.is_none() {
        update!(user {
            provider: &profile.provider,
            provider_id: &profile.id,
        })
        .await?;
    }

    Ok(user)
}

/// Nadie la conoce. Para tener una, el usuario la restablece desde el correo.
fn unusable_password() -> String {
    str::random(40)
}
