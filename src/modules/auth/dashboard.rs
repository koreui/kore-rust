use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::prelude::*;
use serde_json::json;

use crate::core::access::{Permission, permission_groups};
use crate::models::User;

#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    if !user.has_permission(Permission::DashboardView) {
        return Err(laravel::abort(403));
    }

    let stats = json!([
        { "icon": "users", "label": lang::get!("Usuarios totales"), "value": User::query().count().await? },
        { "icon": "permissions", "label": lang::get!("Permisos del sistema"), "value": Permission::ALL.len() },
        { "icon": "modules", "label": lang::get!("Módulos activos"), "value": permission_groups().len() },
    ]);

    Ok(inertia::render("Dashboard", props! { stats }))
}
