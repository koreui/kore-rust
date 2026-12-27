use laravel::auth::events::Registered;
use laravel::auth::{Auth, EmailVerification};
use laravel::event;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use super::{dashboard, invitations};
use crate::config::toggles::toggles;
use crate::core::access::Role;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(255), label = "nombre")]
    pub name: String,
    #[transform(lowercase)]
    #[validate(
        bail,
        required,
        email,
        max_length(255),
        unique(User::email),
        label = "correo electrónico"
    )]
    pub email: String,
    #[validate(required, password, confirmed, label = "contraseña")]
    pub password: Password,
    /// Sólo se exige con `AUTH_INVITATIONS`.
    #[validate(max_length(64), label = "código de invitación")]
    pub invitation_code: Option<String>,
}

pub async fn create() -> Page {
    inertia::render("auth/Register", props! { invitations => toggles().invitations })
}

pub async fn store(
    auth: Auth<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<Register>,
) -> laravel::Result<Redirect> {
    let user = if toggles().invitations {
        invitations::redeem(form).await?
    } else {
        create!(User {
            name: form.name,
            email: form.email,
            password: form.password,
            role: Role::User,
        })
        .await?
    };

    event::dispatch(Registered { user: user.clone() }).await?;
    verification.send_link(&user).await?;
    auth.login(&user).await?;

    Ok(redirect!(dashboard::show))
}
