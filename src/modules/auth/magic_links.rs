use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::mail::{self, Mailable};
use laravel::model::create;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::session::Session;
use laravel::str;
use laravel::validation::{InvalidInput, invalid};

use super::{dashboard, sessions};
use crate::models::{OneTimePassword, User};

const EXPIRES_IN_MINUTES: i64 = 2;
const EMAIL: &str = "magic_link.email";

#[laravel::input]
#[validate(anyone)]
pub struct SendCode {
    #[transform(lowercase)]
    #[validate(required, email, label = "correo electrónico")]
    email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct VerifyCode {
    #[validate(required, digits(6), label = "código")]
    code: String,
}

#[derive(Mailable)]
#[mail(subject = Self::subject)]
pub struct OneTimePasswordEmail {
    pub code: String,
    pub minutes: i64,
}

impl OneTimePasswordEmail {
    fn subject(&self) -> String {
        lang::get!("Tu código de acceso")
    }
}

pub async fn create(session: Session) -> Page {
    inertia::render("auth/MagicLink", props! { email => session.get::<String>(EMAIL) })
}

/// Responde lo mismo exista o no la cuenta.
pub async fn store(request: Request) -> laravel::Result<Redirect> {
    let form: SendCode = request.validate().await?;
    let key = format!("magic-link:{}|{}", form.email, request.ip());

    if let Err(throttled) = rate_limit::attempt(&key, Limit::per(5, 5.minutes())).await? {
        let message = lang::get!(
            "Demasiados intentos. Vuelve a intentarlo en :seconds segundos.",
            seconds = throttled.retry_after().as_secs().max(1),
        );

        return Err(InvalidInput::new().with("email", message).into());
    }

    if let Some(user) = User::first_where(User::email.eq(&form.email)).await? {
        send_code(&user, &request).await?;
    }

    request.session()?.put(EMAIL, &form.email);

    Ok(redirect!(create))
}

pub async fn verify(auth: Auth<User>, request: Request) -> laravel::Result<Redirect> {
    let form: VerifyCode = request.validate().await?;
    let session = request.session()?;

    let Some(email) = session.get::<String>(EMAIL) else {
        return Ok(redirect!(create));
    };

    let Some(user) = consume_code(&email, &form.code, &request).await? else {
        invalid!(code => lang::get!("Código inválido o expirado."));
    };

    session.forget(EMAIL);
    sessions::sign_in(&auth, &user, true).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

async fn send_code(user: &User, request: &Request) -> laravel::Result<()> {
    // Los bits bajos de un UUID v4 salen del generador seguro del sistema...
    let code = format!("{:06}", (str::uuid().as_u128() & 0xFFFF_FFFF) % 1_000_000);

    OneTimePassword::query()
        .filter(OneTimePassword::user_id.eq(user.id))
        .delete()
        .await?;

    create!(OneTimePassword {
        user_id: user.id,
        password: &code,
        ip_address: request.ip().to_string(),
        user_agent: request.header("user-agent"),
        expires_at: laravel::now() + EXPIRES_IN_MINUTES.minutes(),
    })
    .await?;

    mail::to(user)
        .queue(OneTimePasswordEmail {
            code,
            minutes: EXPIRES_IN_MINUTES,
        })
        .await?;

    Ok(())
}

/// El límite cuenta por correo, exista o no la cuenta: agotarlo tampoco la delata.
async fn consume_code(email: &str, code: &str, request: &Request) -> laravel::Result<Option<User>> {
    let key = format!("magic-link-attempts:{email}");

    if rate_limit::attempt(&key, Limit::per_minute(5)).await?.is_err() {
        return Ok(None);
    }

    let Some(user) = User::first_where(User::email.eq(email)).await? else {
        return Ok(None);
    };

    let stored = OneTimePassword::query()
        .filter(OneTimePassword::user_id.eq(user.id))
        .filter(OneTimePassword::expires_at.gt(laravel::now()))
        .filter(OneTimePassword::ip_address.eq(request.ip().to_string()))
        .latest(OneTimePassword::id)
        .first()
        .await?
        .filter(|stored| *stored.password == code && stored.user_agent.as_deref() == request.header("user-agent"));

    let Some(stored) = stored else {
        return Ok(None);
    };

    // Borrar es lo que lo hace de un solo uso: de dos envíos simultáneos, sólo uno borra la fila...
    let consumed = OneTimePassword::query()
        .filter(OneTimePassword::id.eq(stored.id))
        .delete()
        .await?;

    if consumed == 0 {
        return Ok(None);
    }

    rate_limit::clear(&key).await?;

    Ok(Some(user))
}
