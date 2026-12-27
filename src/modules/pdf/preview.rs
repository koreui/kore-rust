use laravel::container::Inject;
use laravel::lang;
use laravel::prelude::*;
use laravel::view::View;
use serde_json::{Value, json};

use super::brand::organization;
use super::renderer::{configured_format, sheet_view};
use crate::config::pdf::pdf;
use crate::core::access::Role;
use crate::core::contracts::pdf::{PdfOptions, PdfRenderer};
use crate::models::User;

const SAMPLE: &str = "pdf.examples.sample";

#[laravel::query]
pub struct Copy {
    #[serde(default)]
    pub watermark: bool,
}

pub async fn show(user: Authenticated<User>, Query(copy): Query<Copy>) -> laravel::Result<View> {
    authorize(&user)?;

    sheet_view(SAMPLE, sample().await?, &options(&copy), true).await
}

pub async fn download(
    user: Authenticated<User>,
    Query(copy): Query<Copy>,
    renderer: Inject<dyn PdfRenderer>,
) -> laravel::Result<Response> {
    authorize(&user)?;

    let document = renderer.render_view(SAMPLE, sample().await?, options(&copy)).await?;

    Ok(document.contents.into_response().with_headers([
        ("content-type", "application/pdf".to_owned()),
        (
            "content-disposition",
            format!("inline; filename=\"{}\"", document.filename),
        ),
    ]))
}

/// Es una herramienta de quien maqueta los documentos, no una pantalla de la aplicación: por eso
/// va por rol y no añade un permiso al catálogo.
fn authorize(user: &User) -> laravel::Result<()> {
    laravel::abort_unless(matches!(user.role, Role::Superadmin | Role::Admin), 403)
}

fn options(copy: &Copy) -> PdfOptions {
    PdfOptions {
        filename: "ferrum-pdf-ejemplo.pdf".to_owned(),
        document_code: Some("FERRUM-PDF-001".to_owned()),
        watermark: copy.watermark,
        ..PdfOptions::default()
    }
}

async fn sample() -> laravel::Result<Value> {
    Ok(json!({
        "title": lang::get!("Documento de ejemplo"),
        "fields": [
            [lang::get!("Folio"), "FERRUM-2026-000123"],
            [lang::get!("Fecha"), laravel::now().strftime("%Y-%m-%d").to_string()],
            [lang::get!("Emitido por"), organization().await?.display_name()],
            [lang::get!("Formato"), configured_format(&pdf())],
        ],
        "rows": [
            { "concept": lang::get!("Licencia anual"), "quantity": "1", "amount": "12,000.00" },
            { "concept": lang::get!("Horas de soporte"), "quantity": "24", "amount": "18,000.00" },
            { "concept": lang::get!("Puesta en marcha"), "quantity": "1", "amount": "30,000.00" },
        ],
    }))
}
