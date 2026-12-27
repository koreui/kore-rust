use laravel::config::{Config, Section};

/// Parámetros de las copias de seguridad. Quien las enciende es `Toggles::backup`.
#[derive(Debug, Clone, Section)]
pub struct Backup {
    #[env("BACKUP_NAME")]
    name: Option<String>,
    /// Discos de destino. El primero es el que vigila `/health`.
    #[env("BACKUP_DISKS", separator = ",", default = vec!["local".to_owned()])]
    disks: Vec<String>,
    /// Con contraseña, el zip se cifra con AES-256.
    #[env("BACKUP_ARCHIVE_PASSWORD")]
    archive_password: Option<String>,
    #[env("BACKUP_NOTIFICATION_MAIL")]
    notification_mail: Option<String>,
    #[env("BACKUP_MAX_AGE_DAYS", default = 1)]
    pub max_age_days: u32,
    /// Por encima, `backup:clean` borra las más antiguas y `backup:monitor` avisa.
    #[env("BACKUP_MAX_MEGABYTES", default = 5000)]
    pub max_megabytes: u64,
    /// Tiene que ser de la misma versión mayor que el servidor, o de una posterior.
    #[env("BACKUP_PG_DUMP_BINARY", default = "pg_dump")]
    pub pg_dump_binary: String,
}

impl Backup {
    /// La carpeta de las copias dentro de cada disco: `BACKUP_NAME` o el nombre de la aplicación.
    pub fn name(&self, config: &Config) -> String {
        filled(self.name.as_deref())
            .unwrap_or(&config.app.name)
            .replace(['/', '\\'], "-")
    }

    pub fn disks(&self) -> impl Iterator<Item = &str> {
        self.disks
            .iter()
            .map(|disk| disk.trim())
            .filter(|disk| !disk.is_empty())
    }

    pub fn archive_password(&self) -> Option<&str> {
        filled(self.archive_password.as_deref())
    }

    pub fn notification_mail(&self) -> Option<&str> {
        filled(self.notification_mail.as_deref())
    }
}

fn filled(value: Option<&str>) -> Option<&str> {
    value.filter(|value| !value.trim().is_empty())
}

pub fn backup() -> Backup {
    laravel::config().section::<Backup>().clone()
}
