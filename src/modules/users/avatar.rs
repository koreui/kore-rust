use std::collections::BTreeMap;

use ferrum_files::{FileSlot, FileStore, LinkedFile, NewFile};
use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::{inertia, lang};
use serde::Serialize;

use crate::config::files::{AVATAR_THUMBNAIL, AVATARS};
use crate::config::toggles::toggles;
use crate::models::{User, UserPolicy};

#[laravel::input]
#[validate(authorize(UserPolicy::update, route))]
pub struct UpdateAvatar {
    #[validate(
        required,
        image,
        mimes("png", "jpg", "jpeg", "webp"),
        max_kilobytes(2048),
        label = "foto de perfil"
    )]
    pub file: UploadedFile,
}

#[derive(Serialize)]
pub struct CurrentAvatar {
    name: String,
    size: u64,
    url: Option<String>,
}

pub async fn store(
    actor: Authenticated<User>,
    user: User,
    files: Inject<dyn FileStore>,
    Valid(input): Valid<UpdateAvatar>,
) -> laravel::Result<Redirect> {
    files
        .store(&user.file_owner(), NewFile::from_upload(&input.file), &slot(), actor.id)
        .await?;

    inertia::flash("toast", lang::get!("Archivo guardado."))?;

    Ok(Redirect::back())
}

/// Archiva: la foto deja de mostrarse y se conserva en el historial.
pub async fn destroy(
    actor: Authenticated<User>,
    user: User,
    files: Inject<dyn FileStore>,
) -> laravel::Result<Redirect> {
    actor.authorize(UserPolicy::update, &user).await?;

    if let Some(current) = files.current(&user.file_owner(), &slot()).await? {
        files.archive(current.id).await?;
    }

    inertia::flash("toast", lang::get!("Archivo retirado."))?;

    Ok(Redirect::back())
}

pub async fn current(user: &User) -> laravel::Result<Option<CurrentAvatar>> {
    let Some(files) = file_store().await? else {
        return Ok(None);
    };

    let avatar = files
        .current_for(User::FILE_OWNER, &[user.id], &slot())
        .await?
        .remove(&user.id);

    Ok(avatar.map(|avatar| CurrentAvatar {
        name: avatar.file.name.clone(),
        size: avatar.file.size,
        url: image_url(avatar),
    }))
}

/// Las fotos de toda la página en una consulta.
pub async fn urls(users: &[User]) -> laravel::Result<BTreeMap<u64, String>> {
    let Some(files) = file_store().await? else {
        return Ok(BTreeMap::new());
    };

    let ids: Vec<u64> = users.iter().map(|user| user.id).collect();
    let avatars = files.current_for(User::FILE_OWNER, &ids, &slot()).await?;

    Ok(avatars
        .into_iter()
        .filter_map(|(id, avatar)| Some((id, image_url(avatar)?)))
        .collect())
}

/// La miniatura, o el original si no puede tenerla: un WebP, por ejemplo.
fn image_url(mut avatar: LinkedFile) -> Option<String> {
    avatar
        .file
        .is_image()
        .then(|| avatar.thumbnails.remove(AVATAR_THUMBNAIL).unwrap_or(avatar.url))
}

async fn file_store() -> laravel::Result<Option<Inject<dyn FileStore>>> {
    if !toggles().files {
        return Ok(None);
    }

    Ok(Some(laravel::resolve::<dyn FileStore>().await?))
}

fn slot() -> FileSlot {
    FileSlot::new(AVATARS)
}
