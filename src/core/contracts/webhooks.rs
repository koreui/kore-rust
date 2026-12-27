use async_trait::async_trait;
use serde_json::Value;

/// Encola la entrega de un evento a los endpoints suscritos. El evento debe estar en el catálogo.
#[async_trait]
pub trait WebhookPublisher: Send + Sync {
    async fn publish(&self, event: &str, payload: Value) -> laravel::Result<()>;
}
