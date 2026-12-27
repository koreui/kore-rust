mod amount;
mod api;
mod commands;
mod input;
mod postal_codes;
mod sepomex;

use laravel::console::Commands;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use laravel::schedule::Schedule;
use utoipa::OpenApi as _;
use utoipa::openapi::OpenApi;

use crate::config::toggles::Toggles;
use crate::core::api::cacheable;

/// La consulta del componente `PostalCodeField`, que también funciona con la API apagada.
pub fn web_routes(route: &mut Router, toggles: &Toggles) {
    if !toggles.mx {
        return;
    }

    route
        .get("/mx/postal-codes/{postalCode}", api::postal_code)
        .middleware(Throttle::per_minute(60).bucket("mx"))
        .middleware(cacheable(3600));
}

/// Públicas: el catálogo lo es, y se consulta en formularios de alta, antes de tener sesión.
pub fn api_routes(route: &mut Router, toggles: &Toggles) {
    if !toggles.mx {
        return;
    }

    route.prefix("/mx").middleware(cacheable(3600)).group(|route| {
        route.get("/amount-in-words", api::amount_in_words);
        route.get("/postal-codes/{postalCode}", api::postal_code);
    });
}

pub fn api_docs() -> OpenApi {
    api::ApiDocs::openapi()
}

pub fn schedule(_schedule: &mut Schedule, _toggles: &Toggles) {}

pub fn commands(commands: &mut Commands, toggles: &Toggles) {
    if toggles.mx {
        commands.add::<commands::ImportSepomex>();
    }
}
