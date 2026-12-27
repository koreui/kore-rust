use app::core::access::Role;
use app::core::alerts::OperationsAlert;
use app::models::{HealthCheckResult, HealthStatus, User};
use laravel::http::client;
use laravel::testing::prelude::*;
use laravel::{cache, mail, storage};

const TOKEN: &str = "un-token-secreto";

fn with_token() -> Application {
    app::testing::configure()
        .with_env("HEALTH_SECRET_TOKEN", TOKEN)
        .create()
}

fn with_alerts() -> Application {
    app::testing::configure()
        .with_env("HEALTH_NOTIFICATION_MAIL", "guardia@example.com")
        .create()
}

fn with_external_heartbeat() -> Application {
    app::testing::configure()
        .with_env("SCHEDULE_HEARTBEAT_URL", "https://latidos.example.com/abc")
        .create()
}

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

#[laravel::test(app = with_token)]
async fn the_json_requires_the_secret_token(app: Application) {
    app.get("/health/json").await.assert_forbidden();
    app.get("/health/json")
        .header("X-Secret-Token", "otro")
        .await
        .assert_forbidden();

    app.get("/health/json?fresh=1")
        .header("X-Secret-Token", TOKEN)
        .await
        .assert_ok()
        .assert_json_path("checkResults.0.name", "Database")
        .assert_json_path("checkResults.0.status", "ok");
}

/// Kore la deja abierta a cualquiera si nadie configura el token.
#[laravel::test]
async fn without_a_configured_token_the_json_is_closed(app: Application) {
    app.get("/health/json").await.assert_forbidden();
    app.get("/health/json")
        .header("X-Secret-Token", "")
        .await
        .assert_forbidden();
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
        .equals("results.0.check_name", "Database");

    Ok(())
}

#[laravel::test]
async fn a_stopped_schedule_or_queue_is_noticed(app: Application) -> laravel::Result<()> {
    app.command("health:check").await.assert_successful();
    assert_eq!(status_of("Schedule").await?, HealthStatus::Failed);
    assert_eq!(status_of("Queue").await?, HealthStatus::Failed);
    app.command("health:check --fail-command-on-failing-check")
        .await
        .assert_failed();

    app.command("health:schedule-check-heartbeat").await.assert_successful();
    app.command("health:check").await.assert_successful();
    assert_eq!(status_of("Schedule").await?, HealthStatus::Ok);
    assert_eq!(status_of("Queue").await?, HealthStatus::Ok);

    app.travel(7.minutes());
    app.command("health:check").await.assert_successful();
    assert_eq!(status_of("Schedule").await?, HealthStatus::Failed);

    Ok(())
}

#[laravel::test(app = with_external_heartbeat)]
async fn the_heartbeat_reaches_the_external_monitor(app: Application) {
    let http = client::fake();

    app.command("health:schedule-check-heartbeat").await.assert_successful();

    http.assert_sent(|request| request.url() == "https://latidos.example.com/abc");
}

#[laravel::test(app = with_alerts)]
async fn failures_are_mailed_once_an_hour(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    app.command("health:check").await.assert_successful();
    app.command("health:check").await.assert_successful();
    mail.assert_sent_times::<OperationsAlert>(1);
    mail.assert_sent_to::<OperationsAlert>("guardia@example.com");

    cache::forget("health:alerted").await?;
    app.command("health:check --no-notification").await.assert_successful();
    mail.assert_sent_times::<OperationsAlert>(1);

    Ok(())
}

#[laravel::test]
async fn the_history_is_kept_for_five_days(app: Application) -> laravel::Result<()> {
    app.command("health:check").await.assert_successful();
    let checks = HealthCheckResult::query().count().await?;

    app.travel(121.hours());
    app.command("health:check").await.assert_successful();

    assert_eq!(HealthCheckResult::query().count().await?, checks);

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
