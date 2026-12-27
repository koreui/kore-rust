use laravel::config::Section;

/// La marca y el papel de los documentos. Quien enciende el módulo es `PDF_ENABLED` (`toggles.rs`).
#[derive(Debug, Clone, Section)]
pub struct Pdf {
    #[env("GOTENBERG_URL", default = "http://127.0.0.1:3000")]
    pub gotenberg_url: String,
    #[env("GOTENBERG_USERNAME")]
    pub gotenberg_username: Option<String>,
    #[env("GOTENBERG_PASSWORD")]
    pub gotenberg_password: Option<String>,
    /// Ruta relativa a `public/`. Sin ella se usa el logotipo de la organización.
    #[env("PDF_LOGO")]
    pub logo: Option<String>,
    #[env("PDF_SECONDARY_LOGO")]
    pub secondary_logo: Option<String>,
    /// Líneas del pie separadas por `|`. Sin ellas se usan los datos de la organización.
    #[env("PDF_FOOTER_LINES")]
    pub footer_lines: Option<String>,
    /// El texto disponible: cada documento decide si va sellado.
    #[env("PDF_WATERMARK")]
    pub watermark: Option<String>,
    /// `a4`, `letter` o `legal`; cualquier otra cosa vale `a4`.
    #[env("PDF_FORMAT", default = "a4")]
    pub format: String,
    #[env("PDF_MARGIN_TOP", default = 18.0)]
    pub margin_top: f64,
    #[env("PDF_MARGIN_RIGHT", default = 16.0)]
    pub margin_right: f64,
    /// El más ancho: aquí van el pie, el código y la numeración.
    #[env("PDF_MARGIN_BOTTOM", default = 26.0)]
    pub margin_bottom: f64,
    #[env("PDF_MARGIN_LEFT", default = 16.0)]
    pub margin_left: f64,
}

pub fn pdf() -> Pdf {
    laravel::config().section::<Pdf>().clone()
}
