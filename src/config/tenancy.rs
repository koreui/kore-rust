use laravel::config::Section;

/// Si hay inquilinos lo decide `Toggles::tenancy`.
#[derive(Debug, Clone, Section)]
pub struct Tenancy {
    /// Los dominios de la aplicación central, donde no hay inquilino. El de `APP_URL` siempre lo es.
    #[env("TENANCY_CENTRAL_DOMAINS", separator = ",", default = vec!["127.0.0.1".to_owned(), "localhost".to_owned()])]
    pub central_domains: Vec<String>,
}
