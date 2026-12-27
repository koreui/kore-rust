#![allow(clippy::unwrap_used)]

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use app::core::alerts::OperationsAlert;
use app::models::{HealthCheckResult, HealthStatus};
use laravel::testing::prelude::*;
use laravel::{mail, storage};
use zip::ZipArchive;

const SECRET: &str = "un-secreto-de-pruebas";

fn enabled() -> Application {
    app::testing::configure()
        .with_envs([("BACKUP_ENABLED", "true"), ("BACKUP_NAME", "copias")])
        .create()
}

fn encrypted() -> Application {
    app::testing::configure()
        .with_envs([
            ("BACKUP_ENABLED", "true"),
            ("BACKUP_NAME", "copias"),
            ("BACKUP_ARCHIVE_PASSWORD", SECRET),
        ])
        .create()
}

fn with_pg_dump(binary: &'static str) -> Application {
    app::testing::configure()
        .with_envs([
            ("BACKUP_ENABLED", "true"),
            ("BACKUP_NAME", "copias"),
            ("BACKUP_PG_DUMP_BINARY", binary),
        ])
        .create()
}

fn dumping() -> Application {
    with_pg_dump(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/pg_dump"))
}

fn failing_to_dump() -> Application {
    with_pg_dump(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/pg_dump-failing"))
}

/// Abre la única copia del disco `local`.
async fn archive() -> laravel::Result<ZipArchive<File>> {
    let disk = storage::disk("local")?;
    let paths: Vec<String> = laravel::stream::TryStreamExt::try_collect(disk.files("copias")).await?;
    assert_eq!(paths.len(), 1, "{paths:?}");

    Ok(ZipArchive::new(File::open(disk.path(&paths[0])?.unwrap())?).unwrap())
}

async fn store(made_hours_ago: i64) -> laravel::Result<String> {
    let made_at = (laravel::now() - made_hours_ago.hours()).timestamp();
    let path = format!("copias/{}", made_at.strftime("%Y-%m-%d-%H-%M-%S.zip"));
    storage::disk("local")?.put(&path, "zip").await?;

    Ok(path)
}

#[laravel::test]
async fn nothing_exists_with_the_toggle_off(app: Application) -> laravel::Result<()> {
    for command in ["backup:run", "backup:clean", "backup:monitor", "backup:list"] {
        app.command(command).await.assert_failed();
    }

    app.command("schedule:list").await.assert_output_missing("backup:");

    app.command("health:check").await.assert_successful();
    let checks = HealthCheckResult::check_name.eq("Backups");
    assert_eq!(HealthCheckResult::query().filter(checks).count().await?, 0);

    Ok(())
}

#[laravel::test(app = enabled)]
async fn it_is_scheduled_with_the_toggle_on(app: Application) {
    app.command("schedule:list")
        .await
        .assert_output_contains("backup:clean")
        .assert_output_contains("backup:run")
        .assert_output_contains("backup:monitor");
}

#[laravel::test(app = encrypted)]
async fn the_archive_is_encrypted_with_a_password(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let source = app_file("storage/app/public/copia-cifrada.txt", "contenido de prueba");

    app.command("backup:run --only-files --disable-notifications")
        .await
        .assert_successful();

    let mut archive = archive().await?;
    let name = "storage/app/public/copia-cifrada.txt";
    assert!(archive.by_name(name).is_err());

    let mut contents = String::new();
    archive
        .by_name_decrypt(name, SECRET.as_bytes())
        .unwrap()
        .read_to_string(&mut contents)?;
    assert_eq!(contents, "contenido de prueba");
    drop(source);

    Ok(())
}

#[laravel::test(app = enabled)]
async fn without_a_password_the_archive_is_in_the_clear(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let source = app_file("storage/app/public/copia-abierta.txt", "contenido de prueba");

    app.command("backup:run --only-files --disable-notifications")
        .await
        .assert_successful();

    assert!(
        !archive()
            .await?
            .by_name("storage/app/public/copia-abierta.txt")
            .unwrap()
            .encrypted()
    );
    drop(source);

    Ok(())
}

#[laravel::test(app = dumping)]
async fn the_database_password_is_not_an_argument(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;

    app.command("backup:run --only-db --disable-notifications")
        .await
        .assert_successful();

    let mut dump = String::new();
    archive()
        .await?
        .by_name("db-dumps/database.sql")
        .unwrap()
        .read_to_string(&mut dump)?;
    let (arguments, password) = dump.split_once("password: ").unwrap();

    assert!(arguments.contains("--dbname=postgres://"), "{arguments}");
    assert!(!password.trim().is_empty());
    assert!(!arguments.contains(&format!(":{}@", password.trim())), "{arguments}");

    Ok(())
}

#[laravel::test(app = failing_to_dump)]
async fn a_failed_dump_is_reported_and_stores_nothing(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let mail = mail::fake();

    app.command("backup:run").await.assert_failed();

    mail.assert_sent_where::<OperationsAlert>(|sent| sent.mailable().lines[0].contains("server version mismatch"));
    disk.assert_missing("copias").await;

    Ok(())
}

#[laravel::test(app = enabled)]
async fn the_monitor_and_health_agree(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let mail = mail::fake();

    let backups = async || -> laravel::Result<HealthStatus> {
        app.command("health:check").await.assert_successful();

        Ok(HealthCheckResult::query()
            .filter(HealthCheckResult::check_name.eq("Backups"))
            .order_by(HealthCheckResult::id.desc())
            .first_or_fail()
            .await?
            .status)
    };

    app.command("backup:monitor").await.assert_failed();
    assert_eq!(backups().await?, HealthStatus::Failed);

    store(48).await?;
    app.command("backup:monitor").await.assert_failed();
    assert_eq!(backups().await?, HealthStatus::Failed);

    store(3).await?;
    app.command("backup:monitor").await.assert_successful();
    assert_eq!(backups().await?, HealthStatus::Ok);

    mail.assert_sent_times::<OperationsAlert>(3);

    Ok(())
}

#[laravel::test(app = enabled)]
async fn cleaning_only_removes_expired_backups(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let recent = store(2).await?;
    let ancient = store(24 * 365 * 4).await?;
    storage::disk("local")?.put("copias/notas.txt", "ajeno").await?;

    app.command("backup:clean --disable-notifications")
        .await
        .assert_successful();

    disk.assert_exists(&recent).await;
    disk.assert_missing(&ancient).await;
    disk.assert_exists("copias/notas.txt").await;

    Ok(())
}

/// El disco `local` es otro en el test, como cuando `BACKUP_DISKS` pasa de `local` a `s3`.
#[laravel::test(app = enabled)]
async fn a_copy_never_includes_the_ones_left_in_the_local_disk(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let source = app_file("storage/app/private/copias/anterior.zip", "copia vieja");

    app.command("backup:run --only-files --disable-notifications")
        .await
        .assert_successful();

    assert!(
        archive()
            .await?
            .by_name("storage/app/private/copias/anterior.zip")
            .is_err()
    );
    drop(source);

    Ok(())
}

#[laravel::test(app = enabled)]
async fn an_interrupted_copy_leaves_no_dump_behind(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let temporary = Path::new(env!("CARGO_MANIFEST_DIR")).join("storage/app/backup-temp");
    let (abandoned, running) = (temporary.join("test-abandonada"), temporary.join("test-en-marcha"));

    for directory in [&abandoned, &running] {
        fs::create_dir_all(directory)?;
        fs::write(directory.join("database.sql"), "datos sin cifrar")?;
    }
    File::open(&abandoned)?.set_modified(SystemTime::UNIX_EPOCH)?;

    app.command("backup:run --only-files --disable-notifications")
        .await
        .assert_successful();

    let survived = running.exists();
    fs::remove_dir_all(&running)?;
    assert!(!abandoned.exists());
    assert!(survived);

    Ok(())
}

/// Un archivo de la aplicación que se borra al salir del test, también si falla.
struct AppFile(PathBuf);

fn app_file(path: &str, contents: &str) -> AppFile {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, contents).unwrap();

    AppFile(path)
}

impl Drop for AppFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
