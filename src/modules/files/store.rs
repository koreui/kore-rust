use std::collections::BTreeMap;

use async_trait::async_trait;
use laravel::db::{self, Builder};
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage;
use laravel::{lang, str, url};

use super::events::FileStored;
use super::serve;
use crate::config::files::files;
use crate::core::contracts::files::{
    CompressionStatus, FileOwner, FileSlot, FileStore, LinkedFile, NewFile, StoredFile, SyncStatus,
};
use crate::core::tenancy::tenant_id;
use crate::models::Media;

/// Bytes, no caracteres: es el límite de los sistemas de archivos, con margen.
const MAX_NAME_BYTES: usize = 200;

#[derive(Debug, thiserror::Error, Status)]
#[error("{}", lang::get!("El archivo supera el máximo de :size KB.", size = .0))]
#[status(413)]
pub struct FileTooLarge(u64);

pub struct SlotFileStore;

#[async_trait]
impl FileStore for SlotFileStore {
    async fn store(
        &self,
        owner: &FileOwner,
        file: NewFile,
        slot: &FileSlot,
        uploaded_by: u64,
    ) -> laravel::Result<StoredFile> {
        let config = files();
        let size = file.contents.len() as u64;

        if size > config.max_upload_kb * 1024 {
            return Err(FileTooLarge(config.max_upload_kb).into());
        }

        let target_disk = if slot.public { config.public_disk } else { config.disk };
        let (disk, sync_status) = if config.sync {
            (config.staging_disk, SyncStatus::Local)
        } else {
            (target_disk.clone(), SyncStatus::Synced)
        };

        let uuid = str::uuid7();
        let file_name = safe_name(&file.name);
        let tenant_id = tenant_id();
        let path = Media::path_for(
            tenant_id.as_deref(),
            owner.kind,
            owner.id,
            &slot.collection,
            uuid,
            &file_name,
        );

        // El fichero va antes que la fila: si la escritura falla, el slot conserva su vigente...
        storage::disk(&disk)?.put(&path, file.contents).await?;

        let saved = db::transaction(async |tx| {
            let fingerprint = slot.fingerprint();
            let lock = format!("media:{}:{}:{fingerprint}", owner.kind, owner.id);

            // En la primera subida no hay fila que bloquear, así que se bloquea el slot...
            db::query!(tx, "SELECT pg_advisory_xact_lock(hashtextextended({lock}::text, 0))")
                .statement()
                .await?;

            // Los números no se reciclan: cuentan también las versiones archivadas...
            let version = versions(owner, slot).max(Media::version).await?.unwrap_or(0) + 1;

            archive(versions(owner, slot)).await?;

            create!(Media {
                tenant_id: tenant_id.clone(),
                model_type: owner.kind,
                model_id: owner.id,
                uuid,
                collection_name: &slot.collection,
                slot_fingerprint: fingerprint,
                slot_key: &slot.key,
                version,
                is_current: true,
                file_name,
                mime_type: file.mime_type,
                disk: &disk,
                size,
                uploaded_by: Some(uploaded_by),
                compression_status: CompressionStatus::Pending,
                sync_status,
                sync_target_disk: target_disk,
            })
            .await
        })
        .await;

        let media = match saved {
            Ok(media) => media,
            Err(error) => {
                storage::disk(&disk)?.delete(&path).await?;

                return Err(error);
            }
        };

        FileStored {
            file_id: media.id,
            mime_type: media.mime_type.clone(),
        }
        .dispatch()
        .await?;

        Ok(media.into())
    }

    async fn current(&self, owner: &FileOwner, slot: &FileSlot) -> laravel::Result<Option<StoredFile>> {
        let media = versions(owner, slot).filter(Media::is_current.eq(true)).first().await?;

        Ok(media.map(Into::into))
    }

