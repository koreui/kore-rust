use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Security {
    /// Redes de los proxies que hay delante, o `*` si sólo se llega a la aplicación a través de uno.
    /// Vacío, se ignoran las cabeceras `X-Forwarded-*`: cualquiera puede mandarlas.
    #[env("TRUSTED_PROXIES", separator = ",", default = Vec::new())]
    pub trusted_proxies: Vec<String>,
    #[env("SECURITY_HSTS", default = true)]
    pub hsts: bool,
    #[env("CSP_ENABLED", default = true)]
    pub csp: bool,
    #[env("CSP_REPORT_ONLY", default = false)]
    pub csp_report_only: bool,
    #[env("CSP_REPORT_URI")]
    pub csp_report_uri: Option<String>,
}
