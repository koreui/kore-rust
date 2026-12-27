//! Servidor MCP del proyecto, por stdio. Lee sus archivos y su configuración; no escribe nada, no
//! consulta la base de datos y no devuelve secretos.

use std::path::{Path, PathBuf};

use ferrum_health::HealthConfig;
use laravel::console::command;
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::model::{Implementation, ServerCapabilities, ServerConfig};
use rmcp::schemars::JsonSchema;
use rmcp::{ErrorData, ServerHandler, ServiceExt, tool, tool_handler, tool_router};
use serde::{Deserialize, Serialize};
use tokio::fs;

use super::arch;
use crate::config::services::Sentry;
use crate::config::toggles::{Toggles, toggles};
use crate::core::access::{Permission, Role};

const INSTRUCTIONS: &str = "Responde preguntas sobre este proyecto leyendo sus archivos: módulos, toggles, roles y \
     permisos, reglas de arquitectura y su verificación. Se trabaja en español y las reglas se citan por número \
     (R25). Una excepción a una regla la aprueba una persona, nunca el agente: lee R44.";

/// Sirve las herramientas del proyecto a un agente (MCP por stdio).
#[command("mcp", long_running)]
async fn mcp() -> laravel::Result<()> {
    let server = Ferrum::new(laravel::config().app.base_path.clone(), toggles(), settings());

    server.serve(rmcp::transport::stdio()).await?.waiting().await?;

    Ok(())
}

#[derive(Clone)]
struct Ferrum {
    base_path: PathBuf,
    /// Se leen al arrancar: cada herramienta corre en una tarea sin el contexto de la aplicación.
    toggles: Toggles,
    settings: Vec<Setting>,
}

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct RuleRequest {
    /// Número de la regla, con o sin la R. Sin él, devuelve el índice.
    rule: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct ArchRequest {
    /// Sólo las comprobaciones cuyo nombre contiene este texto. Sin él, todas.
    filter: Option<String>,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct Modules {
    modules: Vec<Module>,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct Module {
    name: String,
    files: Vec<String>,
    /// Los tests de `tests/` que llevan su nombre.
    tests: Vec<String>,
    documentation: Option<String>,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct ToggleList {
    toggles: Vec<Toggle>,
    /// Capacidades que se encienden por tener un valor. El valor no se devuelve.
    settings: Vec<Setting>,
}

#[derive(Clone, Serialize, JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct Setting {
    variable: &'static str,
    configured: bool,
    note: &'static str,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct Toggle {
    variable: String,
    enabled: bool,
    default: Option<bool>,
    /// Los archivos que lo leen. Vacío incumple R11.
    read_by: Vec<String>,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct Access {
    permissions: Vec<PermissionInfo>,
    roles: Vec<RoleInfo>,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct PermissionInfo {
    name: String,
    label: String,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct RoleInfo {
    name: String,
    permissions: Vec<String>,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct ArchReport {
    passed: bool,
    output: String,
}

#[tool_handler]
impl ServerHandler for Ferrum {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("ferrum", env!("CARGO_PKG_VERSION")))
            .with_instructions(INSTRUCTIONS)
    }
}

#[tool_router]
impl Ferrum {
    const fn new(base_path: PathBuf, toggles: Toggles, settings: Vec<Setting>) -> Self {
        Self {
            base_path,
            toggles,
            settings,
        }
    }

    #[tool(
        name = "list-modules",
        description = "Los módulos de src/modules con sus archivos, sus tests y su documentación.",
        annotations(read_only_hint = true)
    )]
    async fn list_modules(&self) -> Result<Json<Modules>, ErrorData> {
        let tests = names(&self.base_path.join("tests")).await?;
        let mut modules = Vec::new();

        for name in names(&self.base_path.join("src/modules")).await? {
            let directory = self.base_path.join("src/modules").join(&name);

            if !directory.is_dir() {
                continue;
            }

            let documentation = format!("docs/modules/{name}.md");

            modules.push(Module {
                files: names(&directory).await?,
                tests: tests.iter().filter(|test| test.starts_with(&name)).cloned().collect(),
                documentation: self.base_path.join(&documentation).is_file().then_some(documentation),
                name,
            });
        }

        Ok(Json(Modules { modules }))
    }

    #[tool(
        name = "list-toggles",
        description = "Las capacidades que se encienden por .env, con su variable, su valor actual, el de fábrica y los archivos que los leen.",
        annotations(read_only_hint = true)
    )]
    async fn list_toggles(&self) -> Result<Json<ToggleList>, ErrorData> {
        let declaration = fs::read_to_string(self.base_path.join("src/config/toggles.rs"))
            .await
            .map_err(internal)?;
        let sources = sources(&self.base_path).await?;

        let toggles = self
            .toggles
            .entries()
            .into_iter()
            .map(|(variable, enabled)| {
                let declared = declared(&declaration, variable);

                Toggle {
                    variable: variable.into(),
                    enabled,
                    default: declared.map(|(default, _)| default),
                    read_by: declared.map_or_else(Vec::new, |(_, field)| readers(&sources, field)),
                }
            })
            .collect();

        Ok(Json(ToggleList {
            toggles,
            settings: self.settings.clone(),
        }))
    }

    #[tool(
        name = "list-permissions",
        description = "El catálogo de permisos y los que tiene cada rol del sistema.",
        annotations(read_only_hint = true)
    )]
    async fn list_permissions(&self) -> Json<Access> {
        Json(Access {
            permissions: Permission::ALL
                .iter()
                .map(|permission| PermissionInfo {
                    name: permission.name().into(),
                    label: permission.label().into(),
                })
                .collect(),
            roles: std::iter::once(&Role::Superadmin)
                .chain(Role::ASSIGNABLE)
                .map(|role| RoleInfo {
                    name: role.label().into(),
                    permissions: role
                        .permissions()
                        .iter()
                        .map(|permission| permission.name().into())
                        .collect(),
                })
                .collect(),
        })
    }

    #[tool(
        name = "get-rule",
        description = "Una regla de docs/architecture/rules.md por su número, o el índice de todas.",
        annotations(read_only_hint = true)
    )]
    async fn get_rule(&self, Parameters(request): Parameters<RuleRequest>) -> Result<String, ErrorData> {
        let rules = fs::read_to_string(self.base_path.join("docs/architecture/rules.md"))
            .await
            .map_err(internal)?;

        let Some(number) = request.rule else {
            return Ok(rules
                .lines()
                .filter_map(|line| line.strip_prefix("### "))
                .collect::<Vec<_>>()
                .join("\n"));
        };

        rule(&rules, &number).ok_or_else(|| ErrorData::invalid_params(format!("No existe la regla {number}."), None))
    }

    #[tool(
        name = "arch-check",
        description = "Ejecuta las comprobaciones de tests/architecture.rs. Tarda si hay que compilar.",
        annotations(read_only_hint = true)
    )]
    async fn arch_check(&self, Parameters(request): Parameters<ArchRequest>) -> Result<Json<ArchReport>, ErrorData> {
        let report = arch::run(request.filter.as_deref()).await.map_err(internal)?;

        Ok(Json(ArchReport {
            passed: report.passed,
            output: report.output,
        }))
    }
}

