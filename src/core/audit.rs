//! Auditoría de modelos en `activity_log`. Para auditar otro, implementa [`Audited`] y llama a
//! estas funciones desde sus listeners de `Created`, `Updated` y `Deleted`.

use laravel::context;
use laravel::db::Value as Column;
use laravel::http::{Next, middleware};
use laravel::model::{Changes, Model, create};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::models::{Activity, User};

const CAUSER: &str = "audit.causer_id";

pub trait Audited: Model + Serialize {
    const SUBJECT: &'static str;
    /// Las únicas columnas que se guardan. Nada de secretos, y sólo valores simples: de una
    /// columna JSON no se conserva el valor anterior.
    const LOGGED: &'static [&'static str];

    fn subject_id(&self) -> u64;
}

/// Recuerda quién hace la petición. El contexto viaja también a los trabajos que encole.
#[middleware]
pub async fn remember_causer(request: Request, next: Next) -> laravel::Result<Response> {
    if let Some(user) = request.user::<User>().await? {
        context::add_hidden(CAUSER, user.id);
    }

    Ok(next.run(request).await)
}

/// `None` sin sesión ni token.
pub fn causer_id() -> Option<u64> {
    context::get_hidden(CAUSER)
}

pub async fn created<M: Audited>(model: &M) -> laravel::Result<()> {
    record(model, "created", json!({ "attributes": logged(model)? })).await
}

pub async fn updated<M: Audited>(model: &M, changes: &Changes<M>) -> laravel::Result<()> {
    let mut attributes = logged(model)?;
    attributes.retain(|column, _| changes.columns().any(|changed| changed == column));

    if attributes.is_empty() {
        return Ok(());
    }

    let old: Map<_, _> = changes
        .iter()
        .filter(|change| attributes.contains_key(change.column))
        .map(|change| (change.column.to_owned(), simple(&change.old)))
        .collect();

    record(model, "updated", json!({ "attributes": attributes, "old": old })).await
}

pub async fn deleted<M: Audited>(model: &M) -> laravel::Result<()> {
    record(model, "deleted", json!({ "old": logged(model)? })).await
}

fn logged<M: Audited>(model: &M) -> laravel::Result<Map<String, Value>> {
    let Value::Object(mut attributes) = serde_json::to_value(model)? else {
        return Ok(Map::new());
    };
    attributes.retain(|column, _| M::LOGGED.contains(&column.as_str()));

    Ok(attributes)
}

fn simple(value: &Column<'_>) -> Value {
    match value {
        Column::Boolean(value) => json!(value),
        Column::SmallInteger(value) => json!(value),
        Column::Integer(value) => json!(value),
        Column::BigInteger(value) => json!(value),
        Column::UnsignedInteger(value) => json!(value),
        Column::Double(value) => json!(value),
        Column::Text(value) => json!(value),
        Column::Date(value) => json!(value),
        Column::Timestamp(value) => json!(value),
        Column::Uuid(value) => json!(value),
        _ => Value::Null,
    }
}

async fn record<M: Audited>(model: &M, event: &str, changes: Value) -> laravel::Result<()> {
    let causer = causer_id();

    create!(Activity {
        log_name: "default",
        description: event,
        event,
        subject_type: M::SUBJECT,
        subject_id: model.subject_id(),
        causer_type: causer.map(|_| "User"),
        causer_id: causer,
        attribute_changes: changes,
    })
    .await?;

    Ok(())
}
