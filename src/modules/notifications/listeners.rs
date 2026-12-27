use laravel::event::{Event, listener};
use laravel::lang;
use serde_json::json;

use crate::config::toggles::toggles;
use crate::core::contracts::notifications::{NotificationCategory, NotificationPayload, Notifier};
use crate::modules::auth::events::ApiTokenIssued;

/// Alguien entró con esta cuenta desde un cliente de la API: si no fue su dueño, aquí lo ve. Sin
/// push, que llegaría al mismo teléfono que acaba de entrar.
#[listener]
async fn notify_api_token_issued(event: Event<ApiTokenIssued>) -> laravel::Result<()> {
    if !toggles().notifications {
        return Ok(());
    }

    let payload = NotificationPayload {
        category: NotificationCategory::Account,
        data: json!({
            "token_id": event.token_id,
            "device_id": event.device_id,
            "platform": event.platform,
            "app_version": event.app_version,
        }),
        push: false,
        ..NotificationPayload::new(
            lang::get!("Nuevo inicio de sesión por API"),
            lang::get!("Se emitió un token para «:name».", name = event.token_name),
        )
    };

    laravel::resolve::<dyn Notifier>()
        .await?
        .notify(event.user.id, payload)
        .await
}
