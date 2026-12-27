# Backup

Copia la base de datos y los archivos locales a uno o varios discos. Es la librería `kore-backup-rust`; aquí sólo está la comprobación de `/health` (`src/modules/health`). Cómo restaurar: [`ops/backups.md`](../ops/backups.md).

## Activar

`BACKUP_ENABLED=true`. Apagado, no existen los comandos, ni la agenda, ni la comprobación de `/health`.

| Variable | Por defecto | Qué controla |
| --- | --- | --- |
| `BACKUP_NAME` | `APP_NAME` | La carpeta de las copias en cada disco |
| `BACKUP_DISKS` | `local` | Los destinos, separados por comas |
| `BACKUP_SOURCES` | `storage/app/public,storage/app/private` | Lo que se copia, relativo a la raíz. Si algo no existe, la copia falla |
| `BACKUP_ARCHIVE_PASSWORD` | | Cifra el zip con AES-256. Sin ella, no se cifra |
| `BACKUP_NOTIFICATION_MAIL` | `MAIL_FROM_ADDRESS` | Quién recibe los avisos |
| `BACKUP_MAX_AGE_DAYS` | 1 | Edad a partir de la que avisan `backup:monitor` y `/health`, con una hora de margen |
| `BACKUP_MAX_MEGABYTES` | 5000 | Tamaño total por disco |
| `BACKUP_KEEP_MINIMUM` | 3 | Copias completas que no se borran por tamaño aunque no quepan |
| `BACKUP_KEEP_ALL_DAYS` | 7 | Días en que se conservan todas |
| `BACKUP_KEEP_DAILY_DAYS` | 16 | Después, una por día |
| `BACKUP_KEEP_WEEKLY_WEEKS` | 8 | Después, una por semana |
| `BACKUP_KEEP_MONTHLY_MONTHS` | 4 | Después, una por mes |
| `BACKUP_KEEP_YEARLY_YEARS` | 2 | Después, una por año |
| `BACKUP_DUMP_TIMEOUT_MINUTES` | 60 | Lo que puede tardar el volcado, de 1 a 600 |
| `BACKUP_PG_DUMP_BINARY` | `pg_dump` | No puede ser de una versión anterior a la del servidor |

## Comandos

| Comando | Agenda (UTC) | Qué hace |
| --- | --- | --- |
| `backup:clean` | 01:00 | Borra las que sobran |
| `backup:run` | 02:00 | Hace la copia. `--only-db`, `--only-files`, `--only-to-disk=` |
| `backup:monitor` | 03:30 | Avisa si falta una copia completa reciente u ocupan demasiado; devuelve 1 |
| `backup:list` | | Las que hay en cada disco |

Los tres primeros mandan un correo al terminar, salvo con `--disable-notifications`.

Si un disco falla, siguen con los demás y terminan con error.

Las copias parciales acaban en `-db.zip` o `-files.zip`: no cuentan como recientes y nunca hacen borrar una completa. La completa más reciente no se borra nunca.

## Diferencias con kore-laravel

- El volcado es de PostgreSQL. La conexión tiene que estar en `DATABASE_URL`.
- La contraseña de la base va en el entorno de `pg_dump`, no en un archivo ni en sus argumentos.
- El nombre del zip está en UTC.
