# Files

Guarda archivos por hueco (*slot*): subir otro al mismo hueco archiva el anterior como versión. Los demás módulos usan `core::contracts::files::FileStore`; nunca importan `modules::files`.

## Activación y variables

`FILES_ENABLED` (apagado por defecto) registra el contrato, la ruta y la tarea programada. La tabla `media` existe siempre.

| Variable | Por defecto | Qué hace |
| --- | --- | --- |
| `FILES_DISK` | `local` | Disco de los archivos privados |
| `FILES_PUBLIC_DISK` | `public` | Disco de los huecos `public()` |
| `FILES_STAGING_DISK` | `local` | Disco de paso mientras se sincroniza |
| `FILES_SYNC` | `false` | Sube en cola del disco de paso al de destino. Enciéndelo con `FILES_DISK=s3` |
| `FILES_COMPRESSION` | `false` | Comprime en cola JPEG, PNG y PDF |
| `FILES_IMAGE_QUALITY` | `85` | Calidad JPEG, de 1 a 100 |
| `FILES_GHOSTSCRIPT_BINARY` | `gs` | Si no está instalado, los PDF quedan en `skipped` |
| `FILES_TMP_DIR` | el del sistema | Temporales de la compresión |
| `FILES_URL_TTL_MINUTES` | `30` | Vida de las URL firmadas |
| `FILES_THROTTLE` | `60` | Peticiones por minuto e IP a `/files/{file}` |
| `FILES_MAX_UPLOAD_KB` | `51200` | Tope para cualquier archivo; cada pantalla puede exigir menos |

La compresión y la sincronización necesitan un trabajador de cola.

## Uso

```rust
let slot = FileSlot::new("contrato").key("anio", "2026");
let owner = FileOwner::new("customer", customer.id);

files.store(&owner, file, &slot, actor.id).await?;
files.current(&owner, &slot).await?;
files.history(&owner, &slot).await?;
```

- El hueco lo forman el dueño, la colección, las claves (sin importar su orden) y si es público.
- `current_for` devuelve el vigente de muchos dueños con su URL en una consulta: úsalo en listados.
- `archive` retira el archivo y lo conserva; `delete` borra la fila y el fichero.
- **`NewFile::mime_type` debe ser el tipo detectado** (`UploadedFile::content_type()`), no el que declara el navegador (`client_content_type()`).
- El módulo no autoriza: hazlo con la policy del dueño antes de guardar o de emitir una URL.

En React, `SlotUpload` (`@/components/slot-upload`) sube con `POST` en el campo `file` y retira con `DELETE` sobre la misma URL. El ejemplo completo es el avatar: `src/modules/users/avatar.rs`.

## Rutas y comandos

- `GET /files/{file}`: exige firma válida, no sesión. En un disco local entrega el fichero; en uno remoto redirige a su URL temporal.
- `POST` y `DELETE /users/{user}/avatar`: foto de perfil, con el permiso de editar a ese usuario. PNG, JPG o WebP de hasta 2 MB.
- `files:cleanup --days=30 [--dry-run]`: borra las versiones archivadas hace más de N días. Se programa a diario a las 04:30.

## Estados

- `compression_status`: `pending`, `done`, `failed`, `skipped`. El original sólo se sustituye por uno más pequeño. Con la compresión apagada se queda en `pending`.
- `sync_status`: `local`, `synced`, `failed`. La copia local se borra después de comprobar el tamaño de la remota y de actualizar la fila; si falla, se sigue sirviendo desde el disco de paso.

## Diferencias con kore

- **Tabla propia** en lugar de `spatie/laravel-medialibrary`: versión, vigencia y estados son columnas, no JSON.
- **Subidas simultáneas**: un bloqueo por hueco y un índice único impiden dos versiones vigentes o dos números iguales. En kore podían coincidir.
- **WebP, GIF y AVIF no se comprimen**: el crate `image` sólo escribe WebP sin pérdida, y recodificar una animación la reduce a un fotograma.
- **HTML, SVG y XML se descargan** en vez de abrirse, porque podrían ejecutar scripts en el dominio de la aplicación.
- La URL firmada incluye la fecha de modificación, para que el navegador no muestre la copia anterior a la compresión.
- Los límites que en kore se editaban en `config/files.php` son variables de entorno.
- Al borrar una cuenta, un listener borra sus archivos; en kore lo hacía el paquete.
