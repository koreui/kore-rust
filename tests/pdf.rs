#![allow(clippy::unwrap_used)]

use std::collections::BTreeMap;
use std::sync::Arc;

use app::core::access::Role;
use app::core::contracts::pdf::{PaperFormat, PdfOptions, PdfRenderer};
use app::core::contracts::settings::Settings;
use app::models::User;
use async_trait::async_trait;
use laravel::http::client;
use laravel::testing::prelude::*;
use serde_json::Value;

const GOTENBERG: &str = "http://gotenberg.test:3000";
const CONVERT: &str = "http://gotenberg.test:3000/forms/chromium/convert/html";

fn configure(envs: &[(&'static str, &'static str)]) -> Application {
    app::testing::configure()
        .with_envs([("PDF_ENABLED", "true"), ("GOTENBERG_URL", GOTENBERG)])
        .with_envs(envs.iter().copied())
        .create()
}

fn pdf_on() -> Application {
    configure(&[])
}

fn branded() -> Application {
    configure(&[
        ("PDF_LOGO", "/robots.txt"),
        ("PDF_SECONDARY_LOGO", "images/no-desplegado.png"),
        ("PDF_FOOTER_LINES", "  Razón Social S.A. de C.V.  || |RFC XAXX010101000"),
        ("PDF_WATERMARK", "COPIA NO CONTROLADA"),
        ("GOTENBERG_USERNAME", "kore-rust"),
        ("GOTENBERG_PASSWORD", "secreto"),
    ])
}

fn on_letter_paper() -> Application {
    configure(&[
        ("PDF_FORMAT", "letter"),
        ("PDF_MARGIN_TOP", "25.4"),
        ("PDF_WATERMARK", "   "),
    ])
}

fn with_a_typo() -> Application {
    configure(&[("PDF_FORMAT", "A-4")])
}

fn in_english() -> Application {
    configure(&[("APP_LOCALE", "en")])
}

struct FakeSettings(BTreeMap<String, Value>);

#[async_trait]
impl Settings for FakeSettings {
    async fn get(&self, key: &str) -> laravel::Result<Value> {
        Ok(self.0.get(key).cloned().unwrap_or_default())
    }

    async fn set(&self, _key: &str, _value: Value, _changed_by: u64) -> laravel::Result<()> {
        Ok(())
    }

    async fn all(&self) -> laravel::Result<BTreeMap<String, Value>> {
        Ok(self.0.clone())
    }

    async fn forget(&self, _key: &str, _changed_by: u64) -> laravel::Result<()> {
        Ok(())
    }
}

async fn admin() -> User {
    User::factory().role(Role::Admin).create().await.unwrap()
}

async fn render(options: PdfOptions) -> laravel::Result<app::core::contracts::pdf::PdfDocument> {
    laravel::resolve::<dyn PdfRenderer>()
        .await?
        .render_view("pdf.base", json!({ "title": "Factura" }), options)
        .await
}

/// La hoja que recibiría Gotenberg.
fn sheet(request: &client::Request) -> String {
    assert!(request.has_file("files", "index.html"));

    String::from_utf8_lossy(request.files()[0].contents()).into_owned()
}

#[laravel::test(app = pdf_on)]
async fn the_preview_is_for_administrators(app: Application) -> laravel::Result<()> {
    let _http = client::fake();
    let user = User::factory().create().await?;
    let superadmin = User::factory().role(Role::Superadmin).create().await?;

    for path in ["/pdf/preview", "/pdf/preview/download"] {
        app.get(path).await.assert_redirect_to("/login");
        app.get(path).acting_as(&user).await.assert_forbidden();
        app.get(path).acting_as(&admin().await).await.assert_ok();
        app.get(path).acting_as(&superadmin).await.assert_ok();
    }

    Ok(())
}

#[laravel::test(app = pdf_on)]
async fn the_preview_shows_the_sample_sheet(app: Application) {
    app.get("/pdf/preview")
        .acting_as(&admin().await)
        .await
        .assert_ok()
        .assert_see("Documento de ejemplo")
        .assert_see("Conceptos")
        .assert_see("KORE-PDF-001")
        .assert_see("class=\"hoja\"")
        .assert_dont_see("class=\"pie\"")
        .assert_dont_see("<img");
}

#[laravel::test(app = in_english)]
async fn the_sheet_follows_the_language(app: Application) {
    app.get("/pdf/preview")
        .acting_as(&admin().await)
        .await
        .assert_see("<html lang=\"en\">")
        .assert_see("Sample document")
        .assert_see("Line items");
}

