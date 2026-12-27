# Webhooks

Avisa por HTTP a otros sistemas de lo que ocurre aquí, y verifica los avisos que llegan firmados. La firma es la de kore-laravel, así que una instalación de cada uno puede hablar con la otra.

## Activar

`WEBHOOKS_ENABLED=true`. Con el módulo apagado no hay rutas, comandos, agenda ni entregas, y `webhook_signed` responde 404; las tablas y el permiso `webhooks.manage` existen siempre.

| Variable | Por defecto | Qué controla |
|---|---|---|
| `WEBHOOKS_TIMEOUT` | 10 | Segundos para la respuesta completa |
| `WEBHOOKS_CONNECT_TIMEOUT` | 5 | Segundos para conectar |
| `WEBHOOKS_MAX_ATTEMPTS` | 6 | Intentos por entrega, contando el primero |
| `WEBHOOKS_DISPATCH_BATCH` | 100 | Entregas vencidas por pasada |
| `WEBHOOKS_PRUNE_DAYS` | 30 | Días que se guardan las entregas cerradas |
| `WEBHOOKS_TOLERANCE` | 300 | Ventana de la firma, en segundos y en ambos sentidos |
| `WEBHOOKS_INBOUND_SECRET` | | Secreto de los webhooks que se reciben |
| `WEBHOOKS_REQUIRE_HTTPS` | true | Exige `https` salvo con `APP_ENV=local` |
| `WEBHOOKS_ALLOW_PRIVATE_NETWORKS` | false | Permite destinos de la red interna |

El catálogo de eventos, los pasos de espera (1 m, 5 m, 30 m, 2 h y 12 h) y la longitud máxima del error son constantes de `src/config/webhooks.rs`.

## Publicar un evento

1. Añade `("orders.order.created", "Se creó un pedido")` a `EVENTS`.
2. Publica dentro de la transacción que cambia los datos:

```rust
let publisher = laravel::resolve::<dyn WebhookPublisher>().await?;
publisher.publish("orders.order.created", json!({ "id": order.id })).await?;
```

Se escribe una fila en `webhook_deliveries` por endpoint activo y suscrito. Si la transacción se revierte, no sale nada; si se confirma, la cola hace el primer intento. Con el módulo apagado el contrato no se puede resolver, así que un listener comprueba antes `toggles().webhooks`, como el de `ApiTokenIssued`, que publica `auth.api_token.issued`.

## La petición

`POST` con cuerpo `{id, event, created_at, attempt, data}` y estas cabeceras:

| Cabecera | Contenido |
|---|---|
| `X-Kore-Signature` | `t=<epoch>,v1=<hex>`: HMAC-SHA256 de `"{t}.{cuerpo}"` |
| `X-Kore-Event` | El evento |
| `X-Kore-Delivery` | El UUID de la entrega, igual en todos los reintentos: sirve para descartar duplicados |

Un 2xx cierra la entrega. Cualquier otra respuesta, incluida una redirección, cuenta como fallo.

| Estado | Significado |
|---|---|
| `pending` | Sin intentar |
| `failed` | Falló y se reintentará en `next_attempt_at` |
| `delivered` | Entregada |
| `exhausted` | Sin más intentos, o el endpoint estaba apagado. Se puede reintentar a mano |

## Rutas y comandos

Todo bajo `/webhooks`, con sesión, correo verificado y `webhooks.manage`: listado, alta, detalle con las 50 últimas entregas, edición, borrado, rotación del secreto y reintento. El secreto se cifra en la base y se enseña una sola vez, al crearlo o rotarlo.

| Comando | Agenda | Opciones |
|---|---|---|
| `webhooks:dispatch` | Cada minuto | `--limit`, `--dry-run` |
| `webhooks:prune` | 04:45 | `--days`, `--dry-run` |

## Recibir webhooks

```rust
route.post("/hooks/orders", orders::hook).middleware(webhook_signed);
```

`crate::core::webhooks::webhook_signed` responde 404 sin secreto y 401 si la firma falta, no corresponde al cuerpo exacto o está fuera de la ventana. La comparación es en tiempo constante. No recuerda entregas ya vistas: usa `X-Kore-Delivery` si repetir el efecto es un problema.

## Destinos internos (SSRF)

Se rechazan las direcciones privadas, de loopback, de enlace local, CGNAT, reservadas y de multidifusión, en IPv4, IPv6 e IPv4 dentro de IPv6 (mapeada, NAT64 y 6to4). Se comprueba al guardar y al conectar: el cliente sólo usa las direcciones que acaba de validar, no sigue redirecciones e ignora los proxies del entorno. Con `WEBHOOKS_ALLOW_PRIVATE_NETWORKS=true` no se aplica nada de esto.

## Diferencias con kore

- La comprobación del destino se repite en la propia conexión, por lo que cambiar el DNS después de guardar no la evita.
- Cada entrega se reserva antes de enviarse para que la cola y `webhooks:dispatch` no la manden dos veces a la vez. Si el proceso muere a medias, se reintenta a los 5 minutos.
- El middleware es una función, no un alias de texto.
