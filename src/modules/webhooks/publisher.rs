use async_trait::async_trait;
use laravel::model::create;
use laravel::str;
use serde_json::Value;

use super::events::WebhookDeliveryQueued;
use crate::config::webhooks::EVENTS;
use crate::core::contracts::webhooks::WebhookPublisher;
use crate::models::{DeliveryStatus, WebhookDelivery, WebhookEndpoint};

/// Escribe una fila por endpoint activo y suscrito, dentro de la transacción de quien publica: si
/// ésta se revierte, no sale ningún webhook. Un endpoint apagado no acumula cola.
pub struct OutboxWebhookPublisher;

#[async_trait]
impl WebhookPublisher for OutboxWebhookPublisher {
    async fn publish(&self, event: &str, payload: Value) -> laravel::Result<()> {
        if !EVENTS.iter().any(|(name, _)| *name == event) {
            return Err(laravel::Error::msg(format!(
                "El evento «{event}» no está en el catálogo de src/config/webhooks.rs.",
            )));
        }

        let endpoints = WebhookEndpoint::query()
            .filter(WebhookEndpoint::active.eq(true))
            .order_by(WebhookEndpoint::id.asc())
            .get()
            .await?;

        for endpoint in endpoints.iter().filter(|endpoint| endpoint.subscribes_to(event)) {
            let delivery = create!(WebhookDelivery {
                uuid: str::uuid(),
                endpoint_id: endpoint.id,
                event,
                payload: payload.clone(),
                status: DeliveryStatus::Pending,
                next_attempt_at: laravel::now(),
            })
            .await?;

            WebhookDeliveryQueued {
                delivery_id: delivery.id,
                event: delivery.event,
            }
            .dispatch()
            .await?;
        }

        Ok(())
    }
}
