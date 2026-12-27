use std::time::Instant;

use laravel::db::Builder;
use laravel::http::middleware::{CacheHeaders, Throttle};
use laravel::http::{Next, middleware};
use laravel::model::Model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::ToSpan;
use serde::Serialize;
use utoipa::{IntoParams, ToSchema};

use crate::config::api::Api;
use crate::core::audit;

/// Sobre de éxito: `{ "data", "meta"? }`.
#[derive(Serialize, ToSchema)]
pub struct Data<T, M = CursorMeta> {
    pub data: T,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<M>,
}

#[derive(Serialize, ToSchema)]
pub struct CursorMeta {
    pub next_cursor: Option<String>,
    pub prev_cursor: Option<String>,
    pub per_page: u32,
}

impl<T> Data<T> {
    pub const fn new(data: T) -> Self {
        Self { data, meta: None }
    }
}

/// Un enum en la API: `{ "value", "label" }`.
#[derive(Serialize, ToSchema)]
pub struct Labeled<T> {
    pub value: T,
    pub label: String,
}

/// Segundos y desfase explícito, como en kore: `2026-12-27T10:00:00+00:00`.
pub fn iso8601(at: Timestamp) -> String {
    at.strftime("%Y-%m-%dT%H:%M:%S%:z").to_string()
}

#[laravel::query]
#[derive(IntoParams)]
#[into_params(parameter_in = Query)]
pub struct PerPage {
    /// Elementos por página, hasta el máximo del contrato.
    pub per_page: Option<u32>,
}

/// Página por cursor con `?per_page=` acotado al máximo del contrato.
pub async fn cursor_page<M, R>(
    query: Builder<M>,
    per_page: &PerPage,
    resource: impl Fn(M) -> R,
) -> laravel::Result<Data<Vec<R>>>
where
    M: Model,
{
    let config = laravel::config().section::<Api>().clone();
    let per_page = per_page
        .per_page
        .unwrap_or(config.per_page)
        .clamp(1, config.per_page_max);
    let page = query.cursor_paginate(per_page.into()).await?;

    let meta = CursorMeta {
        next_cursor: page.next_cursor(),
        prev_cursor: page.previous_cursor(),
        per_page,
    };

    Ok(Data {
        data: page.into_items().into_iter().map(resource).collect(),
        meta: Some(meta),
    })
}

/// Límite por IP de los endpoints que reciben credenciales.
pub fn throttle_auth(config: &Api) -> Throttle {
    Throttle::per_minute(config.auth_rate_limit).bucket("api-auth")
}

pub fn throttle_uploads(config: &Api) -> Throttle {
    Throttle::per_minute(config.uploads_rate_limit).bucket("api-uploads")
}

/// Deja que el cliente guarde la respuesta y la revalide por `ETag` (`304` sin cuerpo). Sólo toca
/// los `GET` con éxito.
pub fn cacheable(seconds: i64) -> CacheHeaders {
    CacheHeaders::new().private().max_age(seconds.seconds()).etag()
}

/// Una línea por petición de la API, en el target `api`.
#[middleware]
pub async fn audit_log(request: Request, next: Next) -> Response {
    let started = Instant::now();
    let method = request.method().to_string();
    let path = request.path().to_owned();
    let ip = request.ip().to_string();
    let route = request.current_route().map(|route| route.uri().to_owned());

    let response = next.run(request).await;

    tracing::info!(
        target: "api",
        method,
        path,
        route,
        user_id = audit::causer_id(),
        ip,
        status = response.status().as_u16(),
        duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
        "api.request",
    );

    response
}
