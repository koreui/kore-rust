use laravel::config::Section;

/// Parámetros del módulo Devices. Quien lo enciende es `DEVICES_ENABLED` (`toggles.rs`).
#[derive(Debug, Clone, Section)]
pub struct Devices {
    /// Lo que exige `core::client_version`. `0.0.0` no corta a nadie.
    #[env("DEVICES_MIN_APP_VERSION", default = "0.0.0")]
    pub min_app_version: String,
    /// Días que se conserva un dispositivo revocado.
    #[env("DEVICES_PRUNE_AFTER_DAYS", default = 90)]
    pub prune_after_days: u32,
    /// Días sin actividad tras los que un dispositivo se revoca por abandono.
    #[env("DEVICES_STALE_AFTER_DAYS", default = 180)]
    pub stale_after_days: u32,
    /// Plataformas que se registran, de las de `models::Platform`. Las demás se guardan sin plataforma.
    #[env("DEVICES_PLATFORMS", separator = ",", default = ["ios", "android", "web", "cli"].map(String::from).to_vec())]
    pub platforms: Vec<String>,
}
