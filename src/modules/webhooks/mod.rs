mod input;
mod listeners;
mod listing;
mod pages;
mod policy;

use laravel::auth::{Authenticate, RequireVerifiedEmail};
use laravel::prelude::*;

use crate::config::toggles::Toggles;

pub fn web_routes(route: &mut Router, toggles: &Toggles) {
    if !toggles.webhooks {
        return;
    }

    route
        .prefix("/webhooks")
        .middleware(Authenticate)
        .middleware(RequireVerifiedEmail)
        .group(|route| {
            route.get("/", pages::index);
            route.get("/create", pages::create);
            route.post("/", pages::store);
            route.get("/{webhook_endpoint}", pages::show);
            route.get("/{webhook_endpoint}/edit", pages::edit);
            route.put("/{webhook_endpoint}", pages::update);
            route.delete("/{webhook_endpoint}", pages::destroy);
            route.post("/{webhook_endpoint}/secret", pages::rotate_secret);
            route
                .post(
                    "/{webhook_endpoint}/deliveries/{webhook_delivery}/retry",
                    pages::retry_delivery,
                )
                .scope_bindings();
        });
}

pub fn api_routes(_route: &mut Router, _toggles: &Toggles) {}
