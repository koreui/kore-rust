//! Las reglas de docs/architecture/rules.md que ni el compilador ni clippy pueden verificar.
//! `cargo run -- arch:check [filtro]` ejecuta este archivo.

#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;
use serde_json::Value;

const BULK_BYTES: u64 = 256 * 1024;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: impl AsRef<Path>) -> String {
    fs::read_to_string(root().join(path)).unwrap()
}

/// Todos los archivos bajo `directory`, sin seguir enlaces. Vacío si no existe.
fn files(directory: &str) -> Vec<PathBuf> {
    fn walk(directory: &Path, found: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(directory).into_iter().flatten() {
            let entry = entry.unwrap();

            if entry.file_type().unwrap().is_dir() {
                walk(&entry.path(), found);
            } else {
                found.push(entry.path());
            }
        }
    }

    let mut found = Vec::new();
    walk(&root().join(directory), &mut found);
    found.sort();

    found
}

fn files_with(directory: &str, extensions: &[&str]) -> Vec<PathBuf> {
    files(directory)
        .into_iter()
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extensions.iter().any(|wanted| extension == *wanted))
        })
        .collect()
}

fn shown(path: &Path) -> String {
    path.strip_prefix(root()).unwrap_or(path).display().to_string()
}

fn regex(pattern: &str) -> Regex {
    Regex::new(pattern).unwrap()
}

/// Falla con la lista entera de incumplimientos, no con el primero.
fn assert_none(rule: &str, offenses: Vec<String>) {
    assert!(offenses.is_empty(), "{rule}\n  {}\n", offenses.join("\n  "));
}

/// Los archivos en los que aparece `pattern`, con la primera coincidencia.
fn matches(paths: impl IntoIterator<Item = PathBuf>, pattern: &str) -> Vec<String> {
    let pattern = regex(pattern);

    paths
        .into_iter()
        .filter_map(|path| {
            let contents = fs::read_to_string(&path).ok()?;
            let found = pattern.find(&contents)?;

            Some(format!("{}: {}", shown(&path), found.as_str().trim()))
        })
        .collect()
}

