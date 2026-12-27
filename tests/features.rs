use app::config::features::Feature;
use app::core::features::require_feature;
use app::models::User;
use laravel::db::{self, col};
use laravel::feature::flag;
use laravel::testing::prelude::*;

fn with_guarded_routes() -> Application {
    app::testing::configure()
        .with_envs([("FEATURE_REPORTS", "true"), ("FEATURE_API_WEBHOOKS", "false")])
        .with_routing(|routing, _| {
            routing
                .web(|route| {
                    route
                        .get("/_test/reports", async || "ok")
                        .middleware(require_feature(Feature::Reports));
                    route
                        .get("/_test/webhooks", async || "ok")
                        .middleware(require_feature(Feature::ApiWebhooks));
                })
                .api(|route| {
                    route
                        .get("/_test/webhooks", async || "ok")
                        .middleware(require_feature(Feature::ApiWebhooks));
                });
        })
        .create()
}

fn with_stored_flags() -> Application {
    app::testing::configure().with_env("FEATURE_STORE", "database").create()
}

#[laravel::test(app = with_guarded_routes)]
async fn a_licensed_feature_lets_the_request_through(app: Application) {
    app.get("/_test/reports").await.assert_ok().assert_see("ok");
}

#[laravel::test(app = with_guarded_routes)]
async fn an_unlicensed_feature_is_a_403_that_explains_itself(app: Application) {
    let message = "Este módulo no está disponible en esta instalación.";

    app.get("/_test/webhooks").await.assert_forbidden().assert_see(message);
    app.get("/api/_test/webhooks")
        .await
        .assert_forbidden()
        .assert_json_path("error.code", "forbidden")
        .assert_json_path("error.message", message);
}

#[laravel::test(app = with_guarded_routes)]
async fn pages_know_what_the_installation_includes(app: Application) {
    app.get("/login")
        .await
        .assert_inertia()
        .equals("features.reports", true)
        .equals("features.api_webhooks", false);
}

#[laravel::test(app = with_guarded_routes)]
async fn the_command_lists_each_feature_with_its_variable(app: Application) {
    app.command("features:list")
        .await
        .assert_successful()
        .assert_output_contains("reports")
        .assert_output_contains("FEATURE_API_WEBHOOKS");
}

#[flag(name = "beta-panel")]
fn beta_panel(user: &User) -> bool {
    user.email == "beta@example.com"
}

#[laravel::test(app = with_stored_flags)]
async fn user_flags_are_resolved_once_and_stored() -> laravel::Result<()> {
    let allowed = User::factory()
        .state(|user, _| user.email("beta@example.com"))
        .create()
        .await?;
    let denied = User::factory().create().await?;

    assert!(allowed.features().active(beta_panel).await?);
    assert!(!denied.features().active(beta_panel).await?);
    assert_eq!(
        db::table("features")
            .filter(col("name").eq("beta-panel"))
            .count()
            .await?,
        2
    );

    Ok(())
}
