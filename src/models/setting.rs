use laravel::auth::policy;
use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

use super::User;
use crate::core::access::Permission;

/// Un ajuste guardado. La clave que no tiene fila vale lo que diga `src/config/settings.rs`.
#[model]
pub struct Setting {
    pub id: u64,
    pub key: String,
    pub value: Option<Value>,
    pub changed_by: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct SettingPolicy;

#[policy]
impl SettingPolicy {
    pub fn view(user: &User) -> bool {
        user.has_permission(Permission::SettingsManage)
    }

    pub fn update(user: &User) -> bool {
        user.has_permission(Permission::SettingsManage)
    }
}
