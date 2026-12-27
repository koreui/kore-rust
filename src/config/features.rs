use laravel::config::Section;
use serde::Serialize;
use ts_rs::TS;

/// Qué incluye la licencia de esta instalación. No es un toggle (código apagado) ni un permiso.
#[derive(Debug, Clone, Serialize, Section)]
pub struct InstallationFeatures {
    #[env("FEATURE_REPORTS", default = true)]
    pub reports: bool,
    #[env("FEATURE_EXPORTS", default = true)]
    pub exports: bool,
    #[env("FEATURE_API_WEBHOOKS", default = false)]
    pub api_webhooks: bool,
}

/// La clave con la que se pregunta por una feature: `require_feature(Feature::Reports)` en una ruta
/// y `<Feature name="reports">` en React.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Feature {
    Reports,
    Exports,
    ApiWebhooks,
}

impl Feature {
    pub const ALL: &[Self] = &[Self::Reports, Self::Exports, Self::ApiWebhooks];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Reports => "reports",
            Self::Exports => "exports",
            Self::ApiWebhooks => "api_webhooks",
        }
    }

    pub fn variable(self) -> String {
        format!("FEATURE_{}", self.name().to_uppercase())
    }
}

impl InstallationFeatures {
    /// Cada variable con su valor, para los comandos que las listan.
    pub fn entries(&self) -> Vec<(String, bool)> {
        Feature::ALL
            .iter()
            .map(|&feature| (feature.variable(), self.enabled(feature)))
            .collect()
    }

    pub const fn enabled(&self, feature: Feature) -> bool {
        match feature {
            Feature::Reports => self.reports,
            Feature::Exports => self.exports,
            Feature::ApiWebhooks => self.api_webhooks,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// React consulta el mapa serializado con los nombres del enum.
    #[test]
    fn every_feature_is_a_key_of_the_shared_map() {
        let features = InstallationFeatures {
            reports: true,
            exports: true,
            api_webhooks: false,
        };
        let shared = serde_json::json!(features);

        assert_eq!(shared.as_object().map(serde_json::Map::len), Some(Feature::ALL.len()));

        for &feature in Feature::ALL {
            assert_eq!(serde_json::json!(feature), feature.name());
            assert_eq!(shared[feature.name()], features.enabled(feature));
        }
    }
}
