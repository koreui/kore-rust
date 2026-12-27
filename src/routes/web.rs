use ferrum_tenancy::{central_routes, tenant_routes};
use laravel::config::Config;
use laravel::prelude::*;

use crate::config::toggles::Toggles;
use crate::core::landing;
use crate::modules::{self, tenancy};

pub fn routes(route: &mut Router, config: &Config) {
    // Con inquilinos, `/` depende del dominio...
    central_routes(route, config, |route| {
        route.get("/", landing::show);
    });
    tenant_routes(route, config, |route| {
        route.get("/", tenancy::home);
    });

    modules::web_routes(route, config.section::<Toggles>());

    route.fallback(async || laravel::abort(404));
}
