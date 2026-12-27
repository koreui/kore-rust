# Despliegue

`compose.prod.yaml` levanta la aplicación, un worker, la agenda, PostgreSQL y Redis en un servidor. Sólo publica `127.0.0.1:8000`; delante va un proxy con TLS.

```text
Internet ─ proxy (TLS) ─ 127.0.0.1:8000 ─ app ─┬─ postgres
                                    worker ────┤
                                    scheduler ─┴─ redis
```

## Primer despliegue

Hace falta Docker con Compose, un dominio y un proxy.

```bash
git clone https://github.com/koreui/kore-rust.git /opt/kore-rust && cd /opt/kore-rust
cp .env.example .env && chmod 600 .env
```

Rellena en `.env`:

```ini
APP_NAME="Mi aplicación"
APP_URL=https://ejemplo.com

# openssl rand -hex 32. En hexadecimal, porque van dentro de una URL
POSTGRES_PASSWORD=
REDIS_PASSWORD=

SESSION_ENCRYPT=true
LOG_LEVEL=info

MAIL_MAILER=smtp

# openssl rand -hex 32
HEALTH_SECRET_TOKEN=
HEALTH_NOTIFICATION_MAIL=ops@ejemplo.com

BACKUP_ENABLED=true
BACKUP_DISKS=local,s3
BACKUP_ARCHIVE_PASSWORD=
```

Compose fija el entorno de producción, la base, Redis y los logs en JSON; lo que diga el `.env` sobre eso no cuenta. Construye la imagen, genera la clave y ponla en `APP_KEY`:

```bash
docker compose -f compose.prod.yaml build migrate
docker run --rm kore-rust:latest key:generate --show
```

Arranca y crea el primer superadministrador, después de registrarte en la web:

```bash
docker compose -f compose.prod.yaml up -d --wait app
docker compose -f compose.prod.yaml up -d
docker compose -f compose.prod.yaml exec app ./kore-rust users:promote tu@correo.com
```

No ejecutes el seeder: crea cuentas con contraseña conocida.

## El proxy

Tiene que pasar `Host`, `X-Forwarded-For` y `X-Forwarded-Proto`. Con nginx:

```nginx
location / {
    proxy_pass http://127.0.0.1:8000;
    proxy_set_header Host $host;
    proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
    proxy_set_header X-Forwarded-Proto $scheme;
    proxy_set_header X-Forwarded-Host $host;
    client_max_body_size 60m;
}
```

La aplicación confía en quien la llama (`TRUSTED_PROXIES=*`) porque su puerto sólo existe en el propio servidor. Si lo publicas en otra interfaz, pon ahí las redes de tus proxies: con `*`, cualquiera podría falsear su IP y saltarse los límites de peticiones.

Las cabeceras de seguridad y la CSP las pone la aplicación; no las repitas en el proxy.

## Nueva versión

```bash
git pull
docker compose -f compose.prod.yaml build migrate
docker compose -f compose.prod.yaml up -d
```

`migrate` se ejecuta antes que los demás: si falla, siguen los contenedores antiguos. Una migración tiene que convivir unos segundos con el código anterior, así que borrar una columna se hace en dos versiones.

Para etiquetar cada versión, exporta `KORE_VERSION` antes de construir y arrancar. Volver a la anterior es arrancar con su etiqueta, pero la base no retrocede.

## PDF

`PDF_ENABLED=true` y `GOTENBERG_URL=http://gotenberg:3000` en `.env`, y arranca con `--profile pdf`.

## Comprobar

```bash
docker compose -f compose.prod.yaml ps
docker compose -f compose.prod.yaml exec app ./kore-rust about
curl -H "X-Secret-Token: $HEALTH_SECRET_TOKEN" https://ejemplo.com/health/json
```

`about` dice si las copias van cifradas y si hay DSN de Sentry. Las comprobaciones de la agenda y la cola tardan un minuto en pasar a `ok`.

## Límites

Cada servicio tiene un tope de memoria en `compose.prod.yaml`; ajústalos a tu servidor. Redis descarta lo que caduca (caché y sesiones) cuando se llena, nunca trabajos de la cola.

Los archivos subidos y las copias locales están en el volumen `storage`. Está en la misma máquina que la base: añade un disco remoto a `BACKUP_DISKS`.
