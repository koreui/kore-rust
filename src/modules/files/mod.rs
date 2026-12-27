mod commands;
mod compression;
pub mod events;
mod jobs;
mod serve;
mod store;
mod sync;

use std::sync::Arc;

use laravel::container::Registrar;
use laravel::http::middleware::ValidateSignature;
use laravel::prelude::*;
use laravel::schedule::Schedule;

use crate::config::toggles::Toggles;
use crate::core::contracts::files::FileStore;

pub fn services(app: &mut Registrar, toggles: &Toggles) {
    if toggles.files {
        app.instance_as(Arc::new(store::SlotFileStore) as Arc<dyn FileStore>);
    }
}

pub fn web_routes(route: &mut Router, toggles: &Toggles) {
    if !toggles.files {
        return;
    }

    route
        .get("/files/{file}", serve::show)
        .middleware(serve::throttle_by_ip)
        .middleware(ValidateSignature);
}

pub fn api_routes(_route: &mut Router, _toggles: &Toggles) {}

pub fn schedule(schedule: &mut Schedule, toggles: &Toggles) {
    if toggles.files {
        // Detrás del respaldo de las 02:00, que conserva una noche más lo que se purgue...
        schedule
            .command("files:cleanup --days=30")
            .daily_at("04:30")
            .without_overlapping()
            .on_one_runner();
    }
}
