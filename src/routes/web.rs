use laravel::prelude::*;

use crate::config::toggles::Toggles;
use crate::core::landing;
use crate::modules;

pub fn routes(route: &mut Router, toggles: &Toggles) {
    // Con inquilinos, `/` depende del dominio y la registra `modules::tenancy`...
    if !toggles.tenancy {
        route.get("/", landing::show);
    }

    modules::web_routes(route, toggles);

    route.fallback(async || laravel::abort(404));
}
