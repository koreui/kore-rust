use laravel::prelude::*;

use crate::config::toggles::Toggles;
use crate::modules;

/// Laravel antepone `/api`, así que todo vive en `/api/v1`. El límite general y la auditoría los
/// pone el grupo `api` en `src/app.rs`.
pub fn routes(route: &mut Router, toggles: &Toggles) {
    if !toggles.api {
        return;
    }

    route.prefix("/v1").group(|route| modules::api_routes(route, toggles));
}
