use laravel::auth::EmailVerification;
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::model::update;
use laravel::prelude::*;

use crate::core::toast;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255), label = "nombre")]
    name: String,
    #[transform(lowercase)]
    #[validate(
        bail,
        required,
        email,
        max_length(255),
        unique(User::email, ignore = user),
        label = "correo electrónico"
    )]
    email: String,
}

/// Los datos de la cuenta ya van en `auth`. Una prop `name` pisaría el nombre de la aplicación.
pub async fn edit(_user: Authenticated<User>) -> Page {
    inertia::render("auth/Profile", props! {})
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    if form.email == user.email {
        update!(user { name: form.name }).await?;
    } else {
        update!(user {
            name: form.name,
            email: form.email,
            email_verified_at: None,
        })
        .await?;
        verification.send_link(&user).await?;
    }

    toast::success(lang::get!("Perfil actualizado."))?;

    Ok(Redirect::back())
}
