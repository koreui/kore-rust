//! La puerta de servicio de la suite de Playwright: siembra estado y lee el correo sin pasar por
//! la interfaz. Cuándo existe lo decide `config::e2e`.

mod harness;
mod mailbox;

use laravel::container::Registrar;
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;
use laravel::schedule::Schedule;

use crate::config::e2e::{HarnessLocks, MAILER};
use crate::config::toggles::Toggles;

pub fn services(app: &mut Registrar, toggles: &Toggles) {
    if toggles.e2e_harness {
        app.mail().extend(MAILER, async |_app, _mailer| Ok(mailbox::Mailbox));

        return;
    }

    let closed = &app.config().section::<HarnessLocks>().closed;

    if !closed.is_empty() {
        tracing::warn!("E2E_HARNESS=true no tiene efecto. {}", closed.join(" "));
    }
}

pub fn web_routes(route: &mut Router, toggles: &Toggles) {
    if !toggles.e2e_harness {
        return;
    }

    // Sin CSRF: el cliente es Node, que no ha abierto antes ninguna página de la que sacar el token...
    route
        .prefix("/__e2e__")
        .without_middleware::<PreventRequestForgery>()
        .group(|route| {
            route.get("/ping", harness::ping);
            route.post("/login-as", harness::login_as);
            route.post("/logout", harness::logout);
            route.post("/users", harness::store_user);
            route.delete("/users", harness::destroy_user);
            route.post("/notify", harness::notify);
            route.get("/mail/last", harness::last_mail);
            route.delete("/mail", harness::clear_mail);
            route.post("/throttle/clear", harness::clear_throttle);
            route.post("/command", harness::run_command);
        });
}

pub fn api_routes(_route: &mut Router, _toggles: &Toggles) {}

pub fn schedule(_schedule: &mut Schedule, _toggles: &Toggles) {}
