pub mod api;
pub mod backup;
mod cors;
mod database;
pub mod dev;
pub mod devices;
pub mod docs;
pub mod e2e;
pub mod features;
pub mod files;
pub mod health;
pub mod mx;
pub mod notifications;
pub mod numbering;
pub mod passkeys;
pub mod pdf;
pub mod security;
pub mod services;
pub mod settings;
pub mod tenancy;
pub mod toggles;
pub mod webhooks;

use laravel::config::{Config, Env};

/// Las secciones que no son un campo por variable y no pueden derivar `Section`.
pub fn catalogs(config: &mut Config, env: &Env) {
    config.set(numbering::numbering());
    config.set(settings::settings(env));
    e2e::enforce(config);
}
