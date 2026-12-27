use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::Duration;

use laravel::console::{Console, clap};
use laravel::prelude::*;
use laravel::{lang, storage};

use super::archive::{self, Entry};
use super::{dump, retention, store};
use crate::config::backup::{Backup, backup};
use crate::core::alerts::alert;

const MEGABYTE: u64 = 1024 * 1024;
const ABANDONED_AFTER: Duration = Duration::from_secs(6 * 60 * 60);
const DUMP_NAME: &str = "db-dumps/database.sql";
/// Los discos locales `local` y `public`. Lo que esté en S3 lo protege el versionado del bucket.
const SOURCES: [&str; 2] = ["storage/app/public", "storage/app/private"];

/// Copia la base de datos y los archivos locales a los discos de destino.
#[derive(clap::Parser)]
#[command(name = "backup:run")]
pub struct RunBackup {
    #[arg(long, conflicts_with = "only_files")]
    only_db: bool,
    #[arg(long)]
    only_files: bool,
    /// Copia sólo a este disco.
    #[arg(long)]
    only_to_disk: Option<String>,
    #[arg(long)]
    disable_notifications: bool,
}

#[laravel::console::command]
impl RunBackup {
    async fn handle(self, console: &mut Console) -> laravel::Result<()> {
        let result = self.back_up().await;

        let (title, lines) = match &result {
            Ok(paths) => (lang::get!("Copia de seguridad hecha"), paths.clone()),
            Err(error) => (lang::get!("Falló la copia de seguridad"), vec![error.to_string()]),
        };

        if !self.disable_notifications {
            notify(title, lines, result.is_err()).await?;
        }

        for path in result? {
            console.success(format!("Copia guardada en {path}."));
        }

        Ok(())
    }
}

impl RunBackup {
    async fn back_up(&self) -> laravel::Result<Vec<String>> {
        let config = backup();
        let base_path = laravel::config().app.base_path.clone();
        let disks: Vec<&str> = match &self.only_to_disk {
            Some(disk) => vec![disk],
            None => config.disks().collect(),
        };

        if disks.is_empty() {
            return Err(laravel::Error::msg("BACKUP_DISKS está vacío: no hay dónde copiar"));
        }

        // En storage y no en el temporal del sistema: contiene la base sin cifrar...
        let workspace = base_path.join("storage/app/backup-temp");
        tokio::fs::create_dir_all(&workspace).await?;
        remove_leftovers(&workspace).await?;
        let workspace = tempfile::tempdir_in(workspace)?;
        let made_at = laravel::now().timestamp();
        let mut entries = Vec::new();

        if !self.only_files {
            let path = workspace.path().join("database.sql");
            dump::write(&config.pg_dump_binary, &path).await?;
            entries.push(Entry {
                source: path,
                name: DUMP_NAME.into(),
            });
        }

        if !self.only_db {
            entries.extend(SOURCES.map(|path| Entry {
                source: base_path.join(path),
                name: path.into(),
            }));
        }

        let archive_path = workspace.path().join("backup.zip");
        let password = config.archive_password().map(str::to_owned);
        archive::write(archive_path.clone(), entries, own_directories(&config)?, password).await?;

        let mut stored = Vec::new();

        for disk in disks {
            let path = store::upload(disk, &archive_path, made_at).await?;
            stored.push(format!("{disk}:{path}"));
        }

        Ok(stored)
    }
}

/// Un proceso que murió a medias deja aquí la base sin cifrar. Lo reciente puede ser de otra copia
/// en marcha.
async fn remove_leftovers(workspace: &Path) -> laravel::Result<()> {
    let mut entries = tokio::fs::read_dir(workspace).await?;

    while let Some(entry) = entries.next_entry().await? {
        // Otra copia en marcha pudo borrarlo entretanto.
        let Ok(metadata) = entry.metadata().await else {
            continue;
        };
        let age = metadata.modified()?.elapsed().unwrap_or_default();

        if metadata.is_dir() && age > ABANDONED_AFTER {
            match tokio::fs::remove_dir_all(entry.path()).await {
                Err(error) if error.kind() != ErrorKind::NotFound => return Err(error.into()),
                _ => {}
            }
        }
    }

    Ok(())
}

/// Dónde quedan las copias en los discos locales: una copia no incluye las anteriores. La carpeta
/// del disco `local` va siempre, por si se copió ahí antes de cambiar `BACKUP_DISKS`.
fn own_directories(config: &Backup) -> laravel::Result<Vec<PathBuf>> {
    let local = laravel::config().app.base_path.join("storage/app/private");
    let mut directories = vec![local.join(store::directory())];

    for disk in config.disks() {
        directories.extend(storage::disk(disk)?.path(&store::directory())?);
    }

    Ok(directories)
}

