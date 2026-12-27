# Visión general

Ferrum es un monolito modular: un solo binario, una base PostgreSQL y un módulo por dominio.

| Carpeta | Contiene | Puede usar |
| --- | --- | --- |
| `src/core/` | Lo común: permisos, contrato de la API, errores, seguridad e interfaces entre módulos | `models`, `config` |
| `src/models/` | Un archivo por modelo, con su policy y su factory | `core`, `config` |
| `src/modules/` | Un dominio por carpeta | `core`, `models`, `config` y los eventos de otros módulos |
| `src/config/` | Las variables de entorno, tipadas | |
| `src/routes/` | Compone las rutas de los módulos | todo |
| `src/console/` | La agenda y los comandos del proyecto | todo |
| `resources/js/` | Páginas de React, que reciben sus datos por Inertia | |

## Librerías

Lo que vale para cualquier aplicación de Laravel Rust, aunque no sea Ferrum, está en `ferrum-libs`, un crate por capacidad. Ferrum las registra en `src/app.rs` y se queda con lo suyo: páginas, permisos, textos de la interfaz y toggles. Cada una trae su configuración, sus migraciones, sus comandos, su agenda y su README.

| Crate | Qué trae | Qué queda en Ferrum |
| --- | --- | --- |
| `ferrum-audit` | Quién cambió qué, en `activity_log` | Qué modelos y columnas se auditan ([Users](../modules/users.md#auditoría)) |
| `ferrum-backup` | Copias de la base y los archivos, retención y vigilancia | La comprobación de `/health` ([Backup](../modules/backup.md)) |
| `ferrum-files` | Archivos por hueco, versiones, miniaturas, compresión y subida al disco | El avatar, el borrado con la cuenta y `SlotUpload` ([Files](../modules/files.md)) |
| `ferrum-health` | Comprobaciones, historial, avisos y `/health/json` | La página `/health` y su permiso ([Health](../modules/health.md)) |
| `ferrum-mx` | Códigos postales de SEPOMEX e importe en letra | Las rutas y el campo de código postal ([Mx](../modules/mx.md)) |
| `ferrum-tenancy` | Inquilinos por dominio y aislamiento de sus filas | La portada de cada lado ([Tenancy](../modules/tenancy.md)) |
| `ferrum-webhooks` | Envío, firma, reintentos y recepción | El catálogo de eventos, la pantalla y su policy ([Webhooks](../modules/webhooks.md)) |

Los tipos de una librería se importan directamente de ella (`ferrum_webhooks::WebhookEndpoint`), sin reexportarlos.

## El binario

El mismo ejecutable hace de servidor y de consola:

| Orden | Proceso |
| --- | --- |
| `ferrum` | Servidor web |
| `ferrum queue:work` | Worker de la cola |
| `ferrum schedule:work` | Agenda |
| `ferrum migrate --force` | Migraciones |
| `ferrum about` | Entorno, drivers y toggles de esta instalación |

`arch:check` y `mcp` son herramientas de desarrollo y no se compilan en `--release`.

## Arranque

`src/app.rs` lo declara todo: proveedores, servicios, autenticación, rutas, middleware y errores. Los proveedores existen para lo que no son rutas:

- `ProductionGuard` impide arrancar en producción con `APP_DEBUG=true`.
- `SentryProvider` envía errores si hay DSN.
- Los de las librerías reciben lo que cada una necesita de Ferrum, como el catálogo de eventos de los webhooks.

## Una petición

1. `core::security` añade las cabeceras a toda respuesta, también a las de error.
2. La ruta llega a `pages.rs` o a `api.rs`. Las de la API pasan antes por la auditoría y el límite de peticiones.
3. `Valid<T>` valida y autoriza el cuerpo; sin cuerpo, el handler llama a la policy.
4. La función de `actions.rs` hace el trabajo.
5. La página devuelve props de Inertia; la API, `{ data, meta? }`. Un error de la API lo escribe `core::errors`.
