#![allow(clippy::unwrap_used)]

//! Lo que Kore Rust hace con `kore-files-rust`: el avatar, el borrado de cuentas y la carpeta del
//! inquilino. El almacén lo prueba la librería.

use app::core::access::{Permission, Role};
use app::models::User;
use kore_files::{FileSlot, FileStore, Media, NewFile};
use laravel::http::client::Attachment;
use laravel::testing::prelude::*;
use laravel::{db, storage};

fn files_on() -> Application {
    app::testing::configure().with_env("FILES_ENABLED", "true").create()
}

fn png(name: &str) -> NewFile {
    let contents: &[u8] = include_bytes!("e2e/fixtures/files/avatar.png");

    NewFile::from_bytes(name, Some("image/png"), contents)
}

fn avatar() -> FileSlot {
    FileSlot::new("avatar")
}

async fn store() -> Inject<dyn FileStore> {
    laravel::resolve::<dyn FileStore>().await.unwrap()
}

async fn media(id: u64) -> Media {
    Media::find_or_fail(id).await.unwrap()
}

#[laravel::test]
async fn nothing_works_with_the_module_off(app: Application) -> laravel::Result<()> {
    let admin = User::factory().role(Role::Admin).create().await?;

    assert!(laravel::resolve::<dyn FileStore>().await.is_err());
    assert_eq!(Media::query().count().await?, 0);

    app.get("/files/1").await.assert_not_found();
    app.post(format!("/users/{}/avatar", admin.id))
        .acting_as(&admin)
        .attach("file", Attachment::fake_image("a.png", 10, 10))
        .await
        .assert_not_found();
    app.get("/users")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("toggles.files", false)
        .equals("users.data.0.avatar", json!(null));
    app.command("files:cleanup").await.assert_failed();
    app.command("schedule:list")
        .await
        .assert_output_missing("files:cleanup");

    Ok(())
}

#[laravel::test(app = files_on)]
async fn deleting_an_account_deletes_its_files(_app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let files = store().await;
    let user = User::factory().create().await?;
    let owner = user.file_owner();
    let stored = files.store(&owner, png("a.png"), &avatar(), user.id).await?;
    let path = media(stored.id).await.path();

    let undone = db::transaction(async |_| {
        user.clone().delete().await?;

        Err::<(), _>(laravel::Error::msg("se deshace"))
    })
    .await;

    assert!(undone.is_err());
    assert_eq!(files.history(&owner, &avatar()).await?.len(), 1);
    disk.assert_exists(&path).await;

    user.delete().await?;

    assert!(files.history(&owner, &avatar()).await?.is_empty());
    disk.assert_missing(&path).await;

    Ok(())
}

#[laravel::test(app = files_on)]
async fn editors_replace_and_remove_an_avatar(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let editor = User::factory().role(Role::Superadmin).create().await?;
    let user = User::factory().create().await?;
    let owner = user.file_owner();
    let files = store().await;
    let action = format!("/users/{}/avatar", user.id);
    let edit = format!("/users/{}/edit", user.id);

    app.get(&edit)
        .acting_as(&editor)
        .await
        .assert_inertia()
        .equals("avatar", json!(null));

    for name in ["uno.png", "dos.png"] {
        app.post(&action)
            .acting_as(&editor)
            .attach("file", Attachment::fake_image(name, 20, 20))
            .await
            .assert_redirect();
    }

    let history = files.history(&owner, &avatar()).await?;

    assert_eq!((history[0].version, history[0].name.as_str()), (2, "dos.png"));
    assert_eq!(history[0].uploaded_by, Some(editor.id));
    assert_eq!(history.len(), 2);

    let page = app.get(&edit).acting_as(&editor).await;
    let page = page.assert_inertia();
    let url = page
        .equals("avatar.name", "dos.png")
        .prop("avatar.url")
        .and_then(|url| url.as_str())
        .unwrap();

    assert!(url.contains("signature="));
    app.get(url).await.assert_ok();

    app.delete(&action).acting_as(&editor).await.assert_redirect();

    assert!(files.current(&owner, &avatar()).await?.is_none());
    assert_eq!(files.history(&owner, &avatar()).await?.len(), 2);

    Ok(())
}

