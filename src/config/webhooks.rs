use laravel::config::Section;
use laravel::time::ExactDuration;

/// Cómo se comporta la salida y la entrada de webhooks. Si el módulo existe lo decide
/// `Toggles::webhooks`.
#[derive(Clone, Section)]
pub struct Webhooks {
    #[env("WEBHOOKS_TIMEOUT", seconds, default = 10)]
    pub timeout: ExactDuration,
    #[env("WEBHOOKS_CONNECT_TIMEOUT", seconds, default = 5)]
    pub connect_timeout: ExactDuration,
    /// Intentos totales por entrega, contando el primero.
    #[env("WEBHOOKS_MAX_ATTEMPTS", default = 6)]
    pub max_attempts: u32,
    /// Cuántas entregas vencidas barre cada pasada de `webhooks:dispatch`.
    #[env("WEBHOOKS_DISPATCH_BATCH", default = 100)]
    pub dispatch_batch: u64,
    /// Días que se guardan las entregas cerradas.
    #[env("WEBHOOKS_PRUNE_DAYS", default = 30)]
    pub prune_after_days: u32,
    /// Ventana de la firma, en segundos y en los dos sentidos.
    #[env("WEBHOOKS_TOLERANCE", default = 300)]
    pub tolerance_seconds: u64,
    /// Verifica los webhooks que esta instalación recibe. Sin él, `webhook_signed` responde 404.
    #[env("WEBHOOKS_INBOUND_SECRET")]
    pub inbound_secret: Option<String>,
    /// No se aplica con `APP_ENV=local`.
    #[env("WEBHOOKS_REQUIRE_HTTPS", default = true)]
    pub require_https: bool,
    #[env("WEBHOOKS_ALLOW_PRIVATE_NETWORKS", default = false)]
    pub allow_private_networks: bool,
}

/// Segundos hasta cada reintento: 1 m, 5 m, 30 m, 2 h y 12 h. Si se acaba, se repite el último.
pub const BACKOFF: [i64; 5] = [60, 300, 1_800, 7_200, 43_200];

/// Caracteres de `last_error` que se guardan.
pub const ERROR_MAX_LENGTH: usize = 500;

pub const USER_AGENT: &str = "ferrum-webhooks/1";

/// Eventos publicables: `{dominio}.{recurso}.{verbo en pasado}` y su descripción. Publicar uno que
/// no está aquí es un error.
pub const EVENTS: &[(&str, &str)] = &[("auth.api_token.issued", "Se emitió un token de API para un usuario")];
