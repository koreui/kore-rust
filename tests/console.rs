use laravel::testing::prelude::*;

fn with_secrets() -> Application {
    app::testing::configure()
        .with_envs([
            ("BACKUP_ENABLED", "true"),
            ("BACKUP_ARCHIVE_PASSWORD", "no-me-enseñes"),
            ("WEBHOOKS_ENABLED", "true"),
        ])
        .create()
}

#[laravel::test(app = with_secrets)]
async fn about_summarizes_the_installation_without_secrets(app: Application) {
    app.command("about")
        .await
        .assert_successful()
        .assert_output_contains("WEBHOOKS_ENABLED")
        .assert_output_contains("API_DOCS")
        .assert_output_contains("zip cifrado")
        .assert_output_contains("sin DSN")
        .assert_output_missing("no-me-enseñes");
}

#[laravel::test]
async fn maintenance_is_scheduled(app: Application) {
    let schedule = app.command("schedule:list").await;

    for command in [
        "health:check",
        "health:schedule-check-heartbeat",
        "queue:prune-batches",
        "queue:flush --hours=168",
        "auth:prune-tokens",
    ] {
        schedule.assert_output_contains(command);
    }
}
