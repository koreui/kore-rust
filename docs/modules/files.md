# Files

Guarda archivos por hueco (*slot*): subir otro al mismo hueco archiva el anterior como versión. Es la librería `kore-files-rust`, cuyo README describe el contrato `FileStore`, los comandos y los límites. Aquí están el avatar, el borrado de los archivos de una cuenta, la carpeta del inquilino y el componente de subida.

## Activación y variables

`FILES_ENABLED` (apagado por defecto) registra el contrato, las rutas, los comandos y la agenda. La tabla `media` existe siempre.

| Variable | Por defecto | Qué hace |
| --- | --- | --- |
| `FILES_DISK` | `local` | Disco de los archivos privados |
| `FILES_PUBLIC_DISK` | `public` | Disco de los huecos `public()` |
| `FILES_STAGING_DISK` | `local` | Disco de paso mientras se sincroniza |
| `FILES_SYNC` | `false` | Sube en cola del disco de paso al de destino. Enciéndelo con `FILES_DISK=s3` |
| `FILES_COMPRESSION` | `false` | Comprime en cola JPEG, PNG y PDF |
| `FILES_IMAGE_QUALITY` | `85` | Calidad JPEG, de 1 a 100. También la de las miniaturas |
| `FILES_IMAGE_MAX_PIXELS` | `40000000` | Una imagen mayor no se comprime ni tiene miniaturas |
| `FILES_IMAGE_MAX_MEMORY_MB` | `256` | Memoria de una imagen decodificada, por trabajo simultáneo |
| `FILES_GHOSTSCRIPT_BINARY` | `gs` | Si no está instalado, los PDF quedan en `skipped` |
| `FILES_TMP_DIR` | el del sistema | Temporales de la compresión de PDF |
| `FILES_URL_TTL_MINUTES` | `30` | Vida mínima de las URL firmadas; pueden durar hasta la mitad más |
| `FILES_THROTTLE` | `600` | Peticiones por minuto e IP a `/files/…` |
| `FILES_MAX_UPLOAD_KB` | `51200` | Tope para cualquier archivo; cada pantalla puede exigir menos |

Las miniaturas, la compresión y la sincronización necesitan un trabajador de cola.

## Uso

```rust
use kore_files::{FileOwner, FileSlot, FileStore, NewFile};

let slot = FileSlot::new("contrato").key("anio", "2026");
let owner = FileOwner::new("customer", customer.id);

files.store(&owner, NewFile::from_upload(&input.file), &slot, actor.id).await?;
files.current(&owner, &slot).await?;
files.history(&owner, &slot).await?;
```

- El hueco lo forman el dueño, la colección, las claves (sin importar su orden) y si es público.
- `current_for` devuelve el vigente de muchos dueños, con su URL y sus miniaturas, en una consulta: úsalo en listados.
- `archive` retira el archivo y lo conserva; `delete` borra la fila y el fichero.
- Con `NewFile::from_bytes` o `from_path`, el tipo debe ser el detectado (`UploadedFile::content_type()`), no el que declara el navegador.
- La librería no autoriza: hazlo con la policy del dueño antes de guardar o de emitir una URL.
- Al borrar a un dueño, un listener de `Deleted<Modelo>` con `at_dispatch` llama a `delete_for`, para que los dos borrados se confirmen juntos. El de las cuentas está en `src/modules/users/listeners.rs`.

En Vue, `SlotUpload` (`@/components/SlotUpload.vue`) sube con `POST` en el campo `file` y retira con `DELETE` sobre la misma URL. El ejemplo completo es el avatar: `src/modules/users/avatar.rs`.

## Miniaturas

Se definen en `src/config/files.rs` y se registran por colección en `src/app.rs`, con `.thumbnails(…)`. Mientras una no existe, o si el archivo no es JPEG ni PNG, su URL es la del original. Después de declarar una nueva, `files:thumbnails` genera las de los archivos que ya había.

## Rutas y comandos

- `GET /files/{file}` y `GET /files/{file}/thumbnails/{thumbnail}`: exigen firma válida, no sesión. En un disco local entregan el fichero; en uno remoto redirigen a su URL temporal.
- `POST` y `DELETE /users/{user}/avatar`: foto de perfil, con el permiso de editar a ese usuario. PNG, JPG o WebP de hasta 2 MB.

| Comando | Agenda | Qué hace |
| --- | --- | --- |
| `files:cleanup --days=30 [--dry-run]` | 04:30 | Borra las versiones archivadas hace más de N días |
| `files:retry [--missing]` | cada hora | Vuelve a encolar lo que quedó a medias |
| `files:thumbnails` | no | Encola las miniaturas que falten |
| `files:orphans [--delete]` | no | Lista los ficheros sin fila; sólo los borra con `--delete` |

## Estados

- `compression_status`: `pending`, `done`, `failed`, `skipped`. El original sólo se sustituye por uno más pequeño. Con la compresión apagada, `skipped`.
- `sync_status`: `local`, `synced`, `failed`. La copia local se borra después de comprobar el tamaño de la remota y de actualizar la fila; si falla, se sigue sirviendo desde el disco de paso.

## Diferencias con kore-laravel

- **Tabla propia** en lugar de `spatie/laravel-medialibrary`: versión, vigencia y estados son columnas, no JSON.
- **Subidas simultáneas**: un bloqueo por hueco y un índice único impiden dos versiones vigentes o dos números iguales. En kore-laravel podían coincidir.
- **WebP, GIF y AVIF no se comprimen**: el crate `image` sólo escribe WebP sin pérdida, y recodificar una animación la reduce a un fotograma.
- **HTML, SVG y XML se descargan** en vez de abrirse, porque podrían ejecutar scripts en el dominio de la aplicación.
- La URL firmada incluye la fecha de modificación, para que el navegador no muestre la copia anterior a la compresión.
- Los límites que en kore-laravel se editaban en `config/files.php` son variables de entorno.
- Al borrar una cuenta, un listener borra sus archivos; en kore-laravel lo hacía el paquete.
