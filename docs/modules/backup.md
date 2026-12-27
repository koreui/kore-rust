# Backup

Copia la base de datos y los archivos locales a uno o varios discos. Cómo restaurar: [`ops/backups.md`](../ops/backups.md).

## Activar

`BACKUP_ENABLED=true`. Apagado, no existen los comandos, ni la agenda, ni la comprobación de `/health`.

| Variable | Por defecto | Qué controla |
| --- | --- | --- |
| `BACKUP_NAME` | `APP_NAME` | La carpeta de las copias en cada disco |
| `BACKUP_DISKS` | `local` | Los destinos, separados por comas |
| `BACKUP_ARCHIVE_PASSWORD` | | Cifra el zip con AES-256. Sin ella, no se cifra |
| `BACKUP_NOTIFICATION_MAIL` | `MAIL_FROM_ADDRESS` | Quién recibe los avisos |
| `BACKUP_MAX_AGE_DAYS` | 1 | Edad a partir de la que avisa `backup:monitor` |
| `BACKUP_MAX_MEGABYTES` | 5000 | Tamaño total por disco |
| `BACKUP_PG_DUMP_BINARY` | `pg_dump` | No puede ser de una versión anterior a la del servidor |

## Comandos

| Comando | Agenda (UTC) | Qué hace |
| --- | --- | --- |
| `backup:clean` | 01:00 | Borra las que sobran |
| `backup:run` | 02:00 | Hace la copia. `--only-db`, `--only-files`, `--only-to-disk=` |
| `backup:monitor` | 03:00 | Avisa si falta una reciente u ocupan demasiado; devuelve 1 |
| `backup:list` | | Las que hay en cada disco |

Los tres primeros mandan un correo al terminar, salvo con `--disable-notifications`.

Se conservan todas las de 7 días, una diaria durante 16 días más, una semanal durante 8 semanas, una mensual durante 4 meses y una anual durante 2 años. La más reciente no se borra nunca.

## Diferencias con kore

- El volcado es de PostgreSQL. La conexión tiene que estar en `DATABASE_URL`.
- La contraseña de la base va en el entorno de `pg_dump`, no en un archivo ni en sus argumentos.
- El nombre del zip está en UTC.
