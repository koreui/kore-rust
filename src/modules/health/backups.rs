use async_trait::async_trait;
use ferrum_backup::BackupConfig;
use ferrum_health::{Check, Outcome};
use laravel::lang;
use serde_json::json;

/// Con el criterio de `backup:monitor`: una copia completa y reciente en cada disco.
pub struct BackupsCheck;

#[async_trait]
impl Check for BackupsCheck {
    fn name(&self) -> &str {
        "Backups"
    }

    fn label(&self) -> String {
        lang::get!("Copias de seguridad")
    }

    async fn run(&self) -> laravel::Result<Outcome> {
        let config = laravel::config();
        let oldest = config
            .section::<BackupConfig>()
            .oldest_allowed(laravel::now().timestamp());
        let mut newest = Vec::new();

        for status in ferrum_backup::status().await {
            let disk = status.disk;

            let Some(made_at) = status.newest_full? else {
                return Ok(Outcome::failed(
                    lang::get!("Ninguna"),
                    lang::get!("No hay ninguna copia de seguridad completa en :disk.", disk = disk),
                ));
            };

            if made_at < oldest {
                return Ok(Outcome::failed(
                    lang::get!("Antigua"),
                    lang::get!(
                        "La última copia de seguridad completa de :disk es del :date.",
                        disk = disk,
                        date = made_at.strftime("%Y-%m-%d %H:%M UTC"),
                    ),
                ));
            }

            newest.push((disk, made_at));
        }

        Ok(Outcome::ok("Ok").meta(json!({ "newest": newest })))
    }
}
