use std::path::{Path, PathBuf};

use laravel::prelude::*;
use serde::Serialize;
use tokio::fs;

use super::markdown;

/// El documento que se sirve en `/docs`.
pub const INDEX: &str = "README";

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Entry {
    pub path: String,
    pub title: String,
}

fn root() -> PathBuf {
    laravel::config().app.base_path.join("docs")
}

/// El Markdown de `docs/{path}.md`. Todo lo que no se puede servir es un 404.
pub async fn read(path: &str) -> laravel::Result<String> {
    let file = locate(&root(), path).await.or_abort(404)?;

    Ok(fs::read_to_string(file).await?)
}

/// Dos comprobaciones a propósito: sin puntos en la ruta no hay `..` ni extensiones, y la ruta ya
/// resuelta tiene que seguir dentro de `docs/`, para que un enlace simbólico tampoco la saque.
async fn locate(root: &Path, path: &str) -> Option<PathBuf> {
    let allowed = |character: char| character.is_ascii_alphanumeric() || matches!(character, '_' | '-' | '/');

    if path.starts_with('/') || !path.chars().all(allowed) {
        return None;
    }

    let root = fs::canonicalize(root).await.ok()?;
    let file = fs::canonicalize(root.join(format!("{path}.md"))).await.ok()?;

    (file.starts_with(&root) && file.is_file()).then_some(file)
}

/// Todos los documentos menos el índice, ordenados por ruta.
pub async fn entries() -> laravel::Result<Vec<Entry>> {
    let root = root();
    let mut pending = vec![root.clone()];
    let mut entries = Vec::new();

    while let Some(directory) = pending.pop() {
        let Ok(mut files) = fs::read_dir(&directory).await else {
            continue;
        };

        while let Some(file) = files.next_entry().await? {
            // `file_type` no sigue enlaces simbólicos, así que el recorrido no sale de `docs/`...
            let kind = file.file_type().await?;

            if kind.is_dir() {
                pending.push(file.path());
            } else if kind.is_file()
                && let Some(path) = document_path(&root, &file.path())
            {
                let source = fs::read_to_string(file.path()).await?;

                entries.push(Entry {
                    title: markdown::title(&source).unwrap_or_else(|| path.clone()),
                    path,
                });
            }
        }
    }

    entries.sort();

    Ok(entries)
}

fn document_path(root: &Path, file: &Path) -> Option<String> {
    let path = file.strip_prefix(root).ok()?.to_str()?.strip_suffix(".md")?;

    (path != INDEX).then(|| path.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[laravel::test]
    async fn only_documents_inside_the_folder_are_located() {
        let base = std::env::temp_dir().join(format!("kore-rust-docs-{}", laravel::str::uuid()));
        let docs = base.join("docs");
        fs::create_dir_all(docs.join("guides")).await.unwrap();
        fs::write(base.join("secret.md"), "secreto").await.unwrap();
        fs::write(docs.join("guides/crud.md"), "# CRUD").await.unwrap();
        std::os::unix::fs::symlink(base.join("secret.md"), docs.join("leak.md")).unwrap();

        assert!(locate(&docs, "guides/crud").await.is_some());

        for path in [
            "guides",
            "guides/crud.md",
            "../secret",
            "leak",
            "/etc/hosts",
            "",
            "no-existe",
        ] {
            assert_eq!(locate(&docs, path).await, None, "{path}");
        }

        fs::remove_dir_all(base).await.unwrap();
    }
}
