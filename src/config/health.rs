use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Health {
    /// Lo que un monitor manda en `X-Secret-Token` a `/health/json`. Sin él, esa ruta no responde.
    #[env("HEALTH_SECRET_TOKEN")]
    pub secret_token: Option<String>,
    /// A quién se avisa cuando falla una comprobación. Sin él, no se avisa.
    #[env("HEALTH_NOTIFICATION_MAIL")]
    pub notification_mail: Option<String>,
    /// Dirección que se visita con cada latido de la agenda: un servicio externo avisa si dejan de
    /// llegar, aunque se haya caído el servidor entero.
    #[env("SCHEDULE_HEARTBEAT_URL")]
    pub schedule_heartbeat_url: Option<String>,
}
