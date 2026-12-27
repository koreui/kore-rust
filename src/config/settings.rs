use std::time::Duration;

use laravel::config::Env;
use laravel::time::ExactDuration;
use serde::Serialize;
use serde_json::Value;
use ts_rs::TS;

/// El control con el que se edita un ajuste y las reglas que cumple su valor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum SettingKind {
    String,
    Text,
    Email,
    Bool,
    Int,
}

#[derive(Clone, Debug)]
pub struct EditableSetting {
    pub key: &'static str,
    /// En español; su traducción va en `lang/en.json`.
    pub label: &'static str,
    pub kind: SettingKind,
    pub required: bool,
    pub default: Value,
}

impl EditableSetting {
    pub const fn new(key: &'static str, label: &'static str, kind: SettingKind) -> Self {
        Self {
            key,
            label,
            kind,
            required: false,
            default: Value::Null,
        }
    }

    #[must_use]
    pub const fn required(mut self) -> Self {
        self.required = true;
        self
    }

    #[must_use]
    pub fn default(mut self, value: impl Into<Value>) -> Self {
        self.default = value.into();
        self
    }
}

/// La lista cerrada de lo que se cambia desde `/settings`, con el valor que tiene cada clave
/// mientras nadie la guarda. La pantalla, la validación y `settings:show` salen de aquí.
#[derive(Clone, Debug)]
pub struct SettingsCatalog {
    /// `0` lee de la base en cada petición.
    pub cache_ttl: ExactDuration,
    pub editable: Vec<EditableSetting>,
}

impl SettingsCatalog {
    pub fn find(&self, key: &str) -> Option<&EditableSetting> {
        self.editable.iter().find(|setting| setting.key == key)
    }
}

pub(super) fn settings(env: &Env) -> SettingsCatalog {
    use SettingKind::{Email, String as Line, Text};

    let app_name: String = env.get("APP_NAME").unwrap_or_else(|| "Ferrum".to_owned());

    SettingsCatalog {
        cache_ttl: Duration::from_secs(env.get("SETTINGS_CACHE_TTL").unwrap_or(3600)).into(),
        editable: vec![
            EditableSetting::new("organization.name", "Nombre de la organización", Line)
                .required()
                .default(app_name),
            EditableSetting::new("organization.legal_name", "Razón social", Line),
            EditableSetting::new("organization.tax_id", "RFC o identificación fiscal", Line),
            EditableSetting::new("organization.address", "Dirección", Text),
            EditableSetting::new("organization.phone", "Teléfono", Line),
            EditableSetting::new("organization.email", "Correo de contacto", Email),
            EditableSetting::new("organization.logo_path", "Ruta del logotipo", Line),
        ],
    }
}
