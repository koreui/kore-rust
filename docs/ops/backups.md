# Copias de seguridad

Una copia es un zip con el volcado de la base (`db-dumps/database.sql`) y los discos locales (`storage/app/private` y `storage/app/public`). Lo que esté en S3 no entra: protégelo con el versionado del bucket. Las variables y la agenda, en [el módulo Backup](../modules/backup.md).

En producción:

- Pon `BACKUP_ARCHIVE_PASSWORD` y guárdala fuera del servidor. Sin ella las copias no se pueden abrir, y las antiguas siguen usando la que tenían. Los nombres de los archivos no se cifran.
- Guarda también `APP_KEY`: los secretos cifrados de la base (2FA, webhooks) no se leen con otra.
- Añade un disco remoto: `BACKUP_DISKS=local,s3`.

## Restaurar

Ensáyalo antes de necesitarlo. Los pasos son para `compose.prod.yaml`, desde la carpeta del proyecto.

```bash
alias dc='docker compose -f compose.prod.yaml'
```

1. Elige la copia y sácala. Si está en S3, descárgala del bucket.

```bash
dc exec app ./kore-rust backup:list
dc cp "app:/app/storage/app/private/<carpeta>/<fecha>.zip" copia.zip
```

2. Ábrela con `7z` (paquete `7zip`); `unzip` no entiende AES. Pide la contraseña.

```bash
7z x copia.zip -orestore
```

3. Para la aplicación y guarda el estado actual, por si la copia no era la buena.

```bash
dc stop app worker scheduler
dc exec postgres pg_dump -U kore_rust kore_rust > antes-de-restaurar.sql
```

4. Restaura la base en una vacía.

```bash
dc exec postgres dropdb -U kore_rust kore_rust
dc exec postgres createdb -U kore_rust kore_rust
dc exec -T postgres psql -U kore_rust -d kore_rust --set ON_ERROR_STOP=1 --single-transaction --quiet < restore/db-dumps/database.sql
```

5. Restaura los archivos.

```bash
dc run --rm --no-deps -T --entrypoint tar app -xf - -C /app/storage/app < <(tar -cf - -C restore/storage/app .)
```

6. Arranca y comprueba. `migrate` aplica lo que le falte a la copia.

```bash
dc up -d
dc exec app ./kore-rust health:check
```

7. Borra `restore/`, `copia.zip` y `antes-de-restaurar.sql`: contienen la base sin cifrar.
