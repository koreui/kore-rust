use laravel::config::Section;

/// Qué capacidades del boilerplate están encendidas. Un toggle apaga rutas, comandos y
/// comportamiento; nunca las tablas ni el catálogo de permisos.
#[derive(Debug, Clone, Section)]
pub struct Toggles {
    #[env("API_ENABLED", default = true)]
    pub api: bool,
    #[env("TENANCY_ENABLED", default = false)]
    pub tenancy: bool,
    #[env("BACKUP_ENABLED", default = false)]
    pub backup: bool,
    #[env("DOCS_ENABLED", default = false)]
    pub docs: bool,
    #[env("DEVICES_ENABLED", default = false)]
    pub devices: bool,
    #[env("PDF_ENABLED", default = false)]
    pub pdf: bool,
    #[env("FILES_ENABLED", default = false)]
    pub files: bool,
    #[env("NOTIFICATIONS_ENABLED", default = false)]
    pub notifications: bool,
    #[env("MX_ENABLED", default = false)]
    pub mx: bool,
    #[env("WEBHOOKS_ENABLED", default = false)]
    pub webhooks: bool,
    #[env("E2E_HARNESS", default = false)]
    pub e2e_harness: bool,
    #[env("AUTH_2FA_ENABLED", default = true)]
    pub two_factor: bool,
    #[env("AUTH_MAGIC_LINKS", default = true)]
    pub magic_links: bool,
    #[env("AUTH_SOCIAL_LOGIN", default = false)]
    pub social_login: bool,
    #[env("AUTH_PASSKEYS", default = true)]
    pub passkeys: bool,
    #[env("AUTH_INVITATIONS", default = false)]
    pub invitations: bool,
    #[env("SOCIAL_GOOGLE", default = false)]
    pub social_google: bool,
    #[env("SOCIAL_GITHUB", default = false)]
    pub social_github: bool,
}

pub fn toggles() -> Toggles {
    laravel::config().section::<Toggles>().clone()
}

impl Toggles {
    /// Cada toggle con su variable. Se desestructura para que uno nuevo no compile sin añadirse.
    pub const fn entries(&self) -> [(&'static str, bool); 18] {
        let Self {
            api,
            tenancy,
            backup,
            docs,
            devices,
            pdf,
            files,
            notifications,
            mx,
            webhooks,
            e2e_harness,
            two_factor,
            magic_links,
            social_login,
            passkeys,
            invitations,
            social_google,
            social_github,
        } = *self;

        [
            ("API_ENABLED", api),
            ("TENANCY_ENABLED", tenancy),
            ("BACKUP_ENABLED", backup),
            ("DOCS_ENABLED", docs),
            ("DEVICES_ENABLED", devices),
            ("PDF_ENABLED", pdf),
            ("FILES_ENABLED", files),
            ("NOTIFICATIONS_ENABLED", notifications),
            ("MX_ENABLED", mx),
            ("WEBHOOKS_ENABLED", webhooks),
            ("E2E_HARNESS", e2e_harness),
            ("AUTH_2FA_ENABLED", two_factor),
            ("AUTH_MAGIC_LINKS", magic_links),
            ("AUTH_SOCIAL_LOGIN", social_login),
            ("AUTH_PASSKEYS", passkeys),
            ("AUTH_INVITATIONS", invitations),
            ("SOCIAL_GOOGLE", social_google),
            ("SOCIAL_GITHUB", social_github),
        ]
    }
}
