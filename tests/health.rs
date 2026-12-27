use app::core::access::Role;
use app::models::User;
use ferrum_health::{HealthCheckResult, HealthStatus};
use laravel::storage;
use laravel::testing::prelude::*;

fn with_backups() -> Application {
    app::testing::configure()
        .with_envs([("BACKUP_ENABLED", "true"), ("BACKUP_NAME", "copias")])
        .create()
}

async fn status_of(name: &str) -> laravel::Result<HealthStatus> {
    let result = HealthCheckResult::query()
        .filter(HealthCheckResult::check_name.eq(name))
        .order_by(HealthCheckResult::id.desc())
        .first_or_fail()
        .await?;

    Ok(result.status)
}

#[laravel::test]
async fn only_the_superadmin_sees_the_page(app: Application) -> laravel::Result<()> {
    let admin = User::factory().role(Role::Admin).create().await?;
    let superadmin = User::factory().role(Role::Superadmin).create().await?;

    app.get("/health").await.assert_redirect_to("/login");
    app.get("/health").acting_as(&admin).await.assert_forbidden();
    app.get("/health")
        .acting_as(&superadmin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("health/Show")
        .equals("results", json!([]));

    app.command("health:check").await.assert_successful();

    app.get("/health")
        .acting_as(&superadmin)
        .await
        .assert_inertia()
        .equals("results.0.check_name", "Database")
        .equals("results.0.status", "ok");

    // Con `fresh` se repiten...
    let before = HealthCheckResult::query().count().await?;
    app.get("/health?fresh=1").acting_as(&superadmin).await.assert_ok();
    assert_eq!(HealthCheckResult::query().count().await?, before * 2);

    Ok(())
}

#[laravel::test(app = with_backups)]
async fn backups_must_be_complete_and_recent(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let store = async |hours: i64, suffix: &str| {
        let made_at = (laravel::now() - hours.hours()).timestamp();
        let path = format!("copias/{}{suffix}.zip", made_at.strftime("%Y-%m-%d-%H-%M-%S"));

        storage::disk("local")?.put(&path, "zip").await
    };

    // Lo mismo que dice `backup:monitor`...
    for (hours, suffix, healthy) in [(48, "", false), (3, "-db", false), (3, "", true)] {
        store(hours, suffix).await?;
        app.command("health:check").await.assert_successful();
        let monitor = app.command("backup:monitor --disable-notifications").await;

        if healthy {
            monitor.assert_successful();
            assert_eq!(status_of("Backups").await?, HealthStatus::Ok);
        } else {
            monitor.assert_failed();
            assert_eq!(status_of("Backups").await?, HealthStatus::Failed);
        }
    }

    Ok(())
}

#[laravel::test]
async fn without_backups_their_check_does_not_exist(app: Application) -> laravel::Result<()> {
    app.command("health:check").await.assert_successful();

    assert!(status_of("Backups").await.is_err());

    Ok(())
}