/// Borra las copias que sobran según la retención y el tamaño máximo.
#[derive(clap::Parser)]
#[command(name = "backup:clean")]
pub struct CleanBackups {
    #[arg(long)]
    disable_notifications: bool,
}

#[laravel::console::command]
impl CleanBackups {
    async fn handle(self, console: &mut Console) -> laravel::Result<()> {
        let result = clean().await;

        let (title, lines) = match &result {
            Ok(count) => (
                lang::get!("Limpieza de copias hecha"),
                vec![lang::get!("Copias borradas: :count.", count = count)],
            ),
            Err(error) => (lang::get!("Falló la limpieza de copias"), vec![error.to_string()]),
        };

        if !self.disable_notifications {
            notify(title, lines, result.is_err()).await?;
        }

        console.success(format!("{} copia(s) borrada(s).", result?));

        Ok(())
    }
}

async fn clean() -> laravel::Result<usize> {
    let config = backup();
    let now = laravel::now().timestamp();
    let mut count = 0;

    for disk in config.disks() {
        let expired = retention::expired(&store::list(disk).await?, now, config.max_megabytes * MEGABYTE)?;
        count += expired.len();

        for backup in expired {
            storage::disk(disk)?.delete(&backup.path).await?;
        }
    }

    Ok(count)
}

/// Comprueba que cada disco tiene una copia reciente y que no ocupan demasiado.
#[derive(clap::Parser)]
#[command(name = "backup:monitor")]
pub struct MonitorBackups {
    #[arg(long)]
    disable_notifications: bool,
}

#[laravel::console::command]
impl MonitorBackups {
    async fn handle(self, console: &mut Console) -> laravel::Result<u8> {
        let config = backup();
        let mut problems = Vec::new();

        for disk in config.disks() {
            match problem(&config, disk)
                .await
                .unwrap_or_else(|error| Some(error.to_string()))
            {
                Some(problem) => {
                    console.error(format!("{disk}: {problem}"));
                    problems.push(format!("{disk}: {problem}"));
                }
                None => console.success(format!("{disk}: correcto.")),
            }
        }

        let failed = !problems.is_empty();

        if !self.disable_notifications {
            let (title, lines) = if failed {
                (lang::get!("Las copias de seguridad necesitan atención"), problems)
            } else {
                let disks = config.disks().map(str::to_owned).collect();
                (lang::get!("Las copias de seguridad están al día"), disks)
            };

            notify(title, lines, failed).await?;
        }

        Ok(u8::from(failed))
    }
}

async fn problem(config: &Backup, disk: &str) -> laravel::Result<Option<String>> {
    let backups = store::list(disk).await?;
    // Una hora de margen por lo que tarda la copia en escribirse...
    let oldest_allowed = (laravel::now() - (i64::from(config.max_age_days) * 24 + 1).hours()).timestamp();
    let megabytes = backups.iter().map(|backup| backup.size).sum::<u64>() / MEGABYTE;

    Ok(match backups.first() {
        None => Some(lang::get!("no hay ninguna copia.")),
        Some(newest) if newest.made_at < oldest_allowed => Some(lang::get!(
            "la última copia es del :date.",
            date = newest.made_at.strftime("%Y-%m-%d %H:%M UTC"),
        )),
        Some(_) if megabytes > config.max_megabytes => Some(lang::get!(
            "las copias ocupan :size MB y el máximo es :max.",
            size = megabytes,
            max = config.max_megabytes,
        )),
        Some(_) => None,
    })
}

/// Lista las copias de cada disco.
#[derive(clap::Parser)]
#[command(name = "backup:list")]
pub struct ListBackups {}

#[laravel::console::command]
impl ListBackups {
    async fn handle(self, console: &mut Console) -> laravel::Result<()> {
        let mut rows = Vec::new();

        for disk in backup().disks() {
            for backup in store::list(disk).await? {
                rows.push([
                    disk.to_owned(),
                    backup.path,
                    backup.made_at.to_string(),
                    format!("{:.1} MB", backup.size as f64 / MEGABYTE as f64),
                ]);
            }
        }

        console.table(["Disco", "Copia", "Fecha", "Tamaño"], rows);

        Ok(())
    }
}

/// Un correo que no sale no puede tapar el fallo que anunciaba.
async fn notify(title: String, lines: Vec<String>, failed: bool) -> laravel::Result<()> {
    let config = laravel::config();
    let backup = backup();
    let to = backup.notification_mail().unwrap_or_else(|| config.mail.from.email());
    let title = format!("{}: {title}", config.app.name);

    match alert(to, title, lines).await {
        Err(error) if failed => {
            laravel::report(error);
            Ok(())
        }
        result => result,
    }
}
