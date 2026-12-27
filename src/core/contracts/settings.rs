use std::collections::BTreeMap;

use async_trait::async_trait;
use serde::Serialize;
use serde_json::Value;

/// Ajustes editables de la instalación. Una clave que no está en el catálogo es un error.
#[async_trait]
pub trait Settings: Send + Sync {
    async fn get(&self, key: &str) -> laravel::Result<Value>;
    async fn set(&self, key: &str, value: Value, changed_by: u64) -> laravel::Result<()>;
    async fn all(&self) -> laravel::Result<BTreeMap<String, Value>>;
    /// Vuelve al valor por defecto.
    async fn forget(&self, key: &str, changed_by: u64) -> laravel::Result<()>;
}

/// La identidad de la organización, tal como la usan el layout y los PDF.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Organization {
    pub name: String,
    pub legal_name: Option<String>,
    pub tax_id: Option<String>,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub logo_path: Option<String>,
}

impl Organization {
    pub fn from_settings(settings: &BTreeMap<String, Value>) -> Self {
        let value = |key: &str| {
            settings
                .get(key)
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_owned)
        };

        Self {
            name: value("organization.name").unwrap_or_else(|| "Ferrum".to_owned()),
            legal_name: value("organization.legal_name"),
            tax_id: value("organization.tax_id"),
            address: value("organization.address"),
            phone: value("organization.phone"),
            email: value("organization.email"),
            logo_path: value("organization.logo_path"),
        }
    }

    pub fn display_name(&self) -> &str {
        self.legal_name.as_deref().unwrap_or(&self.name)
    }
}
