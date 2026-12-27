use std::collections::BTreeMap;

use laravel::db::Json;
use laravel::model::model;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::core::contracts::files::{CompressionStatus, StoredFile, SyncStatus};
use crate::core::tenancy::path_of;

/// Una versión de un archivo. No tiene policy propia: decide la de su dueño.
#[model(table = "media")]
pub struct Media {
    pub id: u64,
    /// En qué inquilino se subió: decide su carpeta. No filtra, los archivos son centrales.
    pub tenant_id: Option<String>,
    pub model_type: String,
    pub model_id: u64,
    pub uuid: Uuid,
    pub collection_name: String,
    pub slot_fingerprint: String,
    pub slot_key: Json<BTreeMap<String, String>>,
    pub version: u32,
    pub is_current: bool,
    pub file_name: String,
    pub mime_type: Option<String>,
    pub disk: String,
    pub size: u64,
    pub uploaded_by: Option<u64>,
    pub compression_status: CompressionStatus,
    pub sync_status: SyncStatus,
    pub sync_target_disk: String,
    pub replaced_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Media {
    /// `{dueño}/{id}/{colección}/{uuid}/archivo.ext`, dentro de `tenants/{inquilino}/` si lo hay:
    /// el disco se puede leer sin la base, y dos versiones nunca se pisan.
    pub fn path(&self) -> String {
        Self::path_for(
            self.tenant_id.as_deref(),
            &self.model_type,
            self.model_id,
            &self.collection_name,
            self.uuid,
            &self.file_name,
        )
    }

    pub fn path_for(
        tenant_id: Option<&str>,
        owner: &str,
        owner_id: u64,
        collection: &str,
        uuid: Uuid,
        file_name: &str,
    ) -> String {
        let collection = match collection.ascii().slug() {
            slug if slug.is_empty() => "default".to_owned(),
            slug => slug,
        };

        path_of(
            tenant_id,
            &format!("{owner}/{owner_id}/{collection}/{uuid}/{file_name}"),
        )
    }
}

impl From<Media> for StoredFile {
    fn from(media: Media) -> Self {
        Self {
            id: media.id,
            uuid: media.uuid.to_string(),
            name: media.file_name,
            mime_type: media.mime_type,
            size: media.size,
            version: media.version,
            is_current: media.is_current,
            uploaded_by: media.uploaded_by,
            compression: media.compression_status,
            sync: media.sync_status,
            created_at: media.created_at,
            replaced_at: media.replaced_at,
        }
    }
}
