# Webhooks

Avisa por HTTP a otros sistemas de lo que ocurre aquí, y verifica los avisos que llegan firmados. El envío, la firma, los reintentos y la protección SSRF son de la librería `kore-webhooks-rust`, cuyo README describe la petición, los estados y la recepción. Aquí están el catálogo de eventos, la pantalla de administración y el aviso de los tokens de API.

## Activar

`WEBHOOKS_ENABLED=true`. Con el módulo apagado no hay rutas, comandos, agenda ni entregas, y `webhook_signed` responde 404; las tablas y el permiso `webhooks.manage` existen siempre.

| Variable | Por defecto | Qué controla |
|---|---|---|
| `WEBHOOKS_TIMEOUT` | 10 | Segundos para la respuesta completa, de 1 a 240 |
| `WEBHOOKS_CONNECT_TIMEOUT` | 5 | Segundos para conectar |
| `WEBHOOKS_MAX_ATTEMPTS` | 6 | Intentos por entrega, contando el primero |
| `WEBHOOKS_RETRY_JITTER` | 20 | Porcentaje de la espera que se suma al azar |
| `WEBHOOKS_RETRY_AFTER_MAX` | 43200 | Tope en segundos de lo que se respeta `Retry-After` |
| `WEBHOOKS_NO_RETRY_STATUSES` | 410 | Respuestas que cierran la entrega sin más intentos |
| `WEBHOOKS_DISPATCH_BATCH` | 100 | Entregas vencidas por pasada |
| `WEBHOOKS_DISPATCH_CONCURRENCY` | 10 | Destinos que una pasada atiende a la vez |
| `WEBHOOKS_PRUNE_DAYS` | 30 | Días que se guardan las entregas cerradas |
| `WEBHOOKS_TOLERANCE` | 300 | Ventana de la firma, en segundos y en ambos sentidos |
| `WEBHOOKS_INBOUND_SECRET` | | Secreto de `webhook_signed` |
| `WEBHOOKS_PROCESS_TIMEOUT` | 60 | Segundos para procesar un webhook recibido |
| `WEBHOOKS_REQUIRE_HTTPS` | true | Exige `https` salvo con `APP_ENV=local` |
| `WEBHOOKS_ALLOW_PRIVATE_NETWORKS` | false | Permite destinos de la red interna |

## Publicar un evento

1. Añade `("orders.order.created", "Se creó un pedido")` a `EVENTS`, en `src/config/webhooks.rs`.
2. Publica dentro de la transacción que cambia los datos:

```rust
let publisher = laravel::resolve::<dyn WebhookPublisher>().await?;
publisher.publish("orders.order.created", json!({ "id": order.id })).await?;
```

Se escribe una fila en `webhook_deliveries` por endpoint activo y suscrito. Si la transacción se revierte, no sale nada; si se confirma, la cola hace el primer intento. Con el módulo apagado el contrato no se puede resolver, así que un listener comprueba antes `toggles().webhooks`.

El listener de `ApiTokenIssued`, que publica `auth.api_token.issued`, es el ejemplo: corre con `at_dispatch` dentro de la transacción que emite el token, así que si no se puede anotar el aviso tampoco se emite el token.

## Rutas y comandos

Todo bajo `/webhooks`, con sesión, correo verificado y `webhooks.manage`: listado, alta, detalle con las 50 últimas entregas, edición, borrado, rotación del secreto y reintento. El secreto se cifra en la base y se enseña una sola vez, al crearlo o rotarlo. Una entrega que se está enviando en ese momento no se puede reintentar.

| Comando | Agenda | Opciones |
|---|---|---|
| `webhooks:dispatch` | Cada minuto | `--limit`, `--dry-run` |
| `webhooks:prune` | 04:45 | `--days`, `--dry-run` |

## Recibir webhooks

```rust
route.post("/hooks/orders", orders::hook).middleware(kore_webhooks::webhook_signed);
```

Responde 404 sin secreto y 401 si la firma falta, no corresponde al cuerpo exacto o está fuera de la ventana. No recuerda entregas ya vistas. Para guardarlas y procesar cada una sólo una vez, declara el emisor en `src/app.rs` con `WebhooksServiceProvider::receive_from` y monta `kore_webhooks::receive`: lo explica el README de la librería.

## Diferencias con kore-laravel

- La comprobación del destino se repite en la propia conexión, por lo que cambiar el DNS después de guardar no la evita.
- Cada entrega se reserva antes de enviarse para que la cola y `webhooks:dispatch` no la manden dos veces a la vez. Si el proceso muere a medias, se reintenta a los 5 minutos.
- El middleware es una función, no un alias de texto.
