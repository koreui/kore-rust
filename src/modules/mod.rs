//! Un módulo por dominio. Cada uno declara sus archivos con `mod` privado y expone sólo sus
//! funciones de rutas, su agenda y sus eventos: importar el interior de otro módulo no compila.
//!
//! Cada módulo pregunta por su propio toggle dentro de esas funciones.

use laravel::console::Commands;
use laravel::container::Registrar;
use laravel::prelude::*;
use laravel::schedule::Schedule;
use utoipa::openapi::OpenApi;

use crate::config::toggles::Toggles;

pub mod auth;
pub mod backup;
pub mod devices;
pub mod docs;
pub mod e2e;
pub mod files;
pub mod health;
pub mod mx;
pub mod notifications;
pub mod pdf;
pub mod platform;
pub mod tenancy;
pub mod users;
pub mod webhooks;

/// Los contratos de `core::contracts` que implementan los módulos encendidos.
pub fn services(app: &mut Registrar, toggles: &Toggles) {
    devices::services(app, toggles);
    e2e::services(app, toggles);
    files::services(app, toggles);
    notifications::services(app, toggles);
    pdf::services(app, toggles);
}

pub fn web_routes(route: &mut Router, toggles: &Toggles) {
    auth::web_routes(route, toggles);
    users::web_routes(route, toggles);
    devices::web_routes(route, toggles);
    docs::web_routes(route, toggles);
    e2e::web_routes(route, toggles);
    files::web_routes(route, toggles);
    health::web_routes(route);
    mx::web_routes(route, toggles);
    notifications::web_routes(route, toggles);
    pdf::web_routes(route, toggles);
    platform::web_routes(route, toggles);
    tenancy::web_routes(route, toggles);
    webhooks::web_routes(route, toggles);
}

pub fn api_routes(route: &mut Router, toggles: &Toggles) {
    auth::api_routes(route, toggles);
    users::api_routes(route, toggles);
    devices::api_routes(route, toggles);
    docs::api_routes(route, toggles);
    e2e::api_routes(route, toggles);
    files::api_routes(route, toggles);
    mx::api_routes(route, toggles);
    notifications::api_routes(route, toggles);
    pdf::api_routes(route, toggles);
    platform::api_routes(route, toggles);
    tenancy::api_routes(route, toggles);
    webhooks::api_routes(route, toggles);
}

/// La especificación OpenAPI de las rutas encendidas, sin el prefijo de la versión. Una ruta de la
/// API que falte aquí hace fallar `tests/api_docs.rs`.
pub fn api_docs(toggles: &Toggles) -> OpenApi {
    let mut api = auth::api_docs().merge_from(users::api_docs());

    if toggles.devices {
        api = api.merge_from(devices::api_docs());
    }
    if toggles.notifications {
        api = api.merge_from(notifications::api_docs());
    }
    if toggles.mx {
        api = api.merge_from(mx::api_docs());
    }

    api
}

pub fn schedule(schedule: &mut Schedule, toggles: &Toggles) {
    auth::schedule(schedule, toggles);
    backup::schedule(schedule, toggles);
    users::schedule(schedule, toggles);
    devices::schedule(schedule, toggles);
    docs::schedule(schedule, toggles);
    e2e::schedule(schedule, toggles);
    files::schedule(schedule, toggles);
    health::schedule(schedule);
    mx::schedule(schedule, toggles);
    notifications::schedule(schedule, toggles);
    pdf::schedule(schedule, toggles);
    platform::schedule(schedule, toggles);
    tenancy::schedule(schedule, toggles);
    webhooks::schedule(schedule, toggles);
}

/// Los comandos que sólo existen con su módulo encendido. Los demás se descubren solos.
pub fn commands(commands: &mut Commands, toggles: &Toggles) {
    mx::commands(commands, toggles);
}
