use std::path::PathBuf;

use laravel::auth::Auth;
use laravel::console::{Console, command};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use utoipa::openapi::OpenApi;

use crate::config::api::Api;
use crate::config::toggles::{Toggles, toggles};
use crate::core::openapi;
use crate::core::operations::OperationsPolicy;
use crate::models::User;
use crate::modules;

/// `/api/docs` y no `/docs/api`: esa dirección es del visor de `docs/`.
pub fn routes(route: &mut Router, toggles: &Toggles, api: &Api) {
    if !toggles.api || !api.docs {
        return;
    }

    route.get("/api/docs", show);
    route.get("/api/docs.json", document);
}

pub async fn show(auth: Auth<User>) -> laravel::Result<Page> {
    authorize(&auth).await?;

    Ok(inertia::render("api/Docs", props! {}))
}

pub async fn document(auth: Auth<User>) -> laravel::Result<Json<OpenApi>> {
    authorize(&auth).await?;

    Ok(Json(specification()))
}

pub fn specification() -> OpenApi {
    openapi::document(&laravel::config().app.name, modules::api_docs(&toggles()))
}

/// En local la abre cualquiera, también sin sesión: es quien la está escribiendo.
async fn authorize(auth: &Auth<User>) -> laravel::Result<()> {
    if laravel::config().app.env.is_local() {
        return Ok(());
    }

    if auth.user().await?.is_none() {
        laravel::abort!(403);
    }

    auth.authorize(OperationsPolicy::view_api_docs, ()).await
}

/// Escribe la especificación OpenAPI en un archivo, para generar clientes.
#[command("api:docs")]
async fn export(
    /// El archivo de destino.
    #[arg(long, default_value = "storage/app/openapi.json")]
    path: PathBuf,
    console: &mut Console,
) -> laravel::Result<()> {
    if let Some(directory) = path.parent() {
        tokio::fs::create_dir_all(directory).await?;
    }

    tokio::fs::write(&path, serde_json::to_string_pretty(&specification())?).await?;
    console.success(format!("Especificación escrita en {}.", path.display()));

    Ok(())
}
