use laravel::auth::{NewAccessToken, PersonalAccessToken};
use laravel::time::ToSpan;
use laravel::{db, event};

use super::events::{ApiTokenIssued, ApiTokenRevoked};
use crate::config::api::Api;
use crate::core::access::Permission;
use crate::models::User;

/// Lo que el cliente cuenta de sí mismo al pedir un token.
#[derive(Default)]
pub struct Device {
    pub name: String,
    pub id: Option<String>,
    pub platform: Option<String>,
    pub app_version: Option<String>,
    /// El token al que sustituye éste.
    pub replaces: Option<u64>,
}

/// Los scopes son los permisos efectivos de ahora. Una lista vacía no concede nada; omitir
/// `scopes()` los concedería todos.
pub async fn issue(user: &User, device: Device) -> laravel::Result<NewAccessToken> {
    let minutes = laravel::config().section::<Api>().token_expires_minutes;
    let mut token = PersonalAccessToken::create(user, &device.name)
        .scopes(user.effective_permissions().into_iter().map(Permission::name));

    if minutes > 0 {
        token = token.expires_in(i64::from(minutes).minutes());
    }

    // Los listeners `at_dispatch` escriben con el token: se confirma todo o nada...
    db::transaction(async |_| {
        let token = token.await?;

        event::dispatch(ApiTokenIssued {
            user: user.clone(),
            token_id: token.token().id.unsigned_abs(),
            token_name: device.name,
            device_id: device.id,
            platform: device.platform,
            app_version: device.app_version,
            replaces: device.replaces,
        })
        .await?;

        Ok(token)
    })
    .await
}

pub async fn revoke(user: &User, token: &PersonalAccessToken, reason: &str) -> laravel::Result<()> {
    token.revoke().await?;

    dispatch_revoked(user, Some(token.id.unsigned_abs()), reason).await
}

pub async fn revoke_all(user: &User, reason: &str) -> laravel::Result<()> {
    if PersonalAccessToken::revoke_all(user).await? == 0 {
        return Ok(());
    }

    dispatch_revoked(user, None, reason).await
}

async fn dispatch_revoked(user: &User, token_id: Option<u64>, reason: &str) -> laravel::Result<()> {
    event::dispatch(ApiTokenRevoked {
        user: user.clone(),
        token_id,
        reason: reason.to_owned(),
    })
    .await
}
