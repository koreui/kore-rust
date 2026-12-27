use std::collections::BTreeMap;

use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::{inertia, lang};
use serde::Serialize;

use crate::config::toggles::toggles;
use crate::core::contracts::files::{FileOwner, FileSlot, FileStore, NewFile};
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
    let file = NewFile {
        name: input.file.client_name().to_owned(),
        mime_type: input.file.content_type().map(str::to_owned),
        contents: input.file.bytes().await?,
    };

    files.store(&FileOwner::user(user.id), file, &slot(), actor.id).await?;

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

    if let Some(current) = files.current(&FileOwner::user(user.id), &slot()).await? {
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
        .current_for(FileOwner::USER, &[user.id], &slot())
        .await?
        .remove(&user.id);

    Ok(avatar.map(|avatar| CurrentAvatar {
        url: avatar.file.is_image().then_some(avatar.url),
        name: avatar.file.name,
        size: avatar.file.size,
    }))
}

/// Las fotos de toda la página en una consulta.
pub async fn urls(users: &[User]) -> laravel::Result<BTreeMap<u64, String>> {
    let Some(files) = file_store().await? else {
        return Ok(BTreeMap::new());
    };

    let ids: Vec<u64> = users.iter().map(|user| user.id).collect();
    let avatars = files.current_for(FileOwner::USER, &ids, &slot()).await?;

    Ok(avatars
        .into_iter()
        .filter(|(_, avatar)| avatar.file.is_image())
        .map(|(id, avatar)| (id, avatar.url))
        .collect())
}

async fn file_store() -> laravel::Result<Option<Inject<dyn FileStore>>> {
    if !toggles().files {
        return Ok(None);
    }

    Ok(Some(laravel::resolve::<dyn FileStore>().await?))
}

fn slot() -> FileSlot {
    FileSlot::new("avatar")
}