fn settings() -> Vec<Setting> {
    let config = laravel::config();
    let filled = |value: &Option<String>| value.as_deref().is_some_and(|value| !value.trim().is_empty());

    vec![
        Setting {
            variable: "SENTRY_DSN",
            configured: filled(&config.section::<Sentry>().dsn),
            note: "Con él se envían los errores y los avisos de la agenda.",
        },
        Setting {
            variable: "HEALTH_SECRET_TOKEN",
            configured: filled(&config.section::<HealthConfig>().secret_token),
            note: "Protege /health/json, que sin él no responde.",
        },
    ]
}

/// El valor de fábrica y el campo de `Toggles` que corresponden a una variable.
fn declared<'a>(declaration: &'a str, variable: &str) -> Option<(bool, &'a str)> {
    let (_, rest) = declaration.split_once(&format!("env(\"{variable}\", default = "))?;
    let (default, rest) = rest.split_once(")]")?;
    let (field, _) = rest.trim_start().strip_prefix("pub ")?.split_once(':')?;

    Some((default.parse().ok()?, field))
}

/// Los `.rs` de `src`, salvo la propia configuración, con su contenido.
async fn sources(base_path: &Path) -> Result<Vec<(String, String)>, ErrorData> {
    let mut pending = vec![base_path.join("src")];
    let mut sources = Vec::new();

    while let Some(directory) = pending.pop() {
        for name in names(&directory).await? {
            let path = directory.join(name);

            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs")
                && !path.ends_with("config/toggles.rs")
            {
                let shown = path.strip_prefix(base_path).unwrap_or(&path).display().to_string();
                sources.push((shown, fs::read_to_string(&path).await.map_err(internal)?));
            }
        }
    }

    sources.sort();

    Ok(sources)
}

