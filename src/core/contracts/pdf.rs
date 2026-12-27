use async_trait::async_trait;
use serde::Serialize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PaperFormat {
    #[default]
    A4,
    Letter,
    Legal,
}

impl PaperFormat {
    /// Ancho y alto en vertical, en milímetros.
    pub const fn size(self) -> (f64, f64) {
        match self {
            Self::A4 => (210.0, 297.0),
            Self::Letter => (215.9, 279.4),
            Self::Legal => (215.9, 355.6),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct PdfOptions {
    pub filename: String,
    pub format: Option<PaperFormat>,
    pub landscape: bool,
    /// Arriba, derecha, abajo, izquierda, en milímetros.
    pub margins: Option<[f64; 4]>,
    /// Código de control que se imprime en cada hoja: es del documento, no de la aplicación.
    pub document_code: Option<String>,
    /// Si esta copia va sellada con la marca de agua configurada.
    pub watermark: bool,
}

#[derive(Clone, Debug)]
pub struct PdfDocument {
    pub filename: String,
    pub contents: Vec<u8>,
}

#[async_trait]
pub trait PdfRenderer: Send + Sync {
    async fn render_view(
        &self,
        view: &str,
        data: serde_json::Value,
        options: PdfOptions,
    ) -> laravel::Result<PdfDocument>;
}
