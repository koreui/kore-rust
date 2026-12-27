use laravel::model::{create, update};
use laravel::str;

use super::input::{StoreEndpoint, UpdateEndpoint};
use crate::models::{User, WebhookEndpoint};

/// El secreto lo genera el servidor: el suscriptor sólo lo copia una vez.
pub async fn create(actor: &User, input: StoreEndpoint) -> laravel::Result<WebhookEndpoint> {
    create!(WebhookEndpoint {
        uuid: str::uuid(),
        name: input.name,
        url: input.url,
        secret: WebhookEndpoint::generate_secret(),
        subscribed_events: input.events,
        active: input.active,
        created_by: actor.id,
    })
    .await
}

pub async fn update(mut endpoint: WebhookEndpoint, input: UpdateEndpoint) -> laravel::Result<WebhookEndpoint> {
    update!(endpoint {
        name: input.name,
        url: input.url,
        subscribed_events: input.events,
        active: input.active,
    })
    .await?;

    Ok(endpoint)
}

/// Sin periodo de gracia: se rota cuando la clave anterior se considera comprometida.
pub async fn rotate_secret(mut endpoint: WebhookEndpoint) -> laravel::Result<WebhookEndpoint> {
    update!(endpoint {
        secret: WebhookEndpoint::generate_secret()
    })
    .await?;

    Ok(endpoint)
}
