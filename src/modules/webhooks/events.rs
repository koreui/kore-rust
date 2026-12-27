use laravel::event::Event;
use laravel::queue::Queueable;

/// Hay una entrega lista para salir. Se anuncia al confirmar la transacción que la escribió.
#[derive(Event, Queueable)]
pub struct WebhookDeliveryQueued {
    pub delivery_id: u64,
    pub event: String,
}
