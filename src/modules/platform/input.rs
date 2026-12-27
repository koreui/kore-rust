use std::collections::BTreeMap;

use serde_json::Value;

use crate::models::SettingPolicy;

/// Las reglas de cada valor dependen del catálogo: las aplica `settings::update`.
#[laravel::input]
#[validate(authorize(SettingPolicy::update))]
pub struct UpdateSettings {
    pub values: BTreeMap<String, Value>,
}
