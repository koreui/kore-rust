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
