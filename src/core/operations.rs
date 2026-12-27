use laravel::auth::policy;

use crate::core::access::Role;
use crate::models::User;

/// Las pantallas de operación enumeran la infraestructura o la API entera: sólo el
/// superadministrador, sea cual sea el resto de sus permisos.
pub struct OperationsPolicy;

#[policy]
impl OperationsPolicy {
    pub fn view_health(user: &User) -> bool {
        user.role == Role::Superadmin
    }

    pub fn view_api_docs(user: &User) -> bool {
        user.role == Role::Superadmin
    }
}
