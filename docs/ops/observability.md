# Observabilidad

| Pregunta | Dónde |
| --- | --- |
| ¿Está viva? | `/up` |
| ¿Funciona lo que la rodea? | `/health` y `/health/json`: [módulo Health](../modules/health.md) |
| ¿Qué ha fallado? | Sentry |
| ¿Se ejecutó la agenda? | Monitores de Sentry y `SCHEDULE_HEARTBEAT_URL` |
| ¿Qué va lento? | Trazas de OpenTelemetry |
| ¿Qué pasó? | Logs |

## Errores

Con `SENTRY_DSN`, cada error que la aplicación reporta llega a Sentry con su traza, desde la web, la cola y la consola. No se envían datos personales. Cada tarea de la agenda avisa al terminar, así que Sentry echa en falta la que no se ejecuta o se cuelga. Sin DSN no se envía nada.

`SENTRY_ENVIRONMENT` es por defecto `APP_ENV`, y `SENTRY_RELEASE`, la versión de `Cargo.toml`.

## Rendimiento

Kore Rust no tiene un panel como Pulse. Lo que Pulse muestra —peticiones, consultas, trabajos y llamadas lentas— ya lo exporta el framework como trazas de OpenTelemetry, con el recorrido completo de cada petición y sin escribir en la base de la aplicación:

```ini
OTEL_EXPORTER_OTLP_ENDPOINT=http://colector:4318
OTEL_TRACES_SAMPLER=parentbased_traceidratio
OTEL_TRACES_SAMPLER_ARG=0.1
```

Sirve cualquier destino que hable OTLP por HTTP: Grafana Tempo, Jaeger o el propio Sentry, cuyas variables están en `.env.example`. Por eso las trazas no pasan por el SDK de Sentry: duplicarlas costaría dos veces.

A cambio, hace falta ese destino: sin él no hay métricas.

## Logs

`LOG_FORMAT=json` escribe una línea por entrada; la imagen ya lo trae. Salen por stderr y los recoge Docker, que los rota (50 MB por servicio).

```bash
docker compose -f compose.prod.yaml logs -f app
docker compose -f compose.prod.yaml logs --no-log-prefix app | jq 'select(.level == "ERROR")'
```

Cada petición a la API deja una línea en el target `api`, con método, ruta, IP, estado y duración. Toda respuesta lleva `X-Request-Id`, que sirve para buscarla.

`LOG_LEVEL=info,laravel::request=debug` sube el nivel de una parte.

## Limpieza

La agenda borra cada día los lotes terminados (`queue:prune-batches`) y los trabajos fallidos y workflows de más de una semana (`queue:flush` y `workflow:prune`). `cargo run -- schedule:list` enseña todas las tareas.
