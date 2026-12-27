# Trabajar con agentes

| Archivo | Para qué |
| --- | --- |
| `AGENTS.md` | Las instrucciones del proyecto. `CLAUDE.md` sólo las importa |
| `.agents/skills/` | Los skills. `.claude/skills/` tiene un enlace a cada uno |
| `.mcp.json`, `.codex/config.toml` | El servidor MCP del proyecto, para Claude Code y para Codex |

## Skills propios

| Skill | Cuándo |
| --- | --- |
| `ferrum-module-scaffold` | Crear un módulo |
| `ferrum-action-create` | Añadir un caso de uso |
| `ferrum-page-create` | Añadir una pantalla |
| `ferrum-migration-change` | Crear una tabla o cambiar una columna |
| `ferrum-e2e-test` | Cubrir un recorrido en el navegador |

Los demás vienen con Laravel Rust. Para añadir uno: su carpeta en `.agents/skills/` y el enlace, que `arch:check` exige (R49):

```bash
ln -s ../../.agents/skills/<nombre> .claude/skills/<nombre>
```

## Servidor MCP

`cargo run -- mcp` habla por stdio. Sólo existe en compilaciones de desarrollo.

| Herramienta | Responde |
| --- | --- |
| `list-modules` | Los módulos, con sus archivos, tests y documento |
| `list-toggles` | Cada toggle con su variable y su valor |
| `list-permissions` | El catálogo y lo que tiene cada rol |
| `get-rule` | Una regla por su número, o el índice |
| `arch-check` | El resultado de `arch:check` |

No escribe archivos, no consulta la base y no devuelve secretos. Una herramienta nueva es un método con `#[tool]` en `src/console/mcp.rs`.

## Lo que no decide un agente

Una excepción a una regla la aprueba una persona (R44).
