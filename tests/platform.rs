use app::models::User;
use laravel::testing::prelude::*;

fn with_docs() -> Application {
    app::testing::configure().with_env("DOCS_ENABLED", "true").create()
}

fn with_a_repository() -> Application {
    app::testing::configure()
        .with_env("DOCS_REPOSITORY_URL", "https://github.com/acme/kore-rust")
        .create()
}

#[laravel::test]
async fn every_response_carries_the_security_headers(app: Application) {
    for path in ["/login", "/api/v1/auth/me", "/no-existe"] {
        app.get(path)
            .await
            .assert_header("x-frame-options", "SAMEORIGIN")
            .assert_header("x-content-type-options", "nosniff")
            .assert_header("referrer-policy", "strict-origin-when-cross-origin")
            .assert_header_contains("content-security-policy", "script-src 'self';")
            .assert_header_present("strict-transport-security");
    }
}

#[laravel::test]
async fn unknown_api_routes_use_the_error_contract(app: Application) {
    app.get("/api/v1/no-existe")
        .await
        .assert_not_found()
        .assert_json_path("error.code", "not_found")
        .assert_json_path("error.message", "No se encontró el recurso solicitado.");

    app.get("/api/v1/users")
        .await
        .assert_unauthorized()
        .assert_json_path("error.message", "No has iniciado sesión.");
}

#[laravel::test]
async fn forbidden_api_requests_are_explained_in_spanish(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/api/v1/users")
        .acting_as(&user)
        .await
        .assert_forbidden()
        .assert_json_path("error.message", "No tienes permiso para hacer esto.");

    Ok(())
}

fn behind_a_proxy() -> Application {
    app::testing::configure().with_env("TRUSTED_PROXIES", "*").create()
}

/// Quien llama puede escribir lo que quiera en `X-Forwarded-*`.
#[laravel::test]
async fn forwarded_headers_are_ignored_without_a_trusted_proxy(app: Application) {
    let response = app.get("/dashboard").header("X-Forwarded-Proto", "https").await;

    assert!(response.header("location").unwrap_or_default().starts_with("http://"));
}

#[laravel::test(app = behind_a_proxy)]
async fn a_trusted_proxy_says_how_the_request_arrived(app: Application) {
    let response = app.get("/dashboard").header("X-Forwarded-Proto", "https").await;

    assert!(response.header("location").unwrap_or_default().starts_with("https://"));
}

/// La portada nunca enlaza a un `/docs` que no existe.
#[laravel::test]
async fn the_landing_page_is_public(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Welcome")
        .equals("docs_url", json!(null));
}

#[laravel::test(app = with_docs)]
async fn the_landing_page_links_to_the_docs_viewer(app: Application) {
    app.get("/").await.assert_inertia().equals("docs_url", "/docs");
}

#[laravel::test(app = with_a_repository)]
async fn the_landing_page_links_to_the_repository(app: Application) {
    app.get("/")
        .await
        .assert_inertia()
        .equals("docs_url", "https://github.com/acme/kore-rust/tree/main/docs");
}
