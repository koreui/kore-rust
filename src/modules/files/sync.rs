use laravel::model::update;
use laravel::storage;

use super::store::remove_file;
use crate::core::contracts::files::SyncStatus;
use crate::models::Media;

/// Copia, comprueba, apunta la fila al disco nuevo y sólo entonces borra la copia local: en
/// ningún momento el fichero deja de estar en un sitio alcanzable.
pub async fn sync(file_id: u64) -> laravel::Result<()> {
    let Some(mut media) = Media::find(file_id).await? else {
        tracing::info!(file_id, "el archivo ya no existe: no hay nada que sincronizar");

        return Ok(());
    };

    if media.sync_status == SyncStatus::Synced || media.sync_target_disk == media.disk {
        return update!(media {
            sync_status: SyncStatus::Synced
        })
        .await;
    }

    let (staging, path) = (media.disk.clone(), media.path());

    if let Err(error) = copy(&staging, &media.sync_target_disk, &path).await {
        update!(media {
            sync_status: SyncStatus::Failed
        })
        .await?;

        return Err(error);
    }

    let target = media.sync_target_disk.clone();

    update!(media {
        disk: target,
        sync_status: SyncStatus::Synced
    })
    .await?;

    remove_file(&staging, &path).await
}

async fn copy(from: &str, to: &str, path: &str) -> laravel::Result<()> {
    let source = storage::disk(from)?;
    let target = storage::disk(to)?;

    source.copy_to_disk(&target, path).await?;

    let (expected, copied) = (source.size(path).await?, target.size(path).await?);

    if expected != copied {
        target.delete(path).await?;

        return Err(laravel::Error::msg(format!(
            "la copia de {path} llegó incompleta: {copied} de {expected} bytes"
        )));
    }

    Ok(())
}
