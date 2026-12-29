# Cambios

Formato [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y [versionado semántico](https://semver.org/lang/es/). Cada versión lleva una nota de migración para los proyectos derivados: es lo que leen para actualizarse.

## [Sin publicar]

Primera versión de Kore Rust, el sucesor en Laravel Rust de kore-laravel. En qué se aparta de él: `docs/decisiones.md`.

### Añadido

- Cuentas: registro, sesión, recuperación de contraseña, verificación de correo, 2FA, passkeys, códigos por correo, login social, invitaciones y estado de la cuenta.
- Roles y permisos como enums, y gestión de usuarios en web y API.
- API `/api/v1` con tokens por dispositivo, contrato de errores y especificación OpenAPI en `/api/docs`.
- Módulos opcionales: archivos, PDF, notificaciones, dispositivos, webhooks, catálogos de México, visor de documentación e inquilinos.
- Plataforma: ajustes, folios, features por instalación y registro de actividad.
- Operación: comprobaciones de salud, copias de seguridad cifradas, Sentry, `about`, imagen y `compose.prod.yaml`.
- Suite E2E con Playwright (`npm run e2e`) y manual de usuario generado a partir de ella (`npm run manual`).
- Reglas de arquitectura verificadas con `arch:check` y servidor MCP del proyecto.

### Cambiado

- **Interfaz** en Vue 3 con `@kore-ui/vue`, igual a la de kore-laravel. Antes era React con componentes propios. `npm run types:check` usa `vue-tsc`.
    - Los listados reciben `q`, `sort=-campo,otro` y `per_page` (`core::tables::TableQuery`), en lugar de `search` y `ascending`. La API no cambia.
    - Los avisos se mandan con `core::toast`, con título, texto y tipo.
    - Las cookies `kore_sidebar` y `kore_theme` las escribe el navegador y no van cifradas.
- **Webhooks** usa la librería `kore-webhooks-rust`:
    - Los reintentos suman hasta un 20 % de espera al azar, respetan `Retry-After` y un 410 cierra la entrega.
    - Una entrega que se está enviando no se puede reintentar a mano.
    - `webhooks:dispatch` atiende varios destinos a la vez.
    - `WEBHOOKS_TIMEOUT` fuera de 1 a 240 segundos impide arrancar.
    - Con el módulo encendido, el token de la API y su aviso se guardan juntos: si el aviso falla, no se emite el token.
- **Archivos** usa la librería `kore-files-rust`:
    - El listado de usuarios y la ficha muestran una miniatura del avatar.
    - Una URL firmada dura entre 30 y 45 minutos y se repite durante un rato, para que el navegador guarde la imagen.
    - `FILES_THROTTLE` pasa de 60 a 600 por defecto.
    - Un fallo de la cola ya no hace fallar la subida: `files:retry`, cada hora, retoma lo pendiente.
    - Los archivos de una cuenta se borran en la misma transacción que ella.
    - Con el módulo apagado, `files:cleanup` no existe.
- **Auditoría** usa la librería `kore-audit-rust`. Registra también los permisos directos de un usuario, que antes no quedaban.
- **Copias de seguridad** usan la librería `kore-backup-rust`:
    - Una copia parcial acaba en `-db.zip` o `-files.zip` y ya no cuenta como reciente.
    - `backup:monitor` pasa de las 03:00 a las 03:30.
    - `/health` mira todos los discos de `BACKUP_DISKS`, no sólo el primero, y respeta `BACKUP_MAX_AGE_DAYS`.
    - Si un disco falla, se sigue con los demás. Si falta una carpeta de `BACKUP_SOURCES`, la copia falla.
    - La limpieza por tamaño conserva al menos tres copias completas.
- **Inquilinos** usa la librería `kore-tenancy-rust`. Una consulta que alcanza un modelo de inquilino sin filtrar falla con `UnscopedQuery`; se cambia con `TENANCY_GUARD`.
- **Salud** usa la librería `kore-health-rust`:
    - Las comprobaciones corren a la vez, con un límite de diez segundos cada una.
    - Los avisos salen y `/health/json` responde aunque la base o la caché estén caídas. `/health/json` ya no usa sesión.
    - Si un aviso no se puede mandar, se intenta de nuevo al minuto siguiente.
    - En `/health/json`, `meta.newest` de `Backups` es una lista de pares de disco y fecha.
- **Mx** usa la librería `kore-mx-rust`:
    - El importe en letra dice «UN PESO» y «UN MILLÓN DE PESOS», no «UN PESOS» ni «UN MILLÓN PESOS».
    - La importación rechaza un archivo cortado o vacío, y al terminar olvida las consultas en caché.

### Migración

- Las librerías están en [`kore-rust-libs`](https://github.com/koreui/kore-rust-libs). Qué hacer antes de desplegar: `docs/ops/upgrading.md`.
- En los modelos de inquilino, cambia `crate::core::tenancy` por `kore_tenancy` y `crate::belongs_to_tenant!` por `kore_tenancy::belongs_to_tenant!`. `crate::models::{Tenant, Domain}` también están en la librería, y `toggles().tenancy` es `config.section::<kore_tenancy::Tenancy>().enabled`.
- Las rutas de inquilino van en `tenant_routes`, en `src/routes/web.rs`.
- Un seeder o un test que toque filas de inquilino sin tener uno necesita `kore_tenancy::central`.
- `crate::models::{MxState, MxPostalCode}` están en `kore_mx`, y `amount::in_words(&x, "PESOS", "M.N.")` es `kore_mx::amount_in_words(&x, &Currency::MXN)`.
- `crate::core::contracts::files`, `crate::models::Media` y `crate::modules::files::events::FileStored` están en `kore_files`. `FileOwner::user(id)` es `user.file_owner()`, y `NewFile { .. }`, `NewFile::from_upload` o `from_bytes`.
- Para auditar un modelo, `kore_audit::audited!` sustituye a `impl Audited` y a los tres listeners. `crate::models::Activity` está en `kore_audit`, y `Activity::record` recibe `Option<Causer>`.
- `storage/app/public` y `storage/app/private` tienen que existir: ahora están en el repositorio. En un volumen de Docker que ya existía hay que crearlas (`docs/ops/upgrading.md`).
- `crate::core::contracts::backups::Backups` es `kore_backup::status()`.
- `crate::models::{HealthCheckResult, HealthStatus}` están en `kore_health`. `crate::core::alerts` ya no existe: para avisar a operaciones, escribe un `Mailable` propio.
- Una comprobación propia implementa `kore_health::Check` y se añade con `app.health_checks().add(…)`.
- Tablas y columnas nuevas: `received_webhooks`, `webhook_deliveries.claim`, `media.thumbnails` y `media.missing_at`.
- Variables nuevas, todas con valor por defecto: `WEBHOOKS_RETRY_JITTER`, `WEBHOOKS_RETRY_AFTER_MAX`, `WEBHOOKS_NO_RETRY_STATUSES`, `WEBHOOKS_DISPATCH_CONCURRENCY`, `WEBHOOKS_PROCESS_TIMEOUT`, `FILES_IMAGE_MAX_PIXELS`, `FILES_IMAGE_MAX_MEMORY_MB`, `AUDIT_ENABLED`, `AUDIT_RETENTION_DAYS`, `BACKUP_SOURCES`, `BACKUP_KEEP_*`, `BACKUP_DUMP_TIMEOUT_MINUTES`, `HEALTH_ENABLED`, `HEALTH_ALERT_*`, `HEALTH_CHECK_TIMEOUT_SECONDS`, `HEALTH_HISTORY_DAYS` y `HEALTH_DISK_*`.
