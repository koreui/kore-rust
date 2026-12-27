use laravel::config::Section;
use laravel::errors::Status;
use laravel::http::{Next, Request, Response, middleware};
use laravel::lang;

use crate::config::features::{Feature, InstallationFeatures};

/// La licencia de la instalación no incluye el módulo.
#[derive(Debug, thiserror::Error, Status)]
#[error("{0}")]
#[status(403)]
pub struct FeatureUnavailable(pub String);

/// Cierra una ruta que la licencia no incluye. No sustituye al permiso: dice si el módulo está en
/// esta instalación, no si el usuario puede usarlo.
#[middleware]
pub async fn require_feature(
    features: Section<InstallationFeatures>,
    request: Request,
    next: Next,
    feature: Feature,
) -> laravel::Result<Response> {
    if !features.enabled(feature) {
        return Err(FeatureUnavailable(lang::get!("Este módulo no está disponible en esta instalación.")).into());
    }

    Ok(next.run(request).await)
}
