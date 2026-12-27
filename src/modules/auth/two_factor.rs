use laravel::auth::TwoFactor;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmTwoFactor {
    #[validate(required, label = "código")]
    code: Password,
}

pub async fn show(user: Authenticated<User>, two_factor: TwoFactor<User>) -> laravel::Result<Page> {
    let setup = match two_factor.pending()? {
        Some(setup) => Some(json!({ "qr_code": setup.qr_code_svg()?, "secret": setup.secret() })),
        None => None,
    };
    let recovery_codes = user.two_factor.as_ref().map(|credentials| credentials.recovery_codes());

    Ok(inertia::render("auth/TwoFactor", props! { setup, recovery_codes }))
}

pub async fn store(two_factor: TwoFactor<User>) -> laravel::Result<Redirect> {
    two_factor.enable().await?;

    Ok(redirect!(show))
}

pub async fn confirm(two_factor: TwoFactor<User>, Valid(form): Valid<ConfirmTwoFactor>) -> laravel::Result<Redirect> {
    two_factor.confirm(&form.code).await?;

    inertia::flash("toast", lang::get!("Verificación en dos pasos activada."))?;

    Ok(redirect!(show))
}

pub async fn regenerate_recovery_codes(two_factor: TwoFactor<User>) -> laravel::Result<Redirect> {
    two_factor.regenerate_recovery_codes().await?;

    inertia::flash("toast", lang::get!("Códigos de recuperación renovados."))?;

    Ok(redirect!(show))
}

/// También cancela una activación a medias.
pub async fn destroy(user: Authenticated<User>, two_factor: TwoFactor<User>) -> laravel::Result<Redirect> {
    two_factor.disable().await?;

    if user.two_factor.is_some() {
        inertia::flash("toast", lang::get!("Verificación en dos pasos desactivada."))?;
    }

    Ok(redirect!(show))
}
