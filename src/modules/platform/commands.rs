use laravel::config::Section;
use laravel::console::{Console, command};
use serde_json::Value;

use super::settings::stored_values;
use crate::config::features::{Feature, InstallationFeatures};
use crate::config::settings::SettingsCatalog;

/// Lista los ajustes de la instalación con su valor efectivo y si viene de la base o de la configuración.
#[command("settings:show")]
async fn show_settings(catalog: Section<SettingsCatalog>, console: &mut Console) {
    if catalog.editable.is_empty() {
        console.warn("No hay ningún ajuste declarado en src/config/settings.rs.");

        return;
    }

    let stored = match stored_values().await {
        Ok(stored) => stored,
        Err(error) => {
            console.warn(format!(
                "La tabla `settings` no responde, se listan los valores de configuración. ¿Falta migrar? ({error})"
            ));

            Default::default()
        }
    };

    console.table(
        ["Clave", "Valor efectivo", "Origen"],
        catalog.editable.iter().map(|setting| {
            let (value, origin) = stored
                .get(setting.key)
                .map_or((&setting.default, "config"), |value| (value, "base de datos"));

            [setting.key.to_owned(), readable(value), origin.to_owned()]
        }),
    );
}

fn readable(value: &Value) -> String {
    match value {
        Value::Null => "—".to_owned(),
        Value::String(text) => text.clone(),
        value => value.to_string(),
    }
}

/// Lista los features de esta instalación con su variable de entorno.
#[command("features:list")]
async fn list_features(features: Section<InstallationFeatures>, console: &mut Console) {
    console.table(
        ["Feature", "Incluido", "Variable de entorno"],
        Feature::ALL.iter().map(|&feature| {
            let included = if features.enabled(feature) { "sí" } else { "no" };

            [feature.name().to_owned(), included.to_owned(), feature.variable()]
        }),
    );
}
