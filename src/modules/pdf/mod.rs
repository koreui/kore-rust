mod brand;
mod preview;
mod renderer;

use std::sync::Arc;

use laravel::auth::Authenticate;
use laravel::container::Registrar;
use laravel::prelude::*;
use laravel::schedule::Schedule;

use crate::config::toggles::Toggles;
use crate::core::contracts::pdf::PdfRenderer;

pub fn services(app: &mut Registrar, toggles: &Toggles) {
    if toggles.pdf {
        app.instance_as(Arc::new(renderer::GotenbergRenderer) as Arc<dyn PdfRenderer>);
    }
}

pub fn web_routes(route: &mut Router, toggles: &Toggles) {
    if !toggles.pdf {
        return;
    }

    route.middleware(Authenticate).group(|route| {
        route.get("/pdf/preview", preview::show);
        route.get("/pdf/preview/download", preview::download);
    });
}

pub fn api_routes(_route: &mut Router, _toggles: &Toggles) {}

pub fn schedule(_schedule: &mut Schedule, _toggles: &Toggles) {}
