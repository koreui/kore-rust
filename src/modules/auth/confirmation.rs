use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::prelude::*;

use super::dashboard;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmPassword {
    #[validate(required, label = "contraseña")]
    password: Password,
}

#[laravel::auth::page(confirm_password)]
pub async fn create() -> Page {
    inertia::render("auth/ConfirmPassword", ())
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<ConfirmPassword>) -> laravel::Result<Redirect> {
    auth.confirm_password(&form.password).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}