#[laravel::test(app = files_on)]
async fn only_who_can_edit_the_user_touches_the_avatar(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let viewer = User::factory().allowed([Permission::UsersView]).create().await?;
    let user = User::factory().create().await?;
    let files = store().await;
    let stored = files
        .store(&user.file_owner(), png("a.png"), &avatar(), user.id)
        .await?;
    let action = format!("/users/{}/avatar", user.id);

    app.post(&action)
        .acting_as(&viewer)
        .attach("file", Attachment::fake_image("b.png", 20, 20))
        .await
        .assert_forbidden();
    app.delete(&action).acting_as(&viewer).await.assert_forbidden();
    app.delete(&action).await.assert_redirect_to("/login");

    let current = files.current(&user.file_owner(), &avatar()).await?;

    assert_eq!(current.unwrap().id, stored.id);

    Ok(())
}

#[laravel::test(app = files_on)]
async fn avatars_must_be_real_and_small_images(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let editor = User::factory().role(Role::Admin).create().await?;
    let user = User::factory().create().await?;

    for attachment in [
        Attachment::from_data("MZ no soy una imagen", "virus.png"),
        Attachment::from_data("GIF89a\x01\x00\x01\x00\x00\x00\x00;", "animada.gif"),
        Attachment::fake("enorme.png", 2_049),
    ] {
        app.post(format!("/users/{}/avatar", user.id))
            .acting_as(&editor)
            .attach("file", attachment)
            .await
            .assert_invalid(&["file"]);
    }

    let current = store().await.current(&user.file_owner(), &avatar()).await?;

    assert!(current.is_none());

    Ok(())
}

#[laravel::test(app = files_on)]
async fn the_list_links_every_avatar(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let admin = User::factory().role(Role::Admin).create().await?;
    let user = User::factory()
        .state(|user, _| user.name("Grace Hopper"))
        .create()
        .await?;

    store()
        .await
        .store(&user.file_owner(), png("a.png"), &avatar(), admin.id)
        .await?;

    app.get("/users?search=grace")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .satisfies::<String>("users.data.0.avatar", |url| url.contains("signature="));

    Ok(())
}

#[laravel::test(app = files_on)]
async fn files_are_stored_in_the_folder_of_the_tenant(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let files = store().await;
    let user = User::factory().create().await?;
    let owner = user.file_owner();
    let slot = FileSlot::new("avatar");
    let file = || NewFile::from_bytes("a.txt", None, "hola");

    files.store(&owner, file(), &slot, user.id).await?;
    kore_tenancy::identify("acme")?;
    let stored = files.store(&owner, file(), &slot, user.id).await?;

    let media = Media::query().order_by(Media::id).get().await?;
    assert!(media[0].path().starts_with("user"));
    assert!(media[1].path().starts_with("tenants/acme/user"));
    for media in &media {
        disk.assert_exists(&media.path()).await;
    }

    // El archivo recuerda su carpeta: se puede borrar desde fuera de su inquilino...
    app.scope(async || files.delete(stored.id).await).await?;
    disk.assert_missing(&media[1].path()).await;

    Ok(())
}

#[laravel::test(app = files_on)]
async fn the_avatar_is_shown_as_a_thumbnail(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let admin = User::factory().role(Role::Admin).create().await?;

    app.post(format!("/users/{}/avatar", admin.id))
        .acting_as(&admin)
        .attach("file", Attachment::fake_image("a.png", 400, 300))
        .await
        .assert_redirect();

    for (page, prop) in [
        ("/users".to_owned(), "users.data.0.avatar"),
        (format!("/users/{}/edit", admin.id), "avatar.url"),
    ] {
        let page = app.get(page).acting_as(&admin).await;
        let page = page.assert_inertia();
        let url = page.prop(prop).and_then(|url| url.as_str()).unwrap();

        assert!(url.contains("/thumbnails/small"), "{url}");
        app.get(url).await.assert_ok();
    }

    Ok(())
}
