//! Núcleo compartido por los módulos. No depende de ninguno (lo verifica `tests/architecture.rs`).

pub mod access;
pub mod account;
pub mod alerts;
pub mod api;
pub mod audit;
pub mod client_version;
pub mod contracts;
pub mod errors;
pub mod features;
pub mod inbox;
pub mod inertia;
pub mod landing;
pub mod numbered;
pub mod openapi;
pub mod operations;
pub mod production;
pub mod security;
pub mod sentry;
pub mod tables;
pub mod tenancy;
pub mod webhooks;
