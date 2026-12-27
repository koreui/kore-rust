//! Comprobaciones de la instalación: `/health` para personas, `/health/json` para monitores.

mod checks;
mod commands;
mod heartbeat;
mod pages;
mod results;

use laravel::auth::Authenticate;
use laravel::prelude::*;
use laravel::schedule::Schedule;

pub fn web_routes(route: &mut Router) {
    route.get("/health", pages::show).middleware(Authenticate);
    route.get("/health/json", pages::json);
}

pub fn schedule(schedule: &mut Schedule) {
    schedule
        .command("health:check")
        .every_minute()
        .without_overlapping()
        .on_one_runner();
    schedule
        .command("health:schedule-check-heartbeat")
        .every_minute()
        .on_one_runner();
}
