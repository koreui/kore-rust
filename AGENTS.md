# Kore Rust

Boilerplate de Laravel Rust: monolito modular con Inertia, Vue 3, TypeScript, Tailwind y `@kore-ui/vue`. El qué y el porqué están en `docs/decisiones.md`; lo pendiente, en `docs/hoja-de-ruta.md`.

## Project Layout

- `src/app.rs` — Configuración de la aplicación: auth, rutas, middleware y errores.
- `src/core/` — Núcleo compartido: permisos y roles, errores de la API, Inertia, seguridad.
- `src/models/` — Un archivo por modelo, con su policy y su factory.
- `src/modules/<dominio>/` — Un módulo por dominio: `pages.rs` (Inertia), `api.rs`, `input.rs` (validación), `actions.rs` (casos de uso) y `commands.rs`.
- [`kore-rust-libs`](https://github.com/koreui/kore-rust-libs) — Repositorio aparte. Librerías propias que Kore Rust registra en `src/app.rs`: lo que vale para cualquier aplicación. Su README manda; no se reexportan sus tipos.
- `src/routes/` — Sólo compone las rutas que expone cada módulo.
- `database/` — Migraciones y seeders.
- `resources/js/` — Páginas, componentes y tipos. `types/generated/` lo escribe `cargo test`: no se edita a mano.
- `lang/es.json` — Mensajes del framework en español.
- `tests/` — Tests HTTP por módulo y fronteras de arquitectura.

## Reglas

El catálogo completo, con quién verifica cada una, está en `docs/architecture/rules.md`; se citan por número (R25). Una excepción la aprueba una persona, nunca el agente (R44). Las esenciales:

- `core` y `models` no importan `modules`. Un módulo declara sus archivos con `mod` privado; sólo `events` puede ser `pub`.
- Quien decide un acceso es la policy. `useCan()` en Vue sólo muestra u oculta.
- Nadie concede un rol o permiso que no tiene: toda escritura de roles pasa por `User::can_grant`.
- Página y API comparten `input.rs`, `actions.rs` y `listing.rs`; los handlers sólo traducen HTTP.
- Las variables de entorno se leen en `src/config`. Sin `unwrap`, `expect` ni `panic!` fuera de los tests (lo impide clippy).
- Los textos de la interfaz van en español.

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test users`); needs `docker compose up -d`
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Check architecture rules: `cargo run -- arch:check [filter]`
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check` (the only check that sees type errors inside `.vue` files)
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Run browser tests: `npm run e2e` (one file: `npm run e2e -- tests/e2e/specs/users`); it wipes `kore_rust_e2e`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `kore-module-scaffold` — Crear un módulo.
- `kore-action-create` — Añadir un caso de uso.
- `kore-page-create` — Añadir una pantalla.
- `kore-migration-change` — Crear una tabla o cambiar una columna.
- `kore-e2e-test` — Cubrir un recorrido en el navegador.
- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, two-factor authentication, personal access tokens, password confirmation, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `ai-sdk` — AI agents, tools, structured output, streaming chat, conversations, embeddings, media generation, classification, and AI fakes.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + Vue 3 + TypeScript pages, forms, shared props, and Vite Plus assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
