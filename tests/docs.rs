use laravel::testing::prelude::*;

fn enabled() -> Application {
    app::testing::configure()
        .with_envs([
            ("DOCS_ENABLED", "true"),
            ("DOCS_REPOSITORY_URL", "https://github.com/acme/kore-rust"),
        ])
        .create()
}

fn without_repository() -> Application {
    app::testing::configure().with_env("DOCS_ENABLED", "true").create()
}

#[laravel::test(app = enabled)]
async fn the_index_lists_every_document(app: Application) {
    app.get("/docs")
        .await
        .assert_ok()
        .assert_inertia()
        .component("docs/Show")
        .equals("document.path", "README")
        .equals("document.title", "Documentación de Kore Rust")
        .equals(
            "source_url",
            "https://github.com/acme/kore-rust/blob/main/docs/README.md",
        )
        .satisfies("entries", |entries: Vec<serde_json::Value>| {
            [("decisiones", "Decisiones"), ("modules/webhooks", "Webhooks")]
                .iter()
                .all(|(path, title)| {
                    entries
                        .iter()
                        .any(|entry| entry["path"] == *path && entry["title"] == *title)
                })
        });
}

#[laravel::test(app = enabled)]
async fn a_document_is_rendered_with_its_index(app: Application) {
    app.get("/docs/modules/webhooks")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("document.title", "Webhooks")
        .equals(
            "source_url",
            "https://github.com/acme/kore-rust/blob/main/docs/modules/webhooks.md",
        )
        .satisfies("document.html", |html: String| {
            html.contains("<table>") && html.contains("<h2 id=")
        })
        .satisfies("document.headings", |headings: Vec<serde_json::Value>| {
            headings.len() > 2
        });
}

#[laravel::test(app = without_repository)]
async fn the_link_to_the_source_needs_a_repository(app: Application) {
    app.get("/docs/decisiones")
        .await
        .assert_inertia()
        .equals("source_url", serde_json::Value::Null);
}

#[laravel::test(app = enabled)]
async fn nothing_outside_the_folder_is_served(app: Application) {
    for path in [
        "/docs/no-existe",
        "/docs/modules/no-existe",
        "/docs/modules",
        "/docs/AGENTS",
        "/docs/../.env",
        "/docs/..%2F.env",
        "/docs/%2e%2e/AGENTS",
        "/docs/%2e%2e%2fAGENTS",
        "/docs/modules/../../AGENTS",
        "/docs/decisiones.md",
        "/docs/decisiones%00",
    ] {
        app.get(path).await.assert_not_found();
    }
}

#[laravel::test]
async fn with_the_toggle_off_there_is_no_viewer(app: Application) {
    app.get("/docs").await.assert_not_found();
    app.get("/docs/decisiones").await.assert_not_found();
}
