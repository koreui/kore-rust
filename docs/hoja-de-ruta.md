# Hoja de ruta

Las funciones de kore-laravel están portadas. Queda lo que no se ha probado contra servicios reales y lo que no se cubre.

## Por comprobar en real

- Login con Google y GitHub: necesita credenciales.
- Archivos en S3 y compresión de PDF con Ghostscript.
- PDF con Gotenberg.
- Envío de correo por SMTP o un proveedor.
- Sentry y un destino de OpenTelemetry.
- Los workflows de GitHub Actions.

## Sin cubrir

- Inquilinos con una base de datos cada uno: qué haría falta, en [`modules/tenancy.md`](modules/tenancy.md).
- Envío de push: como en kore-laravel, el canal sólo deja una línea en el log.
- Compresión de WebP, GIF y AVIF.
- Flujos sin test E2E: la lista está en `tests/e2e/FLUJOS.md`.
