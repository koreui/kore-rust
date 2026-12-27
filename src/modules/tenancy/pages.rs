use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::core::tenancy::tenant;

pub async fn home() -> laravel::Result<Page> {
    let tenant = tenant().await?.or_abort(404)?;

    Ok(inertia::render(
        "tenancy/Home",
        props! { tenant => json!({ "id": tenant.id, "name": tenant.name }) },
    ))
}
