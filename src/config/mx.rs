use laravel::config::Section;
use laravel::time::ExactDuration;

/// Las cifras del módulo Mx. Si está encendido lo decide `Toggles::mx`.
#[derive(Debug, Clone, Section)]
pub struct Mx {
    #[env("MX_CACHE_TTL", seconds, default = 86400)]
    pub cache_ttl: ExactDuration,
    /// Un store aparte se puede vaciar sin tocar el resto de la caché.
    #[env("MX_CACHE_STORE")]
    pub cache_store: Option<String>,
}
