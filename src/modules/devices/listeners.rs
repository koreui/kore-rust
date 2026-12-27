use laravel::event::{Event, listener};
use laravel::model::update;

use super::actions;
use crate::config::toggles::toggles;
use crate::models::Device;
use crate::modules::auth::events::{ApiTokenIssued, ApiTokenRevoked};

/// Un token sin `device_id` (del panel o de un comando) no identifica ningún aparato.
#[listener]
async fn register_device(event: Event<ApiTokenIssued>) -> laravel::Result<()> {
    if !toggles().devices {
        return Ok(());
    }

    match (event.device_id.as_deref(), event.replaces) {
        (Some(device_id), _) if !device_id.is_empty() => actions::register(&event, device_id).await,
        (_, Some(replaced)) => actions::follow_token(&event, replaced).await,
        _ => Ok(()),
    }
}

/// Sólo los activos: tocar los ya revocados reiniciaría su plazo de retención.
#[listener]
async fn revoke_devices(event: Event<ApiTokenRevoked>) -> laravel::Result<()> {
    if !toggles().devices {
        return Ok(());
    }

    let mut devices = Device::query()
        .filter(Device::user_id.eq(event.user.id))
        .filter(Device::is_active());

    if let Some(token_id) = event.token_id {
        devices = devices.filter(Device::access_token_id.eq(token_id));
    }

    update!(devices {
        revoked_at: laravel::now()
    })
    .await?;

    Ok(())
}