#[laravel::test(app = branded)]
async fn the_brand_is_embedded_and_the_watermark_is_opt_in(app: Application) {
    let admin = admin().await;

    app.get("/pdf/preview")
        .acting_as(&admin)
        .await
        .assert_see("src=\"data:application/octet-stream;base64,")
        .assert_dont_see("robots.txt")
        .assert_dont_see("no-desplegado")
        .assert_see("<span class=\"pie__linea\">Razón Social S.A. de C.V.</span>")
        .assert_see("<span class=\"pie__linea\">RFC XAXX010101000</span>")
        .assert_dont_see("<span class=\"pie__linea\"></span>")
        .assert_dont_see("COPIA NO CONTROLADA");

    app.get("/pdf/preview?watermark=1")
        .acting_as(&admin)
        .await
        .assert_see("COPIA NO CONTROLADA");
}

#[laravel::test(app = pdf_on)]
async fn the_organization_signs_the_documents(app: Application) {
    let settings = BTreeMap::from([
        ("organization.legal_name".to_owned(), json!("Acme & Hijos S.A.")),
        ("organization.tax_id".to_owned(), json!("XAXX010101000")),
        ("organization.email".to_owned(), json!("hola@acme.mx")),
        ("organization.logo_path".to_owned(), json!("../.env.example")),
    ]);
    app.swap_as(Arc::new(FakeSettings(settings)) as Arc<dyn Settings>);

    app.get("/pdf/preview")
        .acting_as(&admin().await)
        .await
        .assert_see("Acme &amp; Hijos S.A. · XAXX010101000")
        .assert_see("hola@acme.mx")
        .assert_dont_see("<img");
}

#[laravel::test(app = branded)]
async fn the_download_converts_the_same_sheet(app: Application) {
    let http = client::fake().with(CONVERT, "%PDF-1.7 de mentira");

    let response = app.get("/pdf/preview/download").acting_as(&admin().await).await;

    response
        .assert_ok()
        .assert_header("content-type", "application/pdf")
        .assert_header("content-disposition", "inline; filename=\"kore-rust-pdf-ejemplo.pdf\"");
    assert_eq!(response.bytes().as_ref(), b"%PDF-1.7 de mentira");

    http.assert_sent_count(1);
    http.assert_sent(|request| {
        let sheet = sheet(request);

        request.url() == CONVERT
            && request
                .header("authorization")
                .is_some_and(|value| value.starts_with("Basic "))
            && sheet.contains("Documento de ejemplo")
            && !sheet.contains("class=\"hoja\"")
    });
}

#[laravel::test(app = on_letter_paper)]
async fn documents_use_the_configured_paper(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with(CONVERT, "%PDF");
    let document = render(PdfOptions {
        filename: "factura-001".to_owned(),
        document_code: Some("FO-\"500\"</style>".to_owned()),
        watermark: true,
        ..PdfOptions::default()
    })
    .await?;

    assert_eq!(document.filename, "factura-001.pdf");
    assert_eq!(document.contents, b"%PDF");

    http.assert_sent(|request| {
        let data = request.data();
        let sheet = sheet(request);

        data["paperWidth"] == "8.5000"
            && data["paperHeight"] == "11.0000"
            && data["marginTop"] == "1.0000"
            && data["marginBottom"] == "1.0236"
            && data["landscape"] == "false"
            && data["printBackground"] == "true"
            && sheet.contains("size: 215.9mm 279.4mm;")
            && sheet.contains("content: \"FO-\\22 500\\22 \\3c /style\\3e \";")
            && !sheet.contains("class=\"marca-agua\"")
    });

    Ok(())
}

#[laravel::test(app = pdf_on)]
async fn a_document_can_choose_its_paper(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with(CONVERT, "%PDF");

    render(PdfOptions {
        filename: "anexo.pdf".to_owned(),
        format: Some(PaperFormat::Legal),
        landscape: true,
        margins: Some([25.4; 4]),
        ..PdfOptions::default()
    })
    .await?;

    http.assert_sent(|request| {
        let data = request.data();

        data["paperWidth"] == "8.5000"
            && data["paperHeight"] == "14.0000"
            && data["landscape"] == "true"
            && data["marginLeft"] == "1.0000"
            && sheet(request).contains("size: 355.6mm 215.9mm;")
    });

    Ok(())
}

#[laravel::test(app = with_a_typo)]
async fn an_unknown_paper_falls_back_to_a4(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with(CONVERT, "%PDF");

    render(PdfOptions::default()).await?;

    http.assert_sent(|request| request.data()["paperHeight"] == "11.6929");

    Ok(())
}

#[laravel::test(app = pdf_on)]
async fn a_failed_conversion_is_an_error(_app: Application) {
    let _http = client::fake().with(CONVERT, 503);

    assert!(render(PdfOptions::default()).await.is_err());
}

#[laravel::test]
async fn nothing_works_with_the_module_off(app: Application) {
    let admin = admin().await;

    app.get("/pdf/preview").acting_as(&admin).await.assert_not_found();
    app.get("/pdf/preview/download")
        .acting_as(&admin)
        .await
        .assert_not_found();
    assert!(laravel::resolve::<dyn PdfRenderer>().await.is_err());
}