fn readers(sources: &[(String, String)], field: &str) -> Vec<String> {
    let reads = |code: &str| {
        ["toggles.", "toggles().", "section::<Toggles>()."]
            .iter()
            .any(|prefix| {
                code.match_indices(&format!("{prefix}{field}")).any(|(start, found)| {
                    !code[start + found.len()..].starts_with(|next: char| next.is_alphanumeric() || next == '_')
                })
            })
    };

    sources
        .iter()
        .filter(|(_, code)| reads(code))
        .map(|(path, _)| path.clone())
        .collect()
}

fn internal(error: impl std::fmt::Display) -> ErrorData {
    ErrorData::internal_error(error.to_string(), None)
}

async fn names(directory: &Path) -> Result<Vec<String>, ErrorData> {
    let mut entries = fs::read_dir(directory).await.map_err(internal)?;
    let mut names = Vec::new();

    while let Some(entry) = entries.next_entry().await.map_err(internal)? {
        names.push(entry.file_name().to_string_lossy().into_owned());
    }

    names.sort();

    Ok(names)
}

/// La sección `### R25 · …` hasta el siguiente encabezado.
fn rule(rules: &str, number: &str) -> Option<String> {
    let heading = format!("### R{} ·", number.trim().trim_start_matches(['R', 'r']));
    let mut lines = rules.lines().skip_while(|line| !line.starts_with(&heading));
    let title = lines.next()?;

    let body = lines.take_while(|line| !line.starts_with("## ") && !line.starts_with("### "));

    Some(
        std::iter::once(title)
            .chain(body)
            .collect::<Vec<_>>()
            .join("\n")
            .trim_end()
            .to_owned(),
    )
}

#[cfg(test)]
mod tests {
    use rmcp::ClientHandler;
    use rmcp::model::CallToolRequestParams;
    use serde_json::{Value, json};

    use super::*;

    #[derive(Clone, Default)]
    struct Client;

    impl ClientHandler for Client {}

    async fn call(tool: &'static str, arguments: Value) -> laravel::Result<Value> {
        let (client, server) = tokio::io::duplex(65_536);
        let ferrum = Ferrum::new(env!("CARGO_MANIFEST_DIR").into(), toggles(), settings());
        let serving = tokio::spawn(async move {
            ferrum
                .serve(server)
                .await?
                .waiting()
                .await
                .map_err(laravel::Error::from)
        });

        let client = Client.serve(client).await?;
        let mut request = CallToolRequestParams::new(tool);
        request.arguments = arguments.as_object().cloned();
        let result = client.call_tool(request).await;
        client.cancel().await?;
        serving.await??;

        Ok(serde_json::to_value(result?)?)
    }

    #[laravel::test(app = crate::testing::create)]
    async fn it_describes_the_project(_app: laravel::Application) -> laravel::Result<()> {
        let modules = call("list-modules", json!({})).await?;
        let users = modules["structuredContent"]["modules"]
            .as_array()
            .and_then(|modules| modules.iter().find(|module| module["name"] == "users"))
            .cloned()
            .unwrap_or_default();
        assert_eq!(users["tests"], json!(["users.rs"]));

        let toggles = call("list-toggles", json!({})).await?;
        let api = &toggles["structuredContent"]["toggles"][0];
        assert_eq!(
            (&api["variable"], &api["enabled"], &api["default"]),
            (&json!("API_ENABLED"), &json!(true), &json!(true))
        );
        assert!(
            api["read_by"]
                .as_array()
                .is_some_and(|files| files.contains(&json!("src/app.rs")))
        );
        assert_eq!(
            toggles["structuredContent"]["settings"][0]["variable"],
            json!("SENTRY_DSN")
        );

        let access = call("list-permissions", json!({})).await?;
        assert_eq!(
            access["structuredContent"]["permissions"].as_array().map(Vec::len),
            Some(Permission::ALL.len())
        );

        Ok(())
    }

    #[laravel::test(app = crate::testing::create)]
    async fn it_quotes_a_rule_by_its_number(_app: laravel::Application) -> laravel::Result<()> {
        for number in ["R25", "r25", "25"] {
            let rule = call("get-rule", json!({ "rule": number })).await?;
            let text = rule["content"][0]["text"].as_str().unwrap_or_default().to_owned();

            assert!(text.starts_with("### R25 ·"), "{text}");
            assert_eq!(text.matches("### ").count(), 1);
        }

        assert!(call("get-rule", json!({ "rule": "R999" })).await.is_err());

        Ok(())
    }
}
