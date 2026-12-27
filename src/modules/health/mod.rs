//! La página `/health` y la comprobación de las copias. Lo demás, también `/health/json`, es de
//! `kore-health-rust`.

mod backups;
mod pages;

use kore_health::RegistersHealthChecks as _;
use laravel::auth::Authenticate;
use laravel::container::Registrar;
use laravel::prelude::*;

use crate::config::toggles::Toggles;

pub fn services(app: &mut Registrar, toggles: &Toggles) {
    if toggles.backup {
        app.health_checks().add(backups::BackupsCheck);
    }
}

pub fn web_routes(route: &mut Router) {
    route.get("/health", pages::show).middleware(Authenticate);
}
