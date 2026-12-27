use laravel::inertia::{self, Page, props};

use crate::config::docs::Docs;
use crate::config::toggles::toggles;

/// La portada pública. Está en el núcleo porque la registran las rutas y, con inquilinos, el módulo
/// Tenancy en los dominios centrales.
pub async fn show() -> Page {
    let docs_url = if toggles().docs {
        Some("/docs".to_owned())
    } else {
        laravel::config()
            .section::<Docs>()
            .repository_url
            .as_ref()
            .filter(|url| !url.is_empty())
            .map(|url| format!("{}/tree/main/docs", url.trim_end_matches('/')))
    };

    inertia::render("Welcome", props! { docs_url })
}
