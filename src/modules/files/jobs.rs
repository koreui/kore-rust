use laravel::event::{Event, listener};
use laravel::model::Deleted;
use laravel::queue::{Queueable, job};

use super::events::FileStored;
use super::{compression, store, sync};
use crate::config::files::files;
use crate::config::toggles::toggles;
use crate::core::contracts::files::FileOwner;
use crate::models::{Media, User};

/// Comprimir cambia el fichero, así que se sube después: lo encadena `CompressFile`.
#[listener]
async fn process_stored_files(event: Event<FileStored>) -> laravel::Result<()> {
    if !toggles().files {
        return Ok(());
    }

    if files().compression {
        CompressFile { file_id: event.file_id }.dispatch().await?;

        return Ok(());
    }

    sync_if_enabled(event.file_id).await
}

/// Los archivos de una cuenta se van con ella.
#[listener]
async fn delete_files_of_deleted_users(event: Event<Deleted<User>>) -> laravel::Result<()> {
    if !toggles().files {
        return Ok(());
    }

    let owner = FileOwner::user(event.model.id);
    let files = Media::query()
        .filter(Media::model_type.eq(owner.kind))
        .filter(Media::model_id.eq(owner.id))
        .get()
        .await?;

    for media in files {
        store::delete(media).await?;
    }

    Ok(())
}

#[derive(Queueable)]
pub struct CompressFile {
    pub file_id: u64,
}

#[job(tries = 2, timeout = 2.minutes())]
impl CompressFile {
    async fn handle(self) -> laravel::Result<()> {
        compression::compress(self.file_id).await?;

        sync_if_enabled(self.file_id).await
    }

    /// Aunque no se haya podido comprimir, el archivo tiene que llegar a su disco.
    async fn failed(self, _error: &laravel::Error) -> laravel::Result<()> {
        sync_if_enabled(self.file_id).await
    }
}

#[derive(Queueable)]
pub struct SyncFile {
    pub file_id: u64,
}

#[job(
    tries = 5,
    timeout = 5.minutes(),
    backoff = [30.seconds(), 1.minutes(), 5.minutes(), 15.minutes()],
)]
impl SyncFile {
    async fn handle(self) -> laravel::Result<()> {
        sync::sync(self.file_id).await
    }
}

async fn sync_if_enabled(file_id: u64) -> laravel::Result<()> {
    if files().sync {
        SyncFile { file_id }.dispatch().await?;
    }

    Ok(())
}
