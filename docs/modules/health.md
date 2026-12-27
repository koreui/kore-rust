# Health

Comprueba que lo que rodea a la aplicación funciona. Es la librería `kore-health-rust`, cuyo README explica cómo añadir una comprobación propia. Aquí están la página `/health` y la comprobación `Backups`, que se registran en `src/modules/health`.

| Variable | Por defecto | Qué controla |
| --- | --- | --- |
| `HEALTH_ENABLED` | `true` | Apagada no hay `/health/json`, comandos ni agenda. `/health` sigue y comprueba al pulsar el botón |
| `HEALTH_SECRET_TOKEN` | | Lo que un monitor manda en `X-Secret-Token` |
| `HEALTH_NOTIFICATION_MAIL` | | A quién se avisa. Sin él, no se avisa |
| `HEALTH_ALERT_EVERY_MINUTES` | 60 | Cada cuánto se repite el aviso, como mucho |
| `HEALTH_ALERT_FILE` | `storage/app/health-alert` | Dónde apunta cada servidor su último aviso |
| `SCHEDULE_HEARTBEAT_URL` | | Se visita con cada latido de la agenda |
| `HEALTH_CHECK_TIMEOUT_SECONDS` | 10 | Lo que puede tardar una comprobación |
| `HEALTH_HISTORY_DAYS` | 5 | Lo que se guarda el historial |
| `HEALTH_DISK_WARNING_PERCENT` | 70 | A partir de aquí, el disco avisa |
| `HEALTH_DISK_FAILURE_PERCENT` | 90 | A partir de aquí, falla |

| Comprobación | Falla cuando |
| --- | --- |
| `Database` | No responde a una consulta |
| `Cache` | No devuelve lo que se guarda |
| `UsedDiskSpace` | El disco pasa del límite |
| `Schedule` | La agenda lleva más de 5 minutos sin correr |
| `Queue` | Ningún worker atiende la cola desde hace más de 5 minutos |
| `Backups` | Con `BACKUP_ENABLED`: a algún disco le falta una copia completa reciente, con el mismo criterio que `backup:monitor` |

## Rutas

| Ruta | Para quién |
| --- | --- |
| `/up` | El balanceador. Sólo dice que el servidor responde |
| `/health` | El superadministrador |
| `/health/json` | Un monitor, con `X-Secret-Token: $HEALTH_SECRET_TOKEN`. Sin token configurado, 403 |

Las dos últimas enseñan la última pasada; con `?fresh=1` la repiten. `/health/json` responde 200 aunque algo falle: hay que mirar el `status` de cada comprobación (`ok`, `warning`, `failed`, `crashed`). No usa sesión y responde aunque la base esté caída.

## Agenda y comandos

`health:check` corre cada minuto, guarda el resultado y avisa de los problemas, también con la base o la caché caídas. `--fail-command-on-failing-check` devuelve 1 si algo falla.

`health:schedule-check-heartbeat`, también cada minuto, apunta el latido de la agenda y encola el de los workers.

Si se para la agenda, nadie ejecuta `health:check` y no sale ningún aviso. Para eso está `SCHEDULE_HEARTBEAT_URL`: cada latido visita esa dirección, y un servicio externo avisa cuando dejan de llegar.

## Diferencias con kore-laravel

- La comprobación de la cola es nueva: en kore-laravel, un worker caído no se notaba.
- `/health` es una página de la aplicación, no la del paquete de Spatie. `/health/json` conserva su formato.
