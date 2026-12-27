mod actions;
mod api;
mod commands;
mod listeners;
mod push_tokens;

use std::sync::Arc;

use laravel::auth::Authenticate;
use laravel::container::Registrar;
use laravel::prelude::*;
use laravel::schedule::Schedule;
use utoipa::OpenApi as _;
use utoipa::openapi::OpenApi;

use crate::config::toggles::Toggles;
use crate::core::contracts::push::PushTokenDirectory;

pub fn services(app: &mut Registrar, toggles: &Toggles) {
    if toggles.devices {
        app.instance_as(Arc::new(push_tokens::DevicePushTokens) as Arc<dyn PushTokenDirectory>);
        app.commands().add::<commands::CleanupDevices>();
    }
}

pub fn web_routes(_route: &mut Router, _toggles: &Toggles) {}

pub fn api_routes(route: &mut Router, toggles: &Toggles) {
    if !toggles.devices {
        return;
    }

    route.middleware(Authenticate).group(|route| {
        route.get("/devices", api::index);
        route.put("/devices/current/push-token", api::update_push_token);
        route.delete("/devices/{device}", api::destroy);
    });
}

pub fn api_docs() -> OpenApi {
    api::ApiDocs::openapi()
}

pub fn schedule(schedule: &mut Schedule, toggles: &Toggles) {
    if toggles.devices {
        // Detrás del respaldo de las 02:00, que conserva una noche más lo que se purgue...
        schedule
            .command("devices:cleanup")
            .daily_at("04:00")
            .without_overlapping()
            .on_one_runner();
    }
}
