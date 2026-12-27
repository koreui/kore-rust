use laravel::auth::PersonalAccessToken;
use laravel::db;
use laravel::model::{create, update};
use laravel::str;
use laravel::time::Timestamp;

use crate::config::devices::Devices;
use crate::models::{Device, Platform, User};
use crate::modules::auth::events::ApiTokenIssued;

/// Volver a entrar reutiliza la fila y reactiva un dispositivo revocado.
pub async fn register(event: &ApiTokenIssued, device_id: &str) -> laravel::Result<()> {
    let platform = event.platform.as_deref().and_then(accepted_platform);

    let mut device = Device::first_or_create(
        Device::user_id.eq(event.user.id) & Device::device_id.eq(device_id),
        create!(Device { uuid: str::uuid(), .. }),
    )
    .await?;

    // El token del acceso anterior ya no colgaría de ningún dispositivo y no se podría revocar...
    if let Some(previous) = device.access_token_id
        && previous != event.token_id
    {
        revoke_token(&event.user, previous).await?;
    }

    update!(device {
        name: event.token_name.clone(),
        platform: platform,
        app_version: event.app_version.clone(),
        access_token_id: event.token_id,
        last_seen_at: laravel::now(),
        revoked_at: None::<Timestamp>,
    })
    .await?;

    Ok(())
}

/// Al renovar el token, el dispositivo pasa del anterior al nuevo.
pub async fn follow_token(event: &ApiTokenIssued, replaced: u64) -> laravel::Result<()> {
    update!(
        Device::query()
            .filter(Device::user_id.eq(event.user.id))
            .filter(Device::access_token_id.eq(replaced))
            .filter(Device::is_active()) {
            access_token_id: event.token_id,
            last_seen_at: laravel::now(),
        }
    )
    .await?;

    Ok(())
}

/// Marca el dispositivo y borra su token: sin lo segundo seguiría entrando hasta que caducara.
pub async fn revoke(user: &User, mut device: Device) -> laravel::Result<()> {
    db::transaction(async |_| {
        update!(device {
            revoked_at: laravel::now()
        })
        .await?;

        match device.access_token_id {
            Some(id) => revoke_token(user, id).await,
            None => Ok(()),
        }
    })
    .await
}

async fn revoke_token(user: &User, id: u64) -> laravel::Result<()> {
    if let Some(token) = PersonalAccessToken::find(user, id.cast_signed()).await? {
        token.revoke().await?;
    }

    Ok(())
}

/// La plataforma es un dato, no un permiso: una que no se acepta se guarda vacía y no impide entrar.
fn accepted_platform(name: &str) -> Option<Platform> {
    let accepted = laravel::config().section::<Devices>().platforms.clone();

    Platform::ALL
        .into_iter()
        .find(|platform| platform.name() == name && accepted.iter().any(|accepted| accepted == name))
}
