#![allow(clippy::unwrap_used)]

use std::io::Cursor;

use app::core::access::{Permission, Role};
use app::core::contracts::files::{CompressionStatus, FileOwner, FileSlot, FileStore, NewFile, SyncStatus};
use app::models::{Media, User};
use app::modules::files::events::FileStored;
use image::{DynamicImage, ImageFormat, RgbImage};
use laravel::http::client::Attachment;
use laravel::testing::prelude::*;
use laravel::{event, process, storage, task};

fn files_on() -> Application {
    app::testing::configure().with_env("FILES_ENABLED", "true").create()
}

fn with_sync() -> Application {
    app::testing::configure()
        .with_envs([
            ("FILES_ENABLED", "true"),
            ("FILES_SYNC", "true"),
            ("FILES_DISK", "public"),
        ])
        .create()
}

fn with_unreachable_target() -> Application {
    app::testing::configure()
        .with_envs([
            ("FILES_ENABLED", "true"),
            ("FILES_SYNC", "true"),
            ("FILES_DISK", "disco-inexistente"),
        ])
        .create()
}

fn with_compression() -> Application {
    app::testing::configure()
        .with_envs([("FILES_ENABLED", "true"), ("FILES_COMPRESSION", "true")])
        .create()
}

fn with_compression_and_sync() -> Application {
    app::testing::configure()
        .with_envs([
            ("FILES_ENABLED", "true"),
            ("FILES_COMPRESSION", "true"),
            ("FILES_SYNC", "true"),
            ("FILES_DISK", "public"),
        ])
        .create()
}

fn without_ghostscript() -> Application {
    app::testing::configure()
        .with_envs([
            ("FILES_ENABLED", "true"),
            ("FILES_COMPRESSION", "true"),
            ("FILES_GHOSTSCRIPT_BINARY", "ghostscript-que-no-existe"),
        ])
        .create()
}

fn with_tight_limits() -> Application {
    app::testing::configure()
        .with_envs([
            ("FILES_ENABLED", "true"),
            ("FILES_THROTTLE", "2"),
            ("FILES_MAX_UPLOAD_KB", "1"),
        ])
        .create()
}

/// Ruido determinista: una imagen lisa no deja nada que comprimir.
fn photo(format: ImageFormat) -> Vec<u8> {
    let mut seed = 7_u32;
    let image = RgbImage::from_fn(200, 200, |x, y| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        let noise = (seed >> 24) as u8 / 8;

        image::Rgb([x as u8 / 2 + noise, y as u8 / 2 + noise, noise])
    });
    let mut contents = Cursor::new(Vec::new());

    if format == ImageFormat::Jpeg {
        let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut contents, 100);
        DynamicImage::from(image).write_with_encoder(encoder).unwrap();
    } else {
        DynamicImage::from(image).write_to(&mut contents, format).unwrap();
    }

    contents.into_inner()
}

fn file(name: &str, mime_type: &str, contents: impl Into<Vec<u8>>) -> NewFile {
    NewFile {
        name: name.to_owned(),
        mime_type: Some(mime_type.to_owned()),
        contents: contents.into(),
    }
}

