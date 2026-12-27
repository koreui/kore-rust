//! Lo que hay que decidir para usar WebAuthn: a qué dominio se atan las llaves y cómo se identifica
//! a cada usuario ante el autenticador. Las firmas las comprueba `webauthn-rs`.

use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use webauthn_rs::prelude::{Url, Uuid};
use webauthn_rs::{Webauthn, WebauthnBuilder};

use crate::config::passkeys::Passkeys;
use crate::models::User;

const TIMEOUT: std::time::Duration = std::time::Duration::from_secs(60);

pub fn relying_party() -> laravel::Result<Webauthn> {
    let app = &laravel::config().app;
    let origin = Url::parse(&app.url)?;
    let domain = origin
        .domain()
        .ok_or_else(|| laravel::Error::msg("Las passkeys necesitan un APP_URL con dominio, no con una IP."))?;

    Ok(WebauthnBuilder::new(domain, &origin)?
        .rp_name(&app.name)
        .timeout(TIMEOUT)
        .build()?)
}

/// Un identificador estable que no revela el `id`. Cambiar el secreto invalida las passkeys.
pub fn user_handle(user: &User) -> laravel::Result<Uuid> {
    let config = laravel::config();
    let secret = config
        .section::<Passkeys>()
        .user_handle_secret
        .as_ref()
        .filter(|secret| !secret.is_empty())
        .or(config.app.key.as_ref())
        .ok_or_else(|| laravel::Error::msg("Falta APP_KEY o PASSKEYS_USER_HANDLE_SECRET."))?;

    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes())?;
    mac.update(&user.id.to_be_bytes());
    let digest = mac.finalize().into_bytes();

    Ok(Uuid::from_slice(&digest[..16])?)
}
