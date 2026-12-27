# Health

Comprueba que lo que rodea a la aplicación funciona. No tiene toggle.

| Comprobación | Falla cuando |
| --- | --- |
| `Database` | No responde a una consulta |
| `Cache` | No devuelve lo que se guarda |
| `UsedDiskSpace` | Pasa del 90 %; avisa desde el 70 % |
| `Schedule` | La agenda lleva más de 5 minutos sin correr |
| `Queue` | Ningún worker atiende la cola desde hace más de 5 minutos |
| `Backups` | Con `BACKUP_ENABLED`: la última copia tiene más de 25 horas |

## Rutas

| Ruta | Para quién |
| --- | --- |
| `/up` | El balanceador. Sólo dice que el servidor responde |
| `/health` | El superadministrador |
| `/health/json` | Un monitor, con `X-Secret-Token: $HEALTH_SECRET_TOKEN`. Sin token configurado, 403 |

Las dos últimas enseñan la última pasada; con `?fresh=1` la repiten. `/health/json` responde 200 aunque algo falle: hay que mirar el `status` de cada comprobación (`ok`, `warning`, `failed`, `crashed`).

## Agenda y comandos

`health:check` corre cada minuto y guarda el resultado cinco días. Con `HEALTH_NOTIFICATION_MAIL`, avisa de los problemas como mucho una vez por hora. `--fail-command-on-failing-check` devuelve 1 si algo falla.

`health:schedule-check-heartbeat`, también cada minuto, apunta el latido de la agenda y encola el de los workers.

Si se para la agenda, nadie ejecuta `health:check` y no sale ningún aviso. Para eso está `SCHEDULE_HEARTBEAT_URL`: cada latido visita esa dirección, y un servicio externo avisa cuando dejan de llegar.

## Diferencias con kore

- La comprobación de la cola es nueva: en kore, un worker caído no se notaba.
- `/health` es una página de la aplicación, no la del paquete de Spatie. `/health/json` conserva su formato.
