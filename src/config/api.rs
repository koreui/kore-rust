use laravel::config::Section;

/// Las cifras del contrato de la API. Si existe o no lo decide `Toggles::api`.
#[derive(Debug, Clone, Section)]
pub struct Api {
    #[env("API_DOCS", default = false)]
    pub docs: bool,
    /// `0` emite tokens sin caducidad.
    #[env("API_TOKEN_EXPIRES_MINUTES", default = 43200)]
    pub token_expires_minutes: u32,
    #[env("API_PER_PAGE", default = 25)]
    pub per_page: u32,
    #[env("API_PER_PAGE_MAX", default = 100)]
    pub per_page_max: u32,
    #[env("API_RATE_LIMIT", default = 60)]
    pub rate_limit: u32,
    #[env("API_AUTH_RATE_LIMIT", default = 5)]
    pub auth_rate_limit: u32,
    #[env("API_UPLOADS_RATE_LIMIT", default = 30)]
    pub uploads_rate_limit: u32,
}
