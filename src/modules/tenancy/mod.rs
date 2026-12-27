mod commands;
mod domains;
mod middleware;
mod pages;
mod provider;

use laravel::prelude::*;
use laravel::schedule::Schedule;

use self::middleware::tenants_only;
pub use self::provider::TenancyProvider;
use crate::config::toggles::Toggles;

/// Las rutas de los inquilinos. En un dominio central no existen.
pub fn web_routes(route: &mut Router, toggles: &Toggles) {
    if !toggles.tenancy {
        return;
    }

    route.middleware(tenants_only).group(|route| {
        route.get("/", pages::home);
    });
}

pub fn api_routes(_route: &mut Router, _toggles: &Toggles) {}

pub fn schedule(_schedule: &mut Schedule, _toggles: &Toggles) {}
