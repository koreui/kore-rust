use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::results;
use crate::config::health::Health;
use crate::core::operations::OperationsPolicy;
use crate::models::{HealthCheckResult, User};

#[laravel::query]
pub struct Freshness {
    /// Con cualquier valor, repite las comprobaciones en vez de leer las últimas.
    fresh: Option<String>,
}

impl Freshness {
    async fn results(&self) -> laravel::Result<Vec<HealthCheckResult>> {
        if self.fresh.is_some() {
            results::refresh().await
        } else {
            results::latest().await
        }
    }
}

pub async fn show(auth: Auth<User>, freshness: Query<Freshness>) -> laravel::Result<Page> {
    auth.authorize(OperationsPolicy::view_health, ()).await?;

    let results = freshness.results().await?;

    Ok(inertia::render(
        "health/Show",
        props! {
            finished_at => results.last().map(|result| result.ended_at),
            results => results,
        },
    ))
}

/// Responde 200 aunque algo falle: quien decide es el `status` de cada comprobación. Un monitor que
/// recibe otro código sabe que lo caído es la aplicación.
pub async fn json(freshness: Query<Freshness>, request: Request) -> laravel::Result<Json<Value>> {
    if !authorized(request.header("x-secret-token")) {
        laravel::abort!(403);
    }

    let results = freshness.results().await?;

    Ok(Json(json!({
        "finishedAt": results.last().map(|result| result.ended_at.as_second()),
        "checkResults": results.iter().map(|result| json!({
            "name": result.check_name,
            "label": result.check_label,
            "notificationMessage": result.notification_message,
            "shortSummary": result.short_summary,
            "status": result.status,
            "meta": result.meta,
        })).collect::<Vec<_>>(),
    })))
}

/// Se comparan los hashes para que el tiempo de respuesta no diga cuántos caracteres coinciden.
fn authorized(given: Option<&str>) -> bool {
    let config = laravel::config();
    let expected = config.section::<Health>().secret_token.as_deref();

    match (expected, given) {
        (Some(expected), Some(given)) if !expected.is_empty() => Sha256::digest(expected) == Sha256::digest(given),
        _ => false,
    }
}
