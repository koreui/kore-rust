---
name: ferrum-module-scaffold
description: Crea un módulo nuevo en src/modules. Úsalo cuando pidan un dominio nuevo (facturación, pedidos, inventario) o "crear un módulo".
---

# Crear un módulo

Lee `docs/architecture/module-pattern.md` y copia la forma de `src/modules/users/`. Archivos, webhooks, auditoría, copias, salud, inquilinos y datos de México ya los traen las librerías (`docs/architecture/overview.md#librerías`): úsalas.

1. `src/modules/<dominio>/mod.rs`, con sus archivos como `mod` privado. Sólo `events` puede ser `pub` (R5). Crea sólo los archivos que uses.
2. En `src/modules/mod.rs`: `pub mod <dominio>;` y una llamada a cada función que expone (R9).
3. Modelo, policy y factory en `src/models/<modelo>.rs`. Migración con el skill `ferrum-migration-change`.
4. Permisos en `Permission`, también en `Permission::ALL`.
5. Si es opcional, su toggle: `docs/architecture/toggles.md`. Apaga rutas, comandos, agenda y listeners; nunca tablas ni permisos (R10, R60).
6. Páginas en `resources/js/pages/<dominio>/`, y su entrada en `resources/js/lib/navigation.ts`.
7. `tests/<dominio>.rs`, con el toggle encendido y apagado (R35), y `docs/modules/<dominio>.md` (R40).

Para hablar con otro módulo, un evento o un contrato de `src/core/contracts` o de una librería. Nunca un import de su interior.

Auditar un modelo: `ferrum_audit::audited!` en su `listeners.rs`. Un modelo de inquilino: `docs/modules/tenancy.md`.

Termina con `cargo run -- arch:check`, `cargo clippy --all-targets -- -D warnings` y `cargo test <dominio>`.
