use laravel::http::middleware::Throttle;
use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel::storage;

use crate::config::files::files;
use crate::models::Media;

/// Formatos que ejecutan scripts si el navegador los abre en este origen.
const ACTIVE_TYPES: [&str; 5] = [
    "text/html",
    "application/xhtml+xml",
    "image/svg+xml",
    "text/xml",
    "application/xml",
];

/// No pide sesión: la firma es la autorización, y quien emitió la URL ya pasó por la policy.
pub async fn show(Params(id): Params<u64>) -> laravel::Result<Response> {
    let file = Media::find_or_fail(id).await?;
    let path = file.path();
    let mime_type = file.mime_type.as_deref().unwrap_or("application/octet-stream");
    let minutes = files().url_ttl_minutes;
    let disk = storage::disk(&file.disk)?;

    laravel::abort_unless(disk.exists(&path).await?, 404)?;

    let response = if ACTIVE_TYPES.contains(&mime_type) {
        disk.download(&path)?
    } else {
        disk.response(&path)?
    }
    .name(&file.file_name)
    .content_type(mime_type);

    // Un disco remoto entrega el fichero él mismo...
    if disk.path(&path)?.is_none() {
        let url = response.temporary_url(i64::from(minutes).minutes()).await?;

        return Ok(Redirect::to(url).into_response());
    }

    Ok(response.with_header("cache-control", format!("private, max-age={}", minutes * 60)))
}

/// Por IP aunque haya sesión: lo que se limita es la URL filtrada, no a la persona.
#[middleware]
pub async fn throttle_by_ip(request: Request, next: Next) -> laravel::Result<Response> {
    Throttle::per_minute(files().throttle)
        .bucket("files")
        .by(request.ip().to_string())
        .handle(request, next)
        .await
}