    async fn current_for(
        &self,
        owner_kind: &'static str,
        owner_ids: &[u64],
        slot: &FileSlot,
    ) -> laravel::Result<BTreeMap<u64, LinkedFile>> {
        Media::query()
            .filter(Media::model_type.eq(owner_kind))
            .filter(Media::model_id.is_in(owner_ids.iter().copied()))
            .filter(Media::slot_fingerprint.eq(slot.fingerprint()))
            .filter(Media::is_current.eq(true))
            .get()
            .await?
            .into_iter()
            .map(|media| {
                let url = signed_url(&media, None)?;

                Ok((
                    media.model_id,
                    LinkedFile {
                        file: media.into(),
                        url,
                    },
                ))
            })
            .collect()
    }

    async fn history(&self, owner: &FileOwner, slot: &FileSlot) -> laravel::Result<Vec<StoredFile>> {
        let media = versions(owner, slot).order_by(Media::version.desc()).get().await?;

        Ok(media.into_iter().map(Into::into).collect())
    }

    async fn archive(&self, file_id: u64) -> laravel::Result<()> {
        // Sólo la vigente: archivar dos veces no mueve la fecha en que dejó de valer...
        archive(Media::query().filter(Media::id.eq(file_id))).await
    }

    async fn url(&self, file_id: u64, minutes: Option<u32>) -> laravel::Result<String> {
        signed_url(&Media::find_or_fail(file_id).await?, minutes)
    }

    async fn delete(&self, file_id: u64) -> laravel::Result<()> {
        match Media::find(file_id).await? {
            Some(media) => delete(media).await,
            None => Ok(()),
        }
    }
}

/// La fila primero: un fichero sin fila sobra, una fila sin fichero es un error para quien la abre.
pub async fn delete(media: Media) -> laravel::Result<()> {
    let (disk, path) = (media.disk.clone(), media.path());

    media.delete().await?;

    remove_file(&disk, &path).await
}

/// Borra el fichero y su carpeta, que es sólo suya.
pub async fn remove_file(disk: &str, path: &str) -> laravel::Result<()> {
    let disk = storage::disk(disk)?;

    match path.rsplit_once('/') {
        Some((directory, _)) => disk.delete_directory(directory).await,
        None => disk.delete(path).await,
    }
}

async fn archive(query: Builder<Media>) -> laravel::Result<()> {
    let current = query.filter(Media::is_current.eq(true));

    update!(current {
        is_current: false,
        replaced_at: laravel::now()
    })
    .await?;

    Ok(())
}

fn versions(owner: &FileOwner, slot: &FileSlot) -> Builder<Media> {
    Media::query()
        .filter(Media::model_type.eq(owner.kind))
        .filter(Media::model_id.eq(owner.id))
        .filter(Media::slot_fingerprint.eq(slot.fingerprint()))
}

/// `v` va dentro de lo firmado: si el fichero cambia en su sitio (al comprimirlo), cambia la URL
/// y el navegador no enseña la copia vieja.
fn signed_url(media: &Media, minutes: Option<u32>) -> laravel::Result<String> {
    let minutes = i64::from(minutes.unwrap_or_else(|| files().url_ttl_minutes));

    url::temporary_signed_route(
        serve::show,
        minutes.minutes(),
        [
            ("file", media.id.to_string()),
            ("v", media.updated_at.as_millisecond().to_string()),
        ],
    )
}

fn safe_name(name: &str) -> String {
    let name: String = name
        .chars()
        .filter(|character| !character.is_control())
        .map(|character| if "#/\\ ".contains(character) { '-' } else { character })
        .collect();
    let name = name.trim_matches('.');

    let (stem, extension) = match name.rsplit_once('.') {
        Some((stem, extension)) if extension.len() <= 20 => (stem, format!(".{extension}")),
        _ => (name, String::new()),
    };

    let mut end = stem.len().min(MAX_NAME_BYTES);

    while !stem.is_char_boundary(end) {
        end -= 1;
    }

    match &stem[..end] {
        "" => "archivo".to_owned(),
        stem => format!("{stem}{extension}"),
    }
}
