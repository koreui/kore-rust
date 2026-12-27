use std::sync::Arc;

use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use super::commands::{DispatchWebhooks, PruneWebhooks};
use super::publisher::OutboxWebhookPublisher;
use super::target::WebhookClient;
use crate::config::toggles::Toggles;
use crate::config::webhooks::Webhooks;
use crate::core::contracts::webhooks::WebhookPublisher;

/// Registra el contrato y los comandos sólo con el módulo encendido.
pub struct WebhooksProvider;

impl ServiceProvider for WebhooksProvider {
    fn register(&self, app: &mut Registrar) {
        if !app.config().section::<Toggles>().webhooks {
            return;
        }

        let client = WebhookClient::new(app.config().section::<Webhooks>());

        app.instance(client);
        app.instance_as(Arc::new(OutboxWebhookPublisher) as Arc<dyn WebhookPublisher>);
        app.commands().add::<DispatchWebhooks>().add::<PruneWebhooks>();
    }
}
