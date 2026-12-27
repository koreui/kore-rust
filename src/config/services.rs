use laravel::config::Section;

/// Sin `dsn` no se envía nada. Las trazas no van aquí: salen por OpenTelemetry (`OTEL_*`).
#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
    /// Por defecto, `APP_ENV`.
    #[env("SENTRY_ENVIRONMENT")]
    pub environment: Option<String>,
    /// Por defecto, el nombre y la versión de `Cargo.toml`.
    #[env("SENTRY_RELEASE")]
    pub release: Option<String>,
    /// Qué parte de los errores se envía, de 0 a 1.
    #[env("SENTRY_SAMPLE_RATE", default = 1.0)]
    pub sample_rate: f32,
}
