use std::process::Stdio;

use laravel::console::{Console, command};
use tokio::process::Command;

/// Comprueba las reglas de docs/architecture/rules.md que no verifica el compilador.
#[command("arch:check")]
async fn check(
    /// Sólo las comprobaciones cuyo nombre contiene este texto.
    filter: Option<String>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let report = run(filter.as_deref()).await?;

    console.line(&report.output);

    Ok(u8::from(!report.passed))
}

pub struct Report {
    pub passed: bool,
    pub output: String,
}

/// Las comprobaciones son los tests de `tests/architecture.rs`. Sin el `Process` de Laravel, que
/// necesita el contexto de la aplicación: el servidor MCP la llama desde fuera de él.
pub async fn run(filter: Option<&str>) -> laravel::Result<Report> {
    let result = Command::new("cargo")
        .args(["test", "--quiet", "--test", "architecture", "--"])
        .args(filter)
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .output()
        .await?;

    Ok(Report {
        passed: result.status.success(),
        output: [result.stdout, result.stderr]
            .map(|output| String::from_utf8_lossy(&output).into_owned())
            .concat(),
    })
}
