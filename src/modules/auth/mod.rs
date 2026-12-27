mod account;
mod api;
mod authenticators;
mod challenge;
mod commands;
mod confirmation;
mod dashboard;
mod dev_accounts;
pub mod events;
mod invitations;
mod listeners;
mod magic_links;
mod passkeys;
mod passwords;
mod profile;
mod registration;
mod sessions;
mod social;
mod tokens;
mod two_factor;
mod verification;
mod webauthn;

use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequirePassword, RequireVerifiedEmail};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use laravel::schedule::Schedule;
use utoipa::OpenApi as _;
use utoipa::openapi::OpenApi;

use crate::config::toggles::Toggles;

pub use account::{require_active_account, require_active_api_account};

pub fn web_routes(route: &mut Router, toggles: &Toggles) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/register", registration::create);
        route.post("/register", registration::store);
        route.get("/forgot-password", passwords::request);
        route.post("/forgot-password", passwords::email);
        route.get("/reset-password/{token}", passwords::edit);
        route.post("/reset-password", passwords::reset);

        // El framework no arranca sin esta página; con el toggle apagado, responde 404...
        route.get("/two-factor-challenge", challenge::create);

        if toggles.two_factor {
            route.post("/two-factor-challenge", challenge::store);
        }

        if toggles.magic_links {
            route.get("/magic-link", magic_links::create);
            route.post("/magic-link", magic_links::store);
            route.post("/magic-link/verify", magic_links::verify);
        }

        if toggles.passkeys {
            route.middleware(throttle_passkeys()).group(|route| {
                route.get("/passkeys/login/options", passkeys::login_options);
                route.post("/passkeys/login", passkeys::login);
            });
        }

        if toggles.social_login {
            route.get("/auth/{provider}/redirect", social::redirect);
            route.get("/auth/{provider}/callback", social::callback);
        }
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        route.get("/email/verify", verification::notice);
        route
            .post("/email/verification-notification", verification::resend)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get("/email/verify/{id}/{hash}", verification::verify)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));

        route.get("/user/confirm-password", confirmation::create);
        route
            .post("/user/confirm-password", confirmation::store)
            .middleware(Throttle::per_minute(6).bucket("confirm-password"));

        route.get("/user/profile", profile::edit);
        route.put("/user/profile-information", profile::update);
        route
            .put("/user/password", passwords::update)
            .middleware(Throttle::per_minute(6).bucket("update-password"));

        if toggles.two_factor {
            route.middleware(RequirePassword::default()).group(|route| {
                route.get("/user/two-factor-authentication", two_factor::show);
                route.post("/user/two-factor-authentication", two_factor::store);
                route.delete("/user/two-factor-authentication", two_factor::destroy);
                route.post("/user/confirmed-two-factor-authentication", two_factor::confirm);
                route.post("/user/two-factor-recovery-codes", two_factor::regenerate_recovery_codes);
            });
        }

        if toggles.passkeys {
            route.middleware(throttle_passkeys()).group(|route| {
                route.get("/passkeys/confirm/options", passkeys::confirmation_options);
                route.post("/passkeys/confirm", passkeys::confirm);
            });

            route
                .middleware(RequireVerifiedEmail)
                .middleware(RequirePassword::default())
                .group(|route| {
                    route.get("/user/passkeys", passkeys::index);
                    route
                        .get("/user/passkeys/options", passkeys::registration_options)
                        .middleware(throttle_passkeys());
                    route
                        .post("/user/passkeys", passkeys::store)
                        .middleware(throttle_passkeys());
                    route.delete("/user/passkeys/{passkey}", passkeys::destroy);
                });
        }

        if toggles.invitations {
            route.get("/account/pending", account::pending);
        }

        route.middleware(RequireVerifiedEmail).group(|route| {
            route.get("/dashboard", dashboard::show);

            if toggles.invitations {
                route.get("/invitations", invitations::index);
                route.get("/invitations/create", invitations::create);
                route.post("/invitations", invitations::store);
                route.delete("/invitations/{invitation_code}", invitations::destroy);
            }
        });
    });

    route
        .middleware(dev_accounts::only_in_local)
        .middleware(Authenticate)
        .group(|route| {
            route.get("/dev/switch-account", dev_accounts::index);
            route.post("/dev/switch-account/{user}", dev_accounts::switch);
        });
}

pub fn api_routes(route: &mut Router, _toggles: &Toggles) {
    route
        .post("/auth/login", api::login)
        .middleware(api::throttle_credentials);

    route.middleware(Authenticate).group(|route| {
        route
            .post("/auth/refresh", api::refresh)
            .middleware(api::throttle_credentials);
        route.post("/auth/logout", api::logout);
        route.post("/auth/logout-all", api::logout_all);
        route.get("/auth/me", api::me);
        route.get("/user", api::user);
    });
}

pub fn api_docs() -> OpenApi {
    api::ApiDocs::openapi()
}

pub fn schedule(schedule: &mut Schedule, toggles: &Toggles) {
    if toggles.api {
        schedule.command("auth:prune-tokens").daily();
    }

    if toggles.invitations {
        schedule
            .command("invitations:prune")
            .daily_at("04:45")
            .without_overlapping()
            .on_one_runner();
    }
}

/// Cada ceremonia gasta dos peticiones, y una oficina entera comparte la IP en el login.
fn throttle_passkeys() -> Throttle {
    Throttle::per_minute(30).bucket("passkeys")
}
