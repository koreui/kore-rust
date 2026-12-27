mod actions;
mod api;
mod commands;
mod input;
mod listeners;
mod listing;
mod messages;
mod notifier;
mod pages;
mod preferences;

use std::sync::Arc;

use laravel::auth::{Authenticate, RequireVerifiedEmail};
use laravel::container::Registrar;
use laravel::prelude::*;
use laravel::schedule::Schedule;
use utoipa::OpenApi as _;
use utoipa::openapi::OpenApi;

use crate::config::toggles::Toggles;
use crate::core::contracts::notifications::Notifier;

pub fn services(app: &mut Registrar, toggles: &Toggles) {
    if toggles.notifications {
        app.instance_as(Arc::new(notifier::InboxNotifier) as Arc<dyn Notifier>);
        app.commands().add::<commands::PruneNotifications>();
    }
}

pub fn web_routes(route: &mut Router, toggles: &Toggles) {
    if !toggles.notifications {
        return;
    }

    route
        .prefix("/notifications")
        .middleware(Authenticate)
        .middleware(RequireVerifiedEmail)
        .group(|route| {
            route.get("/", pages::index);
            route.get("/bell", pages::bell);
            route.post("/read-all", pages::read_all);
            route.post("/{notification}/read", pages::read);
            route.get("/preferences", pages::preferences);
            route.put("/preferences", pages::update_preferences);
        });
}

pub fn api_routes(route: &mut Router, toggles: &Toggles) {
    if !toggles.notifications {
        return;
    }

    route.prefix("/me").middleware(Authenticate).group(|route| {
        route.get("/notifications", api::index);
        route.post("/notifications/read-all", api::read_all);
        route.post("/notifications/{notification}/read", api::read);
        route.get("/notification-preferences", api::preferences);
        route.put("/notification-preferences", api::update_preference);
    });
}

pub fn api_docs() -> OpenApi {
    api::ApiDocs::openapi()
}

pub fn schedule(schedule: &mut Schedule, toggles: &Toggles) {
    if toggles.notifications {
        // Detrás del respaldo de las 02:00, que conserva una noche más lo que se purgue...
        schedule
            .command("notifications:prune")
            .daily_at("04:45")
            .without_overlapping()
            .on_one_runner();
    }
}
