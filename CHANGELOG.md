# Cambios

Formato [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y [versionado semántico](https://semver.org/lang/es/). Cada versión lleva una nota de migración para los proyectos derivados: es lo que leen para actualizarse.

## [Sin publicar]

Primera versión de Ferrum, el sucesor en Laravel Rust de kore-laravel. En qué se aparta de él: `docs/decisiones.md`.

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

- **Webhooks** usa la librería `ferrum-webhooks`:
    - Los reintentos suman hasta un 20 % de espera al azar, respetan `Retry-After` y un 410 cierra la entrega.
    - Una entrega que se está enviando no se puede reintentar a mano.
    - `webhooks:dispatch` atiende varios destinos a la vez.
    - `WEBHOOKS_TIMEOUT` fuera de 1 a 240 segundos impide arrancar.
    - Con el módulo encendido, el token de la API y su aviso se guardan juntos: si el aviso falla, no se emite el token.
- **Inquilinos** usa la librería `ferrum-tenancy`. Fuera de producción, una consulta que alcanza un modelo de inquilino sin filtrar falla con `UnscopedQuery`; se cambia con `TENANCY_GUARD`.
- **Mx** usa la librería `ferrum-mx`:
    - El importe en letra dice «UN PESO» y «UN MILLÓN DE PESOS», no «UN PESOS» ni «UN MILLÓN PESOS».
    - La importación rechaza un archivo cortado o vacío, y al terminar olvida las consultas en caché.

### Migración

- Las librerías están en `ferrum-libs`. Qué hacer antes de desplegar: `docs/ops/upgrading.md`.
- En los modelos de inquilino, cambia `crate::core::tenancy` por `ferrum_tenancy` y `crate::belongs_to_tenant!` por `ferrum_tenancy::belongs_to_tenant!`. `crate::models::{Tenant, Domain}` también están en la librería, y `toggles().tenancy` es `config.section::<ferrum_tenancy::Tenancy>().enabled`.
- Las rutas de inquilino van en `tenant_routes`, en `src/routes/web.rs`.
- Un seeder o un test que toque filas de inquilino sin tener uno necesita `ferrum_tenancy::central`.
- `crate::models::{MxState, MxPostalCode}` están en `ferrum_mx`, y `amount::in_words(&x, "PESOS", "M.N.")` es `ferrum_mx::amount_in_words(&x, &Currency::MXN)`.
- Tablas y columnas nuevas: `received_webhooks` y `webhook_deliveries.claim`.
- Variables nuevas, todas con valor por defecto: `WEBHOOKS_RETRY_JITTER`, `WEBHOOKS_RETRY_AFTER_MAX`, `WEBHOOKS_NO_RETRY_STATUSES`, `WEBHOOKS_DISPATCH_CONCURRENCY` y `WEBHOOKS_PROCESS_TIMEOUT`.