fn png(name: &str) -> NewFile {
    file(name, "image/png", photo(ImageFormat::Png))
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

#[test]
fn the_fingerprint_identifies_the_slot() {
    let slot = FileSlot::new("documentos").key("tipo", "acta").key("anio", "2026");

    assert_eq!(
        slot.fingerprint(),
        FileSlot::new("documentos")
            .key("anio", "2026")
            .key("tipo", "acta")
            .fingerprint()
    );
    assert!(slot.fingerprint().starts_with("documentos:"));
    assert!(!slot.public);

    for other in [
        FileSlot::new("documentos").key("tipo", "anexo").key("anio", "2026"),
        FileSlot::new("otra").key("tipo", "acta").key("anio", "2026"),
        slot.clone().public(),
    ] {
        assert_ne!(slot.fingerprint(), other.fingerprint());
    }
}

#[laravel::test(app = files_on)]
async fn uploading_to_the_same_slot_archives_the_previous_version(_app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let owner = FileOwner::user(user.id);
    let files = store().await;

    let first = files.store(&owner, png("uno.png"), &avatar(), user.id).await?;

    assert_eq!((first.version, first.is_current), (1, true));
    assert_eq!(first.name, "uno.png");
    assert_eq!(first.uploaded_by, Some(user.id));
    assert_eq!(first.compression, CompressionStatus::Pending);
    assert_eq!(first.sync, SyncStatus::Synced);
    assert!(first.is_image() && first.replaced_at.is_none());

    let second = files.store(&owner, png("dos.png"), &avatar(), user.id).await?;
    let history = files.history(&owner, &avatar()).await?;

    assert_eq!(files.current(&owner, &avatar()).await?.unwrap().id, second.id);
    assert_eq!(
        history
            .iter()
            .map(|file| (file.version, file.is_current))
            .collect::<Vec<_>>(),
        [(2, true), (1, false)]
    );
    assert!(history[1].replaced_at.is_some());
    disk.assert_exists(&media(first.id).await.path()).await;
    disk.assert_exists(&media(second.id).await.path()).await;

    Ok(())
}

#[laravel::test(app = files_on)]
async fn simultaneous_uploads_leave_one_current_version(_app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let owner = FileOwner::user(user.id);
    let files = store().await;

    task::map(0..6, 6, async |number| {
        let file = file(&format!("{number}.txt"), "text/plain", "x");

        files.store(&owner, file, &avatar(), user.id).await
    })
    .await?;

    let history = files.history(&owner, &avatar()).await?;

    assert_eq!(
        history.iter().map(|file| file.version).collect::<Vec<_>>(),
        [6, 5, 4, 3, 2, 1]
    );
    assert_eq!(history.iter().filter(|file| file.is_current).count(), 1);

    Ok(())
}

#[laravel::test(app = files_on)]
async fn slots_do_not_share_history(_app: Application) -> laravel::Result<()> {
    let _private = storage::fake("local")?;
    let _public = storage::fake("public")?;
    let owner = FileOwner::new("expediente", 3);
    let files = store().await;
    let contract = FileSlot::new("Actas Notariales").key("tipo", "contrato");
    let annex = FileSlot::new("Actas Notariales").key("tipo", "anexo");

    let first = files.store(&owner, png("c.png"), &contract, 1).await?;
    let second = files.store(&owner, png("a.png"), &annex, 1).await?;
    let public = files
        .store(&owner, png("logo.png"), &FileSlot::new("marca").public(), 1)
        .await?;

    assert_eq!(second.version, 1);
    assert_eq!(files.current(&owner, &contract).await?.unwrap().id, first.id);
    assert_eq!(media(first.id).await.disk, "local");
    assert_eq!(media(public.id).await.disk, "public");
    assert_eq!(
        media(first.id).await.path(),
        format!("expediente/3/actas-notariales/{}/c.png", first.uuid)
    );

    Ok(())
}

#[laravel::test(app = files_on)]
async fn a_client_name_never_leaves_its_folder(_app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let files = store().await;
    let owner = FileOwner::user(1);

    for (name, expected) in [
        ("../../etc/pass wd.png", "-..-etc-pass-wd.png"),
        ("..", "archivo"),
        ("", "archivo"),
    ] {
        let stored = files.store(&owner, png(name), &avatar(), 1).await?;

        assert_eq!(stored.name, expected);
        disk.assert_exists(&media(stored.id).await.path()).await;
    }

    let long = files
        .store(&owner, png(&format!("{}.png", "ñ".repeat(300))), &avatar(), 1)
        .await?;

    assert!(long.name.len() <= 220 && long.name.ends_with(".png"));

    Ok(())
}

#[laravel::test(app = files_on)]
async fn storing_announces_the_file(_app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let events = event::fake().only::<FileStored>();
    let stored = store()
        .await
        .store(&FileOwner::user(1), png("a.png"), &avatar(), 1)
        .await?;

    events.assert_dispatched_where::<FileStored>(|event| {
        event.file_id == stored.id && event.mime_type.as_deref() == Some("image/png")
    });

    Ok(())
}

#[laravel::test(app = files_on)]
async fn archiving_keeps_the_file_and_deleting_does_not(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let owner = FileOwner::user(1);
    let files = store().await;
    let stored = files.store(&owner, png("a.png"), &avatar(), 1).await?;
    let path = media(stored.id).await.path();

    files.archive(stored.id).await?;

    let archived_at = media(stored.id).await.replaced_at;

    assert!(archived_at.is_some());
    assert!(files.current(&owner, &avatar()).await?.is_none());
    assert_eq!(files.history(&owner, &avatar()).await?.len(), 1);
    disk.assert_exists(&path).await;

    app.travel(1.hour());
    files.archive(stored.id).await?;
    files.archive(999_999).await?;
    files.delete(999_999).await?;

    assert_eq!(media(stored.id).await.replaced_at, archived_at);

    files.delete(stored.id).await?;

    assert!(files.history(&owner, &avatar()).await?.is_empty());
    disk.assert_missing(&path).await;

    Ok(())
}

#[laravel::test(app = files_on)]
async fn only_a_valid_signature_opens_a_file(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let files = store().await;
    let file = png("perfil.png");
    let contents = file.contents.clone();
    let stored = files.store(&FileOwner::user(1), file, &avatar(), 1).await?;
    let url = files.url(stored.id, None).await?;

    app.get(format!("/files/{}", stored.id)).await.assert_forbidden();
    app.get(format!("{url}x")).await.assert_forbidden();
    app.get(url.replace("v=", "v=0")).await.assert_forbidden();

    let response = app.get(&url).await;

    response
        .assert_ok()
        .assert_header("content-type", "image/png")
        .assert_header_contains("content-disposition", "inline")
        .assert_header_contains("content-disposition", "perfil.png")
        .assert_header("cache-control", "private, max-age=1800");
    assert_eq!(response.bytes().as_ref(), contents);

    disk.delete(&media(stored.id).await.path()).await?;
    app.get(&url).await.assert_not_found();

    app.travel(31.minutes());
    app.get(&url).await.assert_forbidden();

    Ok(())
}

#[laravel::test(app = files_on)]
async fn hostile_names_and_active_content_are_neutralised(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let files = store().await;
    let quotes = files
        .store(
            &FileOwner::user(1),
            png("foto\".png\"; filename=otro.exe; x=\".png"),
            &avatar(),
            1,
        )
        .await?;
    let response = app.get(files.url(quotes.id, None).await?).await;
    let disposition = response.assert_ok().header("content-disposition").unwrap().to_owned();
    let unescaped = disposition.replace("\\\"", "");

    assert_eq!(unescaped.split(';').next(), Some("inline"));
    assert_eq!(unescaped.split('"').count(), 3, "{disposition}");

    let page = file("hoja.html", "text/html", "<script>alert(1)</script>");
    let page = files.store(&FileOwner::user(1), page, &avatar(), 1).await?;

    app.get(files.url(page.id, None).await?)
        .await
        .assert_ok()
        .assert_header_contains("content-disposition", "attachment");

    Ok(())
}

#[laravel::test(app = with_tight_limits)]
async fn the_configured_limits_apply(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let files = store().await;
    let owner = FileOwner::user(1);

    assert!(
        files
            .store(&owner, file("a.bin", "text/plain", vec![0; 1025]), &avatar(), 1)
            .await
            .is_err()
    );
    assert!(files.history(&owner, &avatar()).await?.is_empty());

    let stored = files
        .store(&owner, file("a.txt", "text/plain", "x"), &avatar(), 1)
        .await?;
    let url = files.url(stored.id, None).await?;

    app.get(&url).await.assert_ok();
    app.get(&url).await.assert_ok();
    app.get(&url).await.assert_too_many_requests();

    Ok(())
}

#[laravel::test(app = with_sync)]
async fn syncing_moves_the_file_to_its_disk(app: Application) -> laravel::Result<()> {
    let staging = storage::fake("local")?;
    let target = storage::fake("public")?;
    let files = store().await;

    let stored = files.store(&FileOwner::user(1), png("a.png"), &avatar(), 1).await?;
    let media = media(stored.id).await;

    assert_eq!(stored.sync, SyncStatus::Local);
    assert_eq!((media.disk.as_str(), media.sync_status), ("public", SyncStatus::Synced));
    target.assert_exists(&media.path()).await;
    staging.assert_missing(&media.path()).await;

    app.get(files.url(stored.id, None).await?).await.assert_ok();

    Ok(())
}

#[laravel::test(app = with_unreachable_target)]
async fn a_failed_sync_keeps_serving_the_local_copy(app: Application) -> laravel::Result<()> {
    let staging = storage::fake("local")?;
    let files = store().await;
    let owner = FileOwner::user(1);

    // Con la cola síncrona de los tests, el fallo del trabajo llega hasta aquí...
    assert!(files.store(&owner, png("a.png"), &avatar(), 1).await.is_err());

    let stored = files.current(&owner, &avatar()).await?.unwrap();
    let media = media(stored.id).await;

    assert_eq!((media.disk.as_str(), stored.sync), ("local", SyncStatus::Failed));
    staging.assert_exists(&media.path()).await;
    app.get(files.url(stored.id, None).await?).await.assert_ok();

    Ok(())
}

#[laravel::test(app = with_compression)]
async fn compression_only_replaces_a_file_with_a_smaller_one(_app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let files = store().await;
    let owner = FileOwner::user(1);
    let jpeg = photo(ImageFormat::Jpeg);
    let original = jpeg.len() as u64;

    let stored = files
        .store(&owner, file("foto.jpg", "image/jpeg", jpeg), &avatar(), 1)
        .await?;
    let compressed = media(stored.id).await;

    assert_eq!(compressed.compression_status, CompressionStatus::Done);
    assert!(compressed.size < original);
    assert_eq!(disk.size(&compressed.path()).await?, compressed.size);

    let archive = files
        .store(&owner, file("datos.zip", "application/zip", "PK"), &avatar(), 1)
        .await?;
    assert_eq!(media(archive.id).await.compression_status, CompressionStatus::Skipped);

    let broken = files
        .store(&owner, file("rota.png", "image/png", "no soy un png"), &avatar(), 1)
        .await?;
    let broken = media(broken.id).await;
    assert_eq!(broken.compression_status, CompressionStatus::Failed);
    disk.assert_contents(&broken.path(), "no soy un png").await;

    Ok(())
}

#[laravel::test(app = with_compression)]
async fn pdfs_go_through_ghostscript(_app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let processes = process::fake().with("*", process::result().exit_code(1));
    let pdf = file("acta.pdf", "application/pdf", "%PDF-1.7 corrupto");
    let stored = store().await.store(&FileOwner::user(1), pdf, &avatar(), 1).await?;
    let media = media(stored.id).await;

    processes.assert_ran_where(|process| process.command().contains("-dPDFSETTINGS=/ebook"));
    assert_eq!(media.compression_status, CompressionStatus::Failed);
    disk.assert_contents(&media.path(), "%PDF-1.7 corrupto").await;

    Ok(())
}

#[laravel::test(app = without_ghostscript)]
async fn pdfs_are_skipped_without_ghostscript(_app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let pdf = file("acta.pdf", "application/pdf", "%PDF-1.7");
    let stored = store().await.store(&FileOwner::user(1), pdf, &avatar(), 1).await?;

    assert_eq!(media(stored.id).await.compression_status, CompressionStatus::Skipped);

    Ok(())
}

#[laravel::test(app = with_compression_and_sync)]
async fn compressed_files_are_synced_afterwards(_app: Application) -> laravel::Result<()> {
    let _staging = storage::fake("local")?;
    let target = storage::fake("public")?;
    let files = store().await;

    for (file, status) in [
        (
            file("foto.jpg", "image/jpeg", photo(ImageFormat::Jpeg)),
            CompressionStatus::Done,
        ),
        (file("rota.png", "image/png", "nada"), CompressionStatus::Failed),
    ] {
        let stored = files.store(&FileOwner::user(1), file, &avatar(), 1).await?;
        let media = media(stored.id).await;

        assert_eq!(media.compression_status, status);
        assert_eq!((media.disk.as_str(), media.sync_status), ("public", SyncStatus::Synced));
        assert_eq!(target.size(&media.path()).await?, media.size);
    }

    Ok(())
}

#[laravel::test(app = files_on)]
async fn cleanup_only_deletes_old_archived_versions(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let files = store().await;
    let owner = FileOwner::user(1);
    let old = files.store(&owner, png("vieja.png"), &avatar(), 1).await?;
    let recent = files.store(&owner, png("reciente.png"), &avatar(), 1).await?;
    let path = media(old.id).await.path();

    app.travel(55.days());
    let current = files.store(&owner, png("vigente.png"), &avatar(), 1).await?;
    app.travel(5.days());

    app.command("files:cleanup --days=30 --dry-run")
        .await
        .assert_successful()
        .assert_error_output_contains("Simulacro: se borrarían 1");
    assert_eq!(files.history(&owner, &avatar()).await?.len(), 3);

    app.command("files:cleanup --days=30").await.assert_successful();

    let remaining: Vec<u64> = files
        .history(&owner, &avatar())
        .await?
        .iter()
        .map(|file| file.id)
        .collect();

    assert_eq!(remaining, [current.id, recent.id]);
    disk.assert_missing(&path).await;

    app.travel(365.days());
    app.command("files:cleanup --days=1").await.assert_successful();

    assert_eq!(files.current(&owner, &avatar()).await?.unwrap().id, current.id);

    Ok(())
}

#[laravel::test(app = files_on)]
async fn the_cleanup_is_scheduled(app: Application) {
    app.command("schedule:list")
        .await
        .assert_successful()
        .assert_output_contains("files:cleanup --days=30");
}

#[laravel::test(app = files_on)]
async fn deleting_an_account_deletes_its_files(_app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let files = store().await;
    let user = User::factory().create().await?;
    let owner = FileOwner::user(user.id);
    let stored = files.store(&owner, png("a.png"), &avatar(), user.id).await?;
    let path = media(stored.id).await.path();

    user.delete().await?;

    assert!(files.history(&owner, &avatar()).await?.is_empty());
    disk.assert_missing(&path).await;

    Ok(())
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
    app.command("files:cleanup").await.assert_exit_code(1);
    app.command("schedule:list")
        .await
        .assert_output_missing("files:cleanup");

    Ok(())
}

#[laravel::test(app = files_on)]
async fn editors_replace_and_remove_an_avatar(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let editor = User::factory().role(Role::Superadmin).create().await?;
    let user = User::factory().create().await?;
    let owner = FileOwner::user(user.id);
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
        .store(&FileOwner::user(user.id), png("a.png"), &avatar(), user.id)
        .await?;
    let action = format!("/users/{}/avatar", user.id);

    app.post(&action)
        .acting_as(&viewer)
        .attach("file", Attachment::fake_image("b.png", 20, 20))
        .await
        .assert_forbidden();
    app.delete(&action).acting_as(&viewer).await.assert_forbidden();
    app.delete(&action).await.assert_redirect_to("/login");

    let current = files.current(&FileOwner::user(user.id), &avatar()).await?;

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

    let current = store().await.current(&FileOwner::user(user.id), &avatar()).await?;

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
        .store(&FileOwner::user(user.id), png("a.png"), &avatar(), admin.id)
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
    let owner = FileOwner::user(user.id);
    let slot = FileSlot::new("avatar");
    let file = || NewFile {
        name: "a.txt".into(),
        mime_type: None,
        contents: b"hola".to_vec(),
    };

    files.store(&owner, file(), &slot, user.id).await?;
    ferrum_tenancy::identify("acme")?;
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
