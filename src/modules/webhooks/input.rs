use ferrum_webhooks::endpoints::EndpointData;
use ferrum_webhooks::{KnownEvent, PublicEndpoint};

use super::policy::WebhookEndpointPolicy;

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

impl From<StoreEndpoint> for EndpointData {
    fn from(input: StoreEndpoint) -> Self {
        Self {
            name: input.name,
            url: input.url,
            events: input.events,
            active: input.active,
        }
    }
}

impl From<UpdateEndpoint> for EndpointData {
    fn from(input: UpdateEndpoint) -> Self {
        Self {
            name: input.name,
            url: input.url,
            events: input.events,
            active: input.active,
        }
    }
}
