use laravel::validation::{Field, RuleError, ValidationRule};
use serde::Serialize;

use super::target::PublicEndpoint;
use crate::config::webhooks::EVENTS;
use crate::models::{WebhookEndpoint, WebhookEndpointPolicy};

/// Un evento del catálogo, o el comodín.
struct KnownEvent;

impl ValidationRule for KnownEvent {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let event = field.value.and_then(|value| value.as_str());

        if event.is_some_and(|event| event_choices().any(|choice| choice.value == event)) {
            return Ok(());
        }

        Err(field.reject("El evento elegido no está en el catálogo."))
    }
}

#[laravel::input]
#[validate(authorize(WebhookEndpointPolicy::create))]
pub struct StoreEndpoint {
    #[validate(required, max_length(255), label = "nombre")]
    pub name: String,
    #[validate(bail, required, url, max_length(2048), PublicEndpoint, label = "URL de destino")]
    pub url: String,
    #[validate(required, each(KnownEvent), label = "eventos")]
    pub events: Vec<String>,
    pub active: bool,
}

#[laravel::input]
#[validate(authorize(WebhookEndpointPolicy::update, route))]
pub struct UpdateEndpoint {
    #[validate(required, max_length(255), label = "nombre")]
    pub name: String,
    #[validate(bail, required, url, max_length(2048), PublicEndpoint, label = "URL de destino")]
    pub url: String,
    #[validate(required, each(KnownEvent), label = "eventos")]
    pub events: Vec<String>,
    pub active: bool,
}

#[derive(Serialize)]
pub struct EventChoice {
    pub value: &'static str,
    pub label: &'static str,
}

pub fn event_choices() -> impl Iterator<Item = EventChoice> {
    let all = EventChoice {
        value: WebhookEndpoint::ALL_EVENTS,
        label: "Todos los eventos, incluidos los que se añadan más adelante",
    };

    std::iter::once(all).chain(EVENTS.iter().map(|&(value, label)| EventChoice { value, label }))
}
