//! Lo que un módulo ofrece a los demás. Quien lo consume pide `Inject<dyn Contrato>` (o
//! `laravel::resolve::<dyn Contrato>()`) y nunca importa el módulo que lo implementa.
//!
//! Con el módulo apagado el contrato no está registrado: comprueba antes su toggle.

pub mod backups;
pub mod files;
pub mod notifications;
pub mod numbering;
pub mod pdf;
pub mod push;
pub mod settings;
pub mod webhooks;
