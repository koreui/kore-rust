use laravel::auth::TwoFactor;
use laravel::hash::Password;
use laravel::inertia;
use laravel::prelude::*;

use super::{dashboard, sessions};
use crate::config::toggles::toggles;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Challenge {
    #[validate(required, label = "código")]
    code: Password,
}

#[laravel::auth::page(two_factor_challenge)]
pub async fn create(two_factor: TwoFactor<User>) -> laravel::Result<Response> {
    if !toggles().two_factor {
        return Err(laravel::abort(404));
    }

    if two_factor.challenged_user().await?.is_none() {
        return Ok(redirect!(sessions::create).into_response());
    }

    Ok(inertia::render("auth/TwoFactorChallenge", ()).into_response())
}

pub async fn store(two_factor: TwoFactor<User>, Valid(form): Valid<Challenge>) -> laravel::Result<Redirect> {
    two_factor.challenge(&form.code).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}
