use ferrum_health::CheckResult;
use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::core::operations::OperationsPolicy;
use crate::models::User;

#[laravel::query]
pub struct Freshness {
    /// Con cualquier valor, repite las comprobaciones en vez de leer las últimas.
    fresh: Option<String>,
}

pub async fn show(auth: Auth<User>, freshness: Query<Freshness>) -> laravel::Result<Page> {
    auth.authorize(OperationsPolicy::view_health, ()).await?;

    let results = if freshness.fresh.is_some() {
        refresh().await?
    } else {
        ferrum_health::latest().await?
    };

    Ok(inertia::render(
        "health/Show",
        props! {
            finished_at => results.last().map(|result| result.ended_at),
            results => results,
        },
    ))
}

/// Se enseñan aunque no se hayan podido guardar.
async fn refresh() -> laravel::Result<Vec<CheckResult>> {
    let report = ferrum_health::refresh().await?;

    if let Some(error) = report.not_stored {
        laravel::report(error);
    }

    Ok(report.results)
}
