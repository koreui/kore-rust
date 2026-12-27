#![allow(clippy::unwrap_used)]

use std::fs;
use std::process::{Command, Output};

fn run(script: &str, arguments: &[&str]) -> Output {
    Command::new("sh")
        .arg(format!("{}/{script}", env!("CARGO_MANIFEST_DIR")))
        .args(arguments)
        .output()
        .unwrap()
}

#[test]
fn commit_subjects_follow_conventional_commits() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("COMMIT_EDITMSG");
    let accepts = |message: &str| {
        fs::write(&path, message).unwrap();
        run(".githooks/commit-msg", &[path.to_str().unwrap()]).status.success()
    };

    for message in [
        "feat(users): añade el filtro por rol",
        "refactor(auth/2fa)!: cambia el reto",
        "docs: corrige un enlace\n\ncuerpo libre",
        "\n# un comentario de git\nfix: algo",
        "Merge branch 'main'",
        "Revert \"feat: algo\"",
        "fixup! feat: algo",
        "# sólo comentarios",
    ] {
        assert!(accepts(message), "{message}");
    }

    for message in [
        "Añade cosas",
        "feature: algo",
        "feat:sin espacio",
        "feat(Usuarios): algo",
        "feat: ",
    ] {
        assert!(!accepts(message), "{message}");
    }
}

#[test]
fn a_release_needs_its_changelog_section() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("CHANGELOG.md");
    fs::write(
        &path,
        "# Cambios\n\n## [Sin publicar]\n\n## [1.4.0] - 2026-01-02\n\n### Añadido\n\n- Algo.\n\n## [1.4.00]\n\n- Otra.\n\n## 1.3.0\n\nTexto.\n",
    )
    .unwrap();
    let section = |version: &str| run("scripts/changelog-section.sh", &[version, path.to_str().unwrap()]);

    for version in ["1.4.0", "v1.4.0"] {
        let output = section(version);
        assert!(output.status.success());
        assert_eq!(String::from_utf8_lossy(&output.stdout), "### Añadido\n\n- Algo.\n");
    }

    assert_eq!(String::from_utf8_lossy(&section("1.3.0").stdout), "Texto.\n");

    for version in ["9.9.9", "1.4", "[Sin", ""] {
        assert!(!section(version).status.success(), "{version}");
    }
}
