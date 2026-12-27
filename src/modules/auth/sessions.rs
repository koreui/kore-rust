use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::lang;
use laravel::prelude::*;
use laravel::validation::invalid;

use super::{dashboard, social};
use crate::config::toggles::toggles;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email, label = "correo electrónico")]
    email: String,
    #[validate(required, label = "contraseña")]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    let toggles = toggles();

    inertia::render(
        "auth/Login",
        props! {
            magic_links => toggles.magic_links,
            passkeys => toggles.passkeys,
            social => social::enabled(&toggles),
        },
    )
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<Login>) -> laravel::Result<Redirect> {
    let Some(user) = auth.validate(&form.email, &form.password).await? else {
        invalid!(email => lang::get!("These credentials do not match our records."));
    };

    sign_in(&auth, &user, form.remember).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(redirect!(create))
}

/// Abre la sesión de quien ya demostró el primer factor. Si tiene 2FA, el error que devuelve
/// lleva al reto.
pub async fn sign_in(auth: &Auth<User>, user: &User, remember: bool) -> laravel::Result<()> {
    let login = auth.login(user).remember(remember);

    if toggles().two_factor {
        login.with_two_factor().await
    } else {
        login.await
    }
}
