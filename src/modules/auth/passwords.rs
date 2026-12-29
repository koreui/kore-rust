use laravel::auth::{Auth, Passwords};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::prelude::*;

use super::sessions;
use crate::core::toast;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(required, email, label = "correo electrónico")]
    email: String,
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    token: String,
    #[transform(lowercase)]
    #[validate(required, email, label = "correo electrónico")]
    email: String,
    #[validate(required, password, confirmed, label = "contraseña")]
    password: Password,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required, current_password, label = "contraseña actual")]
    current_password: Password,
    #[validate(required, password, confirmed, label = "contraseña")]
    password: Password,
}

pub async fn request() -> Page {
    inertia::render("auth/ForgotPassword", ())
}

pub async fn email(passwords: Passwords<User>, Valid(form): Valid<ForgotPassword>) -> laravel::Result<Redirect> {
    passwords.send_reset_link(&form.email).await?;

    Ok(Redirect::back().with(
        "status",
        lang::get!("Si ese correo tiene una cuenta, te enviamos un enlace para restablecer la contraseña."),
    ))
}

#[laravel::auth::page(reset_password)]
pub async fn edit(Params(token): Params<String>, Query(ResetLink { email }): Query<ResetLink>) -> Page {
    inertia::render("auth/ResetPassword", props! { token, email })
}

pub async fn reset(passwords: Passwords<User>, Valid(form): Valid<ResetPassword>) -> laravel::Result<Redirect> {
    passwords.reset(&form.email, &form.token, &form.password).await?;

    Ok(redirect!(sessions::create).with("status", lang::get!("Contraseña restablecida. Ya puedes entrar.")))
}

pub async fn update(auth: Auth<User>, Valid(form): Valid<UpdatePassword>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    toast::success(lang::get!("Contraseña actualizada."))?;

    Ok(Redirect::back())
}
