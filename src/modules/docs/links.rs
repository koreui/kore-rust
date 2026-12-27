/// Cómo queda en el visor el destino de un enlace del Markdown.
#[derive(Debug, PartialEq, Eq)]
pub enum Target {
    Url(String),
    /// No lleva a ninguna parte segura o alcanzable: queda sólo el texto.
    Dropped,
}

/// Traduce los enlaces entre documentos, que están escritos para GitHub:
///
/// - `../architecture/rules.md#r1` pasa a `/docs/architecture/rules#r1`.
/// - Un archivo de fuera de `docs/` pasa al repositorio, si se conoce.
/// - Las URL absolutas, las anclas y las rutas de la aplicación quedan igual.
pub fn rewrite(document: &str, target: &str, repository: Option<&str>) -> Target {
    let target = target.trim();

    if let Some(scheme) = scheme(target) {
        let safe = ["http", "https", "mailto"]
            .iter()
            .any(|safe| scheme.eq_ignore_ascii_case(safe));

        return if safe {
            Target::Url(target.to_owned())
        } else {
            Target::Dropped
        };
    }

    if target.is_empty() || target.starts_with(['#', '/']) {
        return Target::Url(target.to_owned());
    }

    let (link, anchor) = match target.find('#') {
        Some(position) => target.split_at(position),
        None => (target, ""),
    };

    let Some(path) = resolve(document, link) else {
        return Target::Dropped;
    };

    let inside = path.strip_prefix("docs/").and_then(|path| path.strip_suffix(".md"));

    match (inside, repository) {
        (Some("README"), _) => Target::Url(format!("/docs{anchor}")),
        (Some(document), _) => Target::Url(format!("/docs/{document}{anchor}")),
        (None, Some(repository)) => Target::Url(format!("{}{anchor}", repository_url(repository, &path))),
        (None, None) => Target::Dropped,
    }
}

pub fn repository_url(repository: &str, path: &str) -> String {
    format!("{}/blob/main/{path}", repository.trim_end_matches('/'))
}

/// Lo que precede al primer `:`, si no es parte de una ruta. Los caracteres de control cuentan como
/// esquema para que `java\nscript:` no pase por ruta relativa.
fn scheme(target: &str) -> Option<&str> {
    target
        .split_once(':')
        .map(|(scheme, _)| scheme)
        .filter(|scheme| !scheme.contains(['/', '#', '?']))
}

/// La ruta desde la raíz del repositorio, o `None` si el enlace se sale de él.
fn resolve(document: &str, link: &str) -> Option<String> {
    let mut segments = vec!["docs"];
    segments.extend(document.split('/'));
    segments.pop();

    for segment in link.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop()?;
            }
            segment => segments.push(segment),
        }
    }

    (!segments.is_empty()).then(|| segments.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const REPOSITORY: &str = "https://github.com/acme/kore-rust";

    fn url(document: &str, target: &str) -> String {
        match rewrite(document, target, Some(REPOSITORY)) {
            Target::Url(url) => url,
            Target::Dropped => "(texto)".to_owned(),
        }
    }

    #[test]
    fn links_between_documents_stay_in_the_viewer() {
        assert_eq!(url("architecture/overview", "rules.md"), "/docs/architecture/rules");
        assert_eq!(
            url("modules/users", "../architecture/rules.md"),
            "/docs/architecture/rules"
        );
        assert_eq!(
            url("architecture/overview", "./rules.md#r11"),
            "/docs/architecture/rules#r11"
        );
        assert_eq!(url("architecture/rules", "../README.md"), "/docs");
    }

    #[test]
    fn files_outside_docs_go_to_the_repository() {
        for (document, link) in [
            ("README", "../CHANGELOG.md"),
            ("architecture/rules", "../../CHANGELOG.md"),
        ] {
            assert_eq!(url(document, link), format!("{REPOSITORY}/blob/main/CHANGELOG.md"));
        }

        assert_eq!(rewrite("README", "../CHANGELOG.md", None), Target::Dropped);
        assert_eq!(url("architecture/rules", "../../../fuera.md"), "(texto)");
    }

    #[test]
    fn everything_else_is_left_alone() {
        for target in [
            "https://laravel.com/docs",
            "http://example.test/algo.md",
            "//example.test/algo.md",
            "mailto:hola@example.test",
            "#una-ancla",
            "/users",
        ] {
            assert_eq!(url("architecture/rules", target), target);
        }
    }

    #[test]
    fn unsafe_schemes_are_dropped() {
        for target in [
            "javascript:alert(1)",
            "JaVaScript:alert(1)",
            "java\nscript:alert(1)",
            "data:text/html,x",
            "vbscript:x",
        ] {
            assert_eq!(url("README", target), "(texto)", "{target}");
        }
    }
}
