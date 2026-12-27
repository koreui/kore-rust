mod actions;
mod commands;
mod delivery;
pub mod events;
mod input;
mod listeners;
mod listing;
mod pages;
mod provider;
mod publisher;
mod target;

use laravel::auth::{Authenticate, RequireVerifiedEmail};
use laravel::prelude::*;
use laravel::schedule::Schedule;

pub use self::provider::WebhooksProvider;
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

pub fn schedule(schedule: &mut Schedule, toggles: &Toggles) {
    if !toggles.webhooks {
        return;
    }

    schedule
        .command("webhooks:dispatch")
        .every_minute()
        .without_overlapping()
        .on_one_runner();
    schedule
        .command("webhooks:prune")
        .daily_at("04:45")
        .without_overlapping()
        .on_one_runner();
}
