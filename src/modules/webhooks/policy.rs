use ferrum_webhooks::WebhookEndpoint;
use laravel::auth::policy;

use crate::core::access::Permission;
use crate::models::User;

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