/// Los módulos con código: una carpeta con algo más que un `mod.rs` de funciones vacías.
fn modules() -> Vec<String> {
    fs::read_dir(root().join("src/modules"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_dir() && fs::read_dir(path).unwrap().count() > 1)
        .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
        .collect()
}

#[test]
fn core_and_models_do_not_depend_on_modules() {
    let paths = files_with("src/core", &["rs"])
        .into_iter()
        .chain(files_with("src/models", &["rs"]));

    assert_none("R6: depende de un módulo", matches(paths, r"crate::modules"));
}

/// Con `mod` privado, importar el interior de otro módulo no compila. Un `pub mod` abriría esa puerta.
#[test]
fn modules_only_expose_their_events() {
    let mut offenses = Vec::new();

    for path in files_with("src/modules", &["rs"]) {
        if path == root().join("src/modules/mod.rs") {
            continue;
        }

        for line in fs::read_to_string(&path).unwrap().lines() {
            if line.starts_with("pub mod ") && line != "pub mod events;" {
                offenses.push(format!("{}: {line}", shown(&path)));
            }
        }
    }

    assert_none("R5: un módulo expone su interior", offenses);
}

#[test]
fn contracts_declare_a_trait() {
    let offenses = files_with("src/core/contracts", &["rs"])
        .iter()
        .filter(|path| !path.ends_with("mod.rs"))
        .filter(|path| !fs::read_to_string(path).unwrap().contains("pub trait "))
        .map(|path| shown(path))
        .collect();

    assert_none("R7: no declara ningún trait", offenses);
}

#[test]
fn every_module_is_registered() {
    let registry = read("src/modules/mod.rs");
    let entry_point = regex(r"(?m)^pub fn (services|web_routes|api_routes|api_docs|schedule)\(");
    let mut offenses = Vec::new();

    for module in modules() {
        if !registry.contains(&format!("pub mod {module};")) {
            offenses.push(format!("{module}: no está declarado"));
        }

        for function in entry_point.captures_iter(&read(format!("src/modules/{module}/mod.rs"))) {
            let call = format!("{module}::{}(", &function[1]);

            if !registry.contains(&call) {
                offenses.push(format!("{module}: nadie llama a {}", &function[1]));
            }
        }
    }

    assert_none("R9: falta en src/modules/mod.rs", offenses);
}

#[test]
fn every_module_has_tests_and_documentation() {
    let tests: Vec<String> = files_with("tests", &["rs"]).iter().map(|path| shown(path)).collect();
    let mut offenses = Vec::new();

    for module in modules() {
        if !tests.iter().any(|test| test.starts_with(&format!("tests/{module}"))) {
            offenses.push(format!("tests/{module}.rs"));
        }

        if !root().join(format!("docs/modules/{module}.md")).is_file() {
            offenses.push(format!("docs/modules/{module}.md"));
        }
    }

    assert_none("R35 y R40: no existe", offenses);
}

#[test]
fn every_toggle_is_read() {
    // Enviarlo al navegador o listarlo no es hacer algo con él...
    let ignored = ["src/config/toggles.rs", "src/core/inertia.rs", "src/console/about.rs"];
    let code: String = files_with("src", &["rs"])
        .iter()
        .filter(|path| !ignored.contains(&shown(path).as_str()))
        .map(|path| fs::read_to_string(path).unwrap())
        .collect();
    let mut offenses = Vec::new();

    for field in regex(r"pub (\w+): bool").captures_iter(&read("src/config/toggles.rs")) {
        let field = &field[1];
        let is_read = regex(&format!(r"(toggles(\(\))?|section::<Toggles>\(\))\s*\.{field}\b")).is_match(&code);

        if !is_read {
            offenses.push(format!("{field}: nadie lo lee"));
        }
    }

    assert_none("R11: toggles sin efecto", offenses);
}

#[test]
fn toggles_do_not_change_the_schema_or_the_permissions() {
    let paths = files_with("database/migrations", &["rs"])
        .into_iter()
        .chain([root().join("src/core/access.rs")]);

    assert_none(
        "R60: depende de un toggle",
        matches(paths, r"Toggles\b|\btoggles\(|laravel::config\("),
    );
}

#[test]
fn the_api_only_answers_with_the_contract() {
    let paths = files_with("src/modules", &["rs"])
        .into_iter()
        .filter(|path| path.ends_with("api.rs") || shown(path).contains("/api/"));

    assert_none(
        "R54: compone la respuesta a mano en vez de usar core::api",
        matches(paths, r"json!\s*\("),
    );
}

#[test]
fn the_environment_is_read_and_documented_in_one_place() {
    let elsewhere = files_with("src", &["rs"])
        .into_iter()
        .filter(|path| !shown(path).starts_with("src/config/"));
    assert_none(
        "R17: lee el entorno fuera de src/config",
        matches(elsewhere, r"#\[env\("),
    );

    let example = read(".env.example");
    let variable = regex(r#"#\[env\(\s*"(\w+)""#);
    let undocumented = files_with("src/config", &["rs"])
        .iter()
        .flat_map(|path| {
            let contents = fs::read_to_string(path).unwrap();

            variable
                .captures_iter(&contents)
                .map(|found| found[1].to_owned())
                .collect::<Vec<_>>()
        })
        .filter(|variable| !regex(&format!(r"(?m)^(# )?{variable}=")).is_match(&example))
        .collect();
    assert_none("R17: no aparece en .env.example", undocumented);
}

#[test]
fn use_cases_do_not_know_about_http() {
    let use_cases = [
        "actions.rs",
        "commands.rs",
        "jobs.rs",
        "listeners.rs",
        "listing.rs",
        "events.rs",
    ];
    let paths = files_with("src/modules", &["rs"])
        .into_iter()
        .filter(|path| use_cases.iter().any(|name| path.ends_with(name)));

    assert_none(
        "R20: decide un código de estado",
        matches(paths, r"\babort(!|_if|_unless|\()"),
    );
}

#[test]
fn handlers_do_not_call_remote_services() {
    let paths = files_with("src/modules", &["rs"])
        .into_iter()
        .filter(|path| path.ends_with("pages.rs") || path.ends_with("api.rs"));

    assert_none(
        "R22: llama a un servicio remoto",
        matches(paths, r"http::client|client::(get|post|put|patch|delete)\(|reqwest"),
    );
}

#[test]
fn lints_are_not_silenced() {
    assert_none(
        "R64: silencia un aviso",
        matches(files_with("src", &["rs"]), r"#!?\[(allow|expect)\("),
    );
}

#[test]
fn file_addresses_come_from_the_store() {
    assert_none(
        "R55: firma direcciones de archivos por su cuenta",
        matches(
            files_with("src", &["rs"]),
            r"temporary_url\(|temporary_signed_route\(|storage::url\(",
        ),
    );
}

#[test]
fn no_bulk_data_is_committed() {
    let offenses = ["database", "tests"]
        .into_iter()
        .flat_map(files)
        // Los informes de Playwright no se versionan...
        .filter(|path| {
            !["tests/e2e/report/", "tests/e2e/results/"]
                .iter()
                .any(|ignored| shown(path).starts_with(ignored))
        })
        .filter(|path| fs::metadata(path).unwrap().len() > BULK_BYTES)
        .map(|path| shown(&path))
        .collect();

    assert_none("R61: pasa de 256 KB", offenses);
}

#[test]
fn pdf_sheets_are_self_contained() {
    assert_none(
        "R57: enlaza un recurso externo",
        matches(
            files_with("resources/views/pdf", &["html"]),
            r#"(?i)<link\b|<script[^>]+src=|vite\(|src=["'](https?:)?//|url\(["']?(https?:)?//"#,
        ),
    );
}

#[test]
fn tests_use_accessible_locators() {
    assert_none(
        "R37: usa data-testid",
        matches(files_with("resources/js", &["vue", "ts"]), r"data-testid"),
    );
    assert_none(
        "R38: espera un tiempo fijo",
        matches(files_with("tests", &["ts"]), r"\.waitForTimeout\("),
    );
}

#[test]
fn colors_come_from_the_theme() {
    assert_none(
        "R31: usa un color que no es del tema",
        matches(
            files_with("resources/js", &["vue", "ts"]),
            r"\b(?:bg|text|border|ring|divide|fill|stroke|from|via|to|shadow|outline)-(?:(?:slate|gray|zinc|neutral|stone|red|orange|amber|yellow|lime|green|emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|rose)-\d+|white|black|ink|muted|surface|canvas|line|accent|danger)\b",
        ),
    );
}

#[test]
fn texts_are_not_interpolated() {
    assert_none(
        "R34: interpola dentro de t()",
        matches(files_with("resources/js", &["vue", "ts"]), r"\bt\(\s*`"),
    );
}

#[test]
fn every_text_is_translated() {
    const DOUBLE: &str = r#""((?:[^"\\]|\\.)*)""#;
    const SINGLE: &str = r"'((?:[^'\\]|\\.)*)'";

    let sources = [
        ("src", "rs", format!(r"lang::get!\(\s*{DOUBLE}")),
        ("resources/views", "html", format!(r"__\(\s*{DOUBLE}")),
        ("resources/js", "vue", format!(r"\bt\(\s*{SINGLE}")),
        ("resources/js", "ts", format!(r"\bt\(\s*{SINGLE}")),
        // Textos que se declaran en una tabla y se traducen al pintarla...
        (
            "resources/js/lib",
            "ts",
            format!(r"\b(?:group|label|description):\s*{SINGLE}"),
        ),
        (
            "resources/js",
            "vue",
            format!(r"\b(?:name|label|description):\s*{SINGLE}"),
        ),
    ];

    let translations: Value = serde_json::from_str(&read("lang/en.json")).unwrap();
    let mut missing = BTreeSet::new();

    for (directory, extension, pattern) in sources {
        let pattern = regex(&pattern);

        for path in files_with(directory, &[extension]) {
            for text in pattern.captures_iter(&fs::read_to_string(&path).unwrap()) {
                let text = text[1].replace(r"\'", "'").replace("\\\"", "\"");

                if !text.is_empty() && translations.get(&text).is_none() {
                    missing.insert(format!("{text:?} ({})", shown(&path)));
                }
            }
        }
    }

    assert_none(
        "R33: falta su traducción en lang/en.json",
        missing.into_iter().collect(),
    );
}

#[test]
fn documentation_is_linked_and_its_links_work() {
    let link = regex(r"\]\(([^)#\s]+)(?:#[^)]*)?\)");
    let index = root().join("docs/README.md");
    let mut linked = BTreeSet::from([index.clone()]);
    let mut offenses = Vec::new();
    // Las guías del manual son artefactos: se generan, no se versionan...
    let manual = root().join("docs/manual");
    let documents: Vec<PathBuf> = files_with("docs", &["md"])
        .into_iter()
        .filter(|path| !path.starts_with(&manual) || path.ends_with("README.md"))
        .collect();

    for path in documents.iter().chain([&root().join("README.md")]) {
        for target in link.captures_iter(&fs::read_to_string(path).unwrap()) {
            let target = &target[1];

            if target.contains("://") || target.starts_with("mailto:") {
                continue;
            }

            match path.parent().unwrap().join(target).canonicalize() {
                Ok(target) => {
                    if *path == index {
                        linked.insert(target);
                    }
                }
                Err(_) => offenses.push(format!("{}: enlace roto a {target}", shown(path))),
            }
        }
    }

    // Los de cada módulo se descubren por su nombre (R35)...
    let modules = root().join("docs/modules");
    let unlinked = documents
        .iter()
        .filter(|path| !path.starts_with(&modules) && !linked.contains(&path.canonicalize().unwrap()))
        .map(|path| format!("{}: no está en docs/README.md", shown(path)));
    offenses.extend(unlinked);

    let rules = read("docs/architecture/rules.md");
    let cited = regex(r"\bR(\d{1,2})\b");
    let citing = files_with("src", &["rs"])
        .into_iter()
        .chain(files_with(".agents/skills", &["md"]))
        .filter(|path| !shown(path).contains("/console/mcp.rs"));

    for path in citing {
        for number in cited.captures_iter(&fs::read_to_string(&path).unwrap()) {
            if !rules.contains(&format!("### R{} ·", &number[1])) {
                offenses.push(format!("{}: cita R{}, que no existe", shown(&path), &number[1]));
            }
        }
    }

    assert_none("R40: documentación", offenses);
}

#[test]
fn agents_share_skills_and_instructions() {
    let mut offenses = Vec::new();

    if read("CLAUDE.md").trim() != "@AGENTS.md" {
        offenses.push("CLAUDE.md: sólo debe importar AGENTS.md".to_owned());
    }

    let names = |directory: &str| -> BTreeSet<_> {
        fs::read_dir(root().join(directory))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect()
    };
    let skills = names(".agents/skills");
    let links = names(".claude/skills");

    offenses.extend(
        skills
            .symmetric_difference(&links)
            .map(|skill| format!("{skill}: sólo está en una de las dos carpetas")),
    );

    for skill in skills.intersection(&links) {
        let target = fs::read_link(root().join(".claude/skills").join(skill));

        if target.ok() != Some(Path::new("../../.agents/skills").join(skill)) {
            offenses.push(format!(".claude/skills/{skill}: no es un enlace relativo"));
        }
    }

    assert_none("R49 y R50: guías para agentes", offenses);
}

/// `scoped()` y `in_tenant()` en `src`. `TENANCY_GUARD` hace lo mismo en ejecución.
#[test]
fn tenant_models_are_only_queried_through_their_scope() {
    kore_tenancy::testing::assert_scoped("src");
}
