use std::collections::BTreeSet;

use app::core::access::Role;
use app::models::User;
use laravel::testing::prelude::*;
use serde_json::Value;

/// Todos los módulos encendidos: lo que se comprueba es que ninguna ruta quede sin documentar.
fn documented() -> Application {
    app::testing::configure()
        .with_envs([
            ("API_DOCS", "true"),
            ("DOCS_ENABLED", "true"),
            ("DEVICES_ENABLED", "true"),
            ("FILES_ENABLED", "true"),
            ("MX_ENABLED", "true"),
            ("NOTIFICATIONS_ENABLED", "true"),
            ("PDF_ENABLED", "true"),
            ("WEBHOOKS_ENABLED", "true"),
        ])
        .create()
}

fn without_api() -> Application {
    app::testing::configure()
        .with_envs([("API_DOCS", "true"), ("API_ENABLED", "false")])
        .create()
}

async fn document(app: &Application) -> laravel::Result<Value> {
    let superadmin = User::factory().role(Role::Superadmin).create().await?;

    Ok(app
        .get("/api/docs.json")
        .acting_as(&superadmin)
        .await
        .assert_ok()
        .json())
}

#[laravel::test]
async fn nothing_is_served_with_the_toggle_off(app: Application) {
    app.get("/api/docs").await.assert_not_found();
    app.get("/api/docs.json").await.assert_not_found();
}

#[laravel::test(app = without_api)]
async fn without_an_api_there_is_nothing_to_document(app: Application) {
    app.get("/api/docs.json").await.assert_not_found();
}

#[laravel::test(app = documented)]
async fn only_the_superadmin_opens_it(app: Application) -> laravel::Result<()> {
    let admin = User::factory().role(Role::Admin).create().await?;
    let superadmin = User::factory().role(Role::Superadmin).create().await?;

    for path in ["/api/docs", "/api/docs.json"] {
        app.get(path).await.assert_forbidden();
        app.get(path).acting_as(&admin).await.assert_forbidden();
        app.get(path).acting_as(&superadmin).await.assert_ok();
    }

    // El visor de docs/ también está encendido y no se queda esta dirección...
    app.get("/api/docs")
        .acting_as(&superadmin)
        .await
        .assert_inertia()
        .component("api/Docs");

    Ok(())
}

#[laravel::test(app = documented)]
async fn every_versioned_route_is_documented(app: Application) -> laravel::Result<()> {
    let document = document(&app).await?;

    let routes: BTreeSet<String> = app
        .routes()
        .iter()
        .filter(|route| route.uri.starts_with("/api/v1/"))
        .flat_map(|route| {
            route
                .methods
                .iter()
                .filter(|method| *method != "HEAD")
                .map(|method| format!("{method} {}", route.uri))
        })
        .collect();

    let documented: BTreeSet<String> = document["paths"]
        .as_object()
        .into_iter()
        .flatten()
        .flat_map(|(path, item)| {
            item.as_object()
                .into_iter()
                .flatten()
                .map(move |(method, _)| format!("{} {path}", method.to_uppercase()))
        })
        .collect();

    assert!(routes.contains("GET /api/v1/users/{user}"));
    assert_eq!(
        routes, documented,
        "añade #[utoipa::path] al handler y su ApiDocs a modules::api_docs"
    );

    Ok(())
}

#[laravel::test(app = documented)]
async fn it_describes_the_contract(app: Application) -> laravel::Result<()> {
    let document = document(&app).await?;

    assert!(
        document["openapi"]
            .as_str()
            .is_some_and(|version| version.starts_with("3."))
    );
    assert_eq!(document["info"]["version"], "v1");
    assert_eq!(document["info"]["title"], format!("{} API", laravel::config().app.name));

    let login = &document["paths"]["/api/v1/auth/login"]["post"];
    assert_eq!(login["security"], json!([{}]));
    assert!(login["responses"]["422"].is_object());
    assert!(login["responses"]["401"].is_null());

    let show = &document["paths"]["/api/v1/users/{user}"]["get"];
    assert_eq!(show["security"], json!([{ "token": [] }]));
    assert!(show["responses"]["404"].is_object());
    assert_eq!(show["operationId"], "get-users-user");

    Ok(())
}

/// Toda referencia apunta a un esquema que existe: con uno de menos, un cliente generado no compila.
#[laravel::test(app = documented)]
async fn every_reference_resolves(app: Application) -> laravel::Result<()> {
    fn references(value: &Value, found: &mut Vec<String>) {
        match value {
            Value::Object(object) => {
                found.extend(object.get("$ref").and_then(Value::as_str).map(str::to_owned));
                object.values().for_each(|value| references(value, found));
            }
            Value::Array(values) => values.iter().for_each(|value| references(value, found)),
            _ => {}
        }
    }

    let document = document(&app).await?;
    let mut found = Vec::new();
    references(&document, &mut found);

    assert!(!found.is_empty());

    for reference in found {
        assert!(
            document.pointer(reference.trim_start_matches('#')).is_some(),
            "{reference} no existe"
        );
    }

    Ok(())
}

#[laravel::test]
async fn the_specification_is_exported_to_a_file(app: Application) -> laravel::Result<()> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("openapi.json");

    app.command_args(["api:docs", "--path", &path.to_string_lossy()])
        .await
        .assert_successful();

    let document: Value = serde_json::from_slice(&std::fs::read(path)?)?;
    assert!(document["paths"]["/api/v1/user"].is_object());

    Ok(())
}
