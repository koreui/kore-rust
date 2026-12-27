use async_trait::async_trait;
use laravel::http::client::{self, Attachment};
use laravel::lang;
use laravel::view::View;
use serde_json::{Value, json};

use super::brand::{Brand, organization};
use crate::config::pdf::{Pdf, pdf};
use crate::core::contracts::pdf::{PaperFormat, PdfDocument, PdfOptions, PdfRenderer};

const MILLIMETRES_PER_INCH: f64 = 25.4;

pub struct GotenbergRenderer;

#[async_trait]
impl PdfRenderer for GotenbergRenderer {
    async fn render_view(&self, view: &str, data: Value, options: PdfOptions) -> laravel::Result<PdfDocument> {
        let config = pdf();
        let sheet = Sheet::new(&config, &options);
        let html = sheet_view(view, data, &options, false).await?.render()?.into_string();

        let inches = |millimetres: f64| format!("{:.4}", millimetres / MILLIMETRES_PER_INCH);
        let [top, right, bottom, left] = sheet.margins.map(inches);
        let (width, height) = sheet.format.size();

        let mut request = client::post(format!(
            "{}/forms/chromium/convert/html",
            config.gotenberg_url.trim_end_matches('/')
        ))
        .attach("files", Attachment::from_data(html, "index.html"))
        .form([
            ("paperWidth", inches(width)),
            ("paperHeight", inches(height)),
            ("marginTop", top),
            ("marginRight", right),
            ("marginBottom", bottom),
            ("marginLeft", left),
            ("landscape", options.landscape.to_string()),
            ("printBackground", true.to_string()),
        ]);

        if let (Some(username), Some(password)) = (&config.gotenberg_username, &config.gotenberg_password) {
            request = request.basic_auth(username, password);
        }

        let response = request.ensure_successful().await?;

        Ok(PdfDocument {
            filename: with_extension(options.filename),
            contents: response.bytes().to_vec(),
        })
    }
}

/// La hoja con su marca. La vista previa y el PDF salen de la misma: sólo cambia `paged`, que
/// pinta el fondo gris y el papel en el navegador.
pub async fn sheet_view(view: &str, data: Value, options: &PdfOptions, paged: bool) -> laravel::Result<View> {
    let config = pdf();
    let sheet = Sheet::new(&config, options);
    let brand = Brand::new(&config, &organization().await?, options).await?;
    let (width, height) = sheet.format.size();
    let (width, height) = if options.landscape {
        (height, width)
    } else {
        (width, height)
    };

    let mut context = json!({ "title": laravel::config().app.name });

    if let (Some(context), Value::Object(data)) = (context.as_object_mut(), data) {
        context.extend(data);
        context.insert("brand".to_owned(), json!(brand));
        context.insert("locale".to_owned(), json!(lang::locale().replace('_', "-")));
        context.insert("paged".to_owned(), json!(paged));
        context.insert(
            "page".to_owned(),
            json!({ "width": width, "height": height, "margins": sheet.margins }),
        );
    }

    Ok(laravel::view::view(view, context))
}

/// El papel ya resuelto: lo que pide el documento o, si no opina, lo configurado.
struct Sheet {
    format: PaperFormat,
    margins: [f64; 4],
}

impl Sheet {
    fn new(config: &Pdf, options: &PdfOptions) -> Self {
        Self {
            format: options.format.unwrap_or_else(|| configured_format(config)),
            margins: options.margins.unwrap_or([
                config.margin_top,
                config.margin_right,
                config.margin_bottom,
                config.margin_left,
            ]),
        }
    }
}

/// Una errata en el `.env` no debe impedir que se generen documentos.
pub fn configured_format(config: &Pdf) -> PaperFormat {
    match config.format.trim().to_lowercase().as_str() {
        "letter" => PaperFormat::Letter,
        "legal" => PaperFormat::Legal,
        _ => PaperFormat::A4,
    }
}

fn with_extension(filename: String) -> String {
    if filename.to_lowercase().ends_with(".pdf") {
        filename
    } else {
        format!("{filename}.pdf")
    }
}
