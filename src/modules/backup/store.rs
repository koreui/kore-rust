use std::cmp::Reverse;
use std::path::Path;

use async_trait::async_trait;
use laravel::storage;
use laravel::stream::TryStreamExt;
use laravel::time::Timestamp;
use laravel::time::civil::DateTime;
use laravel::time::tz::TimeZone;
use tokio_util::io::ReaderStream;

use crate::config::backup::backup;
use crate::core::contracts::backups::Backups;

/// En UTC, para que el orden no cambie con el horario de verano ni entre servidores.
const NAME_FORMAT: &str = "%Y-%m-%d-%H-%M-%S.zip";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredBackup {
    pub path: String,
    pub made_at: Timestamp,
    pub size: u64,
}

pub fn directory() -> String {
    backup().name(&laravel::config())
}

/// Las copias de un disco, de la más reciente a la más antigua. Ignora los archivos que no son suyos.
pub async fn list(disk: &str) -> laravel::Result<Vec<StoredBackup>> {
    let disk = storage::disk(disk)?;
    let directory = directory();

    if !disk.directory_exists(&directory).await? {
        return Ok(Vec::new());
    }

    let paths: Vec<String> = disk.files(&directory).try_collect().await?;
    let mut backups = Vec::new();

    for path in paths {
        if let Some(made_at) = made_at(&path) {
            let size = disk.size(&path).await?;
            backups.push(StoredBackup { path, made_at, size });
        }
    }

    backups.sort_by_key(|backup| Reverse(backup.made_at));

    Ok(backups)
}

pub async fn upload(disk: &str, archive: &Path, made_at: Timestamp) -> laravel::Result<String> {
    let path = format!("{}/{}", directory(), made_at.strftime(NAME_FORMAT));
    let stream = ReaderStream::new(tokio::fs::File::open(archive).await?);

    storage::disk(disk)?.write_stream(&path, stream).await?;

    Ok(path)
}

fn made_at(path: &str) -> Option<Timestamp> {
    let name = path.rsplit('/').next()?;

    DateTime::strptime(NAME_FORMAT, name)
        .ok()?
        .to_zoned_datetime(TimeZone::UTC)
        .ok()
        .map(|time| time.timestamp())
}

pub struct StoredBackups;

#[async_trait]
impl Backups for StoredBackups {
    async fn newest(&self) -> laravel::Result<Option<Timestamp>> {
        let config = backup();
        let Some(disk) = config.disks().next() else {
            return Ok(None);
        };

        Ok(list(disk).await?.first().map(|backup| backup.made_at))
    }
}
