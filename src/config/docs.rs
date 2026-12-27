use laravel::config::Section;

/// Si el visor existe lo decide `Toggles::docs`.
#[derive(Debug, Clone, Section)]
pub struct Docs {
    /// El repositorio en GitHub, sin barra final. Los enlaces a archivos de fuera de `docs/` apuntan
    /// ahí; sin él, quedan como texto.
    #[env("DOCS_REPOSITORY_URL")]
    pub repository_url: Option<String>,
}
