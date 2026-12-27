use std::path::{Component, Path};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde::Serialize;

use crate::config::pdf::Pdf;
use crate::core::contracts::pdf::PdfOptions;
use crate::core::contracts::settings::{Organization, Settings};

/// Lo que se repite en cada hoja: logos, pie, código del documento y marca de agua.
#[derive(Debug, Serialize)]
pub struct Brand {
    pub logo: Option<String>,
    pub secondary_logo: Option<String>,
    pub footer_lines: Vec<String>,
    pub document_code: Option<String>,
    pub watermark: Option<String>,
}

impl Brand {
    pub async fn new(config: &Pdf, organization: &Organization, options: &PdfOptions) -> laravel::Result<Self> {
        let logo = filled(config.logo.as_deref()).or(organization.logo_path.as_deref());

        Ok(Self {
            logo: embedded(logo).await?,
            secondary_logo: embedded(filled(config.secondary_logo.as_deref())).await?,
            footer_lines: footer_lines(config, organization),
            document_code: options.document_code.as_deref().map(css_string),
            watermark: filled(config.watermark.as_deref())
                .filter(|_| options.watermark)
                .map(str::to_owned),
        })
    }
}

/// Sin el módulo de ajustes la organización es la de fábrica.
pub async fn organization() -> laravel::Result<Organization> {
    let settings = match laravel::resolve::<dyn Settings>().await {
        Ok(settings) => settings.all().await?,
        Err(error) => {
            tracing::debug!(%error, "sin módulo de ajustes: se usa la organización por defecto");

            Default::default()
        }
    };

    Ok(Organization::from_settings(&settings))
}

fn filled(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}

fn footer_lines(config: &Pdf, organization: &Organization) -> Vec<String> {
    if let Some(lines) = &config.footer_lines {
        return lines
            .split('|')
            .filter_map(|line| filled(Some(line)))
            .map(str::to_owned)
            .collect();
    }

    [
        vec![&organization.legal_name, &organization.tax_id],
        vec![&organization.address, &organization.email, &organization.phone],
    ]
    .into_iter()
    .map(|parts| parts.into_iter().flatten().cloned().collect::<Vec<_>>().join(" · "))
    .filter(|line| !line.is_empty())
    .collect()
}

/// Gotenberg corre en otra máquina y no alcanza `public/`: la imagen viaja dentro de la hoja.
/// Si el archivo no existe, la hoja sale sin logo en vez de con una imagen rota.
async fn embedded(relative: Option<&str>) -> laravel::Result<Option<String>> {
    let Some(relative) = relative.map(|path| path.trim_matches('/')) else {
        return Ok(None);
    };

    // La ruta puede venir de los ajustes: no debe poder salir de `public/`...
    if relative.is_empty()
        || !Path::new(relative)
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
    {
        return Ok(None);
    }

    let path = laravel::config().app.public_path(relative);

    if !tokio::fs::metadata(&path).await.is_ok_and(|file| file.is_file()) {
        return Ok(None);
    }

    let contents = tokio::fs::read(&path).await?;

    Ok(Some(format!(
        "data:{};base64,{}",
        mime_type(relative),
        STANDARD.encode(contents)
    )))
}

fn mime_type(path: &str) -> &'static str {
    let extension = Path::new(path)
        .extension()
        .map(|extension| extension.to_string_lossy().to_lowercase());

    match extension.as_deref() {
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("svg") => "image/svg+xml",
        Some("webp") => "image/webp",
        Some("gif") => "image/gif",
        Some("avif") => "image/avif",
        _ => "application/octet-stream",
    }
}

/// El código se imprime con `content: "…"`, donde el escape de HTML no sirve.
fn css_string(value: &str) -> String {
    value
        .chars()
        .map(|character| match character {
            '"' | '\\' | '<' | '>' | '&' => format!("\\{:x} ", u32::from(character)),
            character if character.is_control() => " ".to_owned(),
            character => character.to_string(),
        })
        .collect()
}
