mod actions;
mod api;
mod avatar;
mod commands;
pub mod events;
mod input;
mod listeners;
mod listing;
mod pages;
mod status;

use laravel::auth::{Authenticate, RequireScopes, RequireVerifiedEmail};
use laravel::prelude::*;
use laravel::schedule::Schedule;
use utoipa::OpenApi as _;
use utoipa::openapi::OpenApi;

use crate::config::toggles::Toggles;
use crate::core::access::Permission;

pub fn web_routes(route: &mut Router, toggles: &Toggles) {
    route
        .middleware(Authenticate)
        .middleware(RequireVerifiedEmail)
        .group(|route| {
            route.get("/users", pages::index);
            route.get("/users/create", pages::create);
            route.post("/users", pages::store);
            route.get("/users/{user}/edit", pages::edit);
            route.put("/users/{user}", pages::update);
            route.delete("/users/{user}", pages::destroy);

            if toggles.invitations {
                route.put("/users/{user}/status", status::update);
            }

            if toggles.files {
                route.post("/users/{user}/avatar", avatar::store);
                route.delete("/users/{user}/avatar", avatar::destroy);
            }
        });
}

/// El scope limita al token; la policy, a su dueño. Hacen falta los dos.
pub fn api_routes(route: &mut Router, _toggles: &Toggles) {
    let scope = |permission: Permission| RequireScopes::all([permission.name()]);

    route.middleware(Authenticate).group(|route| {
        route.get("/users", api::index).middleware(scope(Permission::UsersView));
        route
            .post("/users", api::store)
            .middleware(scope(Permission::UsersCreate));
        route
            .get("/users/{user}", api::show)
            .middleware(scope(Permission::UsersView));
        route
            .put("/users/{user}", api::update)
            .middleware(scope(Permission::UsersEdit));
        route
            .patch("/users/{user}", api::update)
            .middleware(scope(Permission::UsersEdit));
        route
            .delete("/users/{user}", api::destroy)
            .middleware(scope(Permission::UsersDelete));
    });
}

pub fn api_docs() -> OpenApi {
    api::ApiDocs::openapi()
}

pub fn schedule(schedule: &mut Schedule, _toggles: &Toggles) {
    schedule
        .command("activitylog:clean")
        .daily()
        .without_overlapping()
        .on_one_runner();
}
