mod commands;
mod input;
mod numbering;
mod pages;
mod settings;

use laravel::auth::{Authenticate, RequireVerifiedEmail};
use laravel::prelude::*;
use laravel::schedule::Schedule;

use crate::config::toggles::Toggles;

pub fn web_routes(route: &mut Router, _toggles: &Toggles) {
    route
        .middleware(Authenticate)
        .middleware(RequireVerifiedEmail)
        .group(|route| {
            route.get("/settings", pages::edit);
            route.put("/settings", pages::update);
            route.delete("/settings/{key}", pages::destroy);
        });
}

pub fn api_routes(_route: &mut Router, _toggles: &Toggles) {}

pub fn schedule(_schedule: &mut Schedule, _toggles: &Toggles) {}
