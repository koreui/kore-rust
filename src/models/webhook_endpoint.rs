use laravel::auth::policy;
use laravel::crypt::Encrypted;
use laravel::db::Json;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::str::{self, Uuid};
use laravel::time::Timestamp;

use super::{User, WebhookDelivery};
use crate::core::access::Permission;

/// Un suscriptor: a dónde se mandan los eventos y con qué clave se firman.
#[model(route_key = "uuid")]
pub struct WebhookEndpoint {
    #[serde(skip)]
    pub id: u64,
    pub uuid: Uuid,
    pub name: String,
    pub url: String,
    #[serde(skip)]
    pub secret: Encrypted<String>,
    pub subscribed_events: Json<Vec<String>>,
    #[default]
    pub active: bool,
    #[serde(skip)]
    pub created_by: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many(foreign_key = "endpoint_id")]
    pub deliveries: HasMany<WebhookDelivery>,
}

impl WebhookEndpoint {
    /// Suscribe también a los eventos que se añadan más adelante.
    pub const ALL_EVENTS: &str = "*";

    const SECRET_LENGTH: usize = 48;

    pub fn generate_secret() -> String {
        str::random(Self::SECRET_LENGTH)
    }

    pub fn subscribes_to(&self, event: &str) -> bool {
        self.subscribed_events
            .iter()
            .any(|subscribed| subscribed == Self::ALL_EVENTS || subscribed == event)
    }
}

pub struct WebhookEndpointPolicy;

#[policy]
impl WebhookEndpointPolicy {
    pub fn view_any(user: &User) -> bool {
        user.has_permission(Permission::WebhooksManage)
    }

    pub fn view(user: &User, _endpoint: &WebhookEndpoint) -> bool {
        user.has_permission(Permission::WebhooksManage)
    }

    pub fn create(user: &User) -> bool {
        user.has_permission(Permission::WebhooksManage)
    }

    pub fn update(user: &User, _endpoint: &WebhookEndpoint) -> bool {
        user.has_permission(Permission::WebhooksManage)
    }

    pub fn delete(user: &User, _endpoint: &WebhookEndpoint) -> bool {
        user.has_permission(Permission::WebhooksManage)
    }
}

#[factory(WebhookEndpoint)]
pub struct WebhookEndpointFactory;

impl WebhookEndpointFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<WebhookEndpoint> {
        create!(WebhookEndpoint {
            uuid: str::uuid(),
            name: fake.sentence(),
            url: "https://example.test/hooks",
            secret: WebhookEndpoint::generate_secret(),
            subscribed_events: vec![WebhookEndpoint::ALL_EVENTS.to_owned()],
            active: true,
        })
    }

    pub fn inactive(self) -> Self {
        self.state(|endpoint, _| endpoint.active(false))
    }

    pub fn subscribed_to(self, events: &[&str]) -> Self {
        let events: Vec<String> = events.iter().map(ToString::to_string).collect();

        self.state(move |endpoint, _| endpoint.subscribed_events(events.clone()))
    }
}
