use ferrum_webhooks::WebhookPublisher;
use laravel::event::{Event, listener};
use serde_json::json;

use crate::config::toggles::toggles;
use crate::modules::auth::events::ApiTokenIssued;

/// Corre dentro de la transacción que emite el token, para que la fila del outbox se confirme o se
/// revierta con ella.
#[listener(at_dispatch)]
async fn publish_api_token_issued(event: Event<ApiTokenIssued>) -> laravel::Result<()> {
    if !toggles().webhooks {
        return Ok(());
    }

    let publisher = laravel::resolve::<dyn WebhookPublisher>().await?;

    publisher
        .publish(
            "auth.api_token.issued",
            json!({
                "user": { "id": event.user.id, "email": event.user.email },
                "token": { "name": event.token_name },
                "client": { "platform": event.platform, "app_version": event.app_version },
            }),
        )
        .await
}
