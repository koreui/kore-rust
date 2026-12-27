mod links;
mod markdown;
mod pages;
mod repository;

use laravel::prelude::*;
use laravel::schedule::Schedule;

use crate::config::toggles::Toggles;

/// Sin sesión: los mismos documentos están en el repositorio. Quien decide si se sirven es el toggle.
pub fn web_routes(route: &mut Router, toggles: &Toggles) {
    if !toggles.docs {
        return;
    }

    route.get("/docs", pages::index);
    route.get("/docs/{*path}", pages::show);
}

pub fn api_routes(_route: &mut Router, _toggles: &Toggles) {}

pub fn schedule(_schedule: &mut Schedule, _toggles: &Toggles) {}
