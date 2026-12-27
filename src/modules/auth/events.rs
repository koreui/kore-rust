use laravel::event::Event;

use crate::models::User;

/// La cuenta pasó a estar activa. `activated_by` falta si se activó sola (p. ej. con una invitación).
#[derive(Event)]
pub struct AccountActivated {
    pub user: User,
    pub activated_by: Option<u64>,
}

#[derive(Event)]
pub struct ApiTokenIssued {
    pub user: User,
    pub token_id: u64,
    pub token_name: String,
    pub device_id: Option<String>,
    pub platform: Option<String>,
    pub app_version: Option<String>,
    /// El token al que sustituye, cuando se renueva.
    pub replaces: Option<u64>,
}

/// `token_id` falta cuando se revocaron todos.
#[derive(Event)]
pub struct ApiTokenRevoked {
    pub user: User,
    pub token_id: Option<u64>,
    pub reason: String,
}
