# Notifications

Avisos a los usuarios por bandeja, correo y push, según lo que cada quien elija por categoría.

## Activar

`NOTIFICATIONS_ENABLED=true`. La API necesita además `API_ENABLED=true`, y el push, `DEVICES_ENABLED=true`. Con el módulo apagado no hay rutas, campana, comando, agenda ni avisos; las tablas existen siempre.

| Variable | Por defecto | Qué controla |
|---|---|---|
| `NOTIFICATIONS_PRUNE_DAYS` | 90 | Días que se conserva un aviso desde que se leyó |
| `NOTIFICATIONS_BELL_POLL_SECONDS` | 30 | Cada cuánto se refresca la campana; `0` lo apaga |

## Avisar

```rust
let notifier = laravel::resolve::<dyn Notifier>().await?;

notifier
    .notify(user.id, NotificationPayload {
        category: NotificationCategory::Activity,
        url: Some("/orders/7".into()),
        ..NotificationPayload::new("Pedido enviado", "Tu pedido va en camino.")
    })
    .await?;
```

`notify_many` avisa a varios; ignora los ids repetidos y los que no existen. Con el módulo apagado el contrato no se puede resolver, así que un listener comprueba antes `toggles().notifications`.

La bandeja se escribe en el momento. El correo y el push salen por la cola, así que hace falta `queue:work`.

## Categorías y canales

| Categoría | Bandeja | Correo | Push |
|---|---|---|---|
| `system` | sí | sí | no |
| `account` | sí | sí | no |
| `activity` | sí | no | no |

Son los valores de quien no ha elegido nada (`default_channels`, en `src/config/notifications.rs`). `mail: false` o `push: false` en el aviso apagan ese canal aunque la persona lo quiera. Para añadir una categoría, añade la variante a `NotificationCategory` y el compilador pide lo demás.

**Push**: el canal sólo escribe una línea en el log, con cuántos dispositivos recibirían el aviso y sin tokens ni cuerpo. Para enviar de verdad, conecta el proveedor en `Push::send` (`src/modules/notifications/messages.rs`).

Al emitirse un token de API, su dueño recibe un aviso de `account` sin push.

## Rutas y comandos

Con sesión y correo verificado:

| Ruta | Qué hace |
|---|---|
| `GET /notifications` | Bandeja, con `?category=` y `?unread=1` |
| `GET /notifications/bell` | Contador y últimos cinco, para refrescar la campana |
| `POST /notifications/{id}/read` y `POST /notifications/read-all` | Marcar como leídas |
| `GET` y `PUT /notifications/preferences` | Preferencias |

Con token, sin scopes, bajo `/api/v1/me`:

| Ruta | Qué hace |
|---|---|
| `GET /notifications` | Listado por cursor con los mismos filtros; `meta.unread_count` trae el contador |
| `POST /notifications/{id}/read` y `POST /notifications/read-all` | Marcar como leídas |
| `GET` y `PUT /notification-preferences` | Preferencias; el `PUT` cambia una categoría y exige los tres canales |

Un aviso ajeno responde 404.

`notifications:prune [--days=N] [--dry-run]`, cada día a las 04:45, borra los leídos hace más de N días. Los no leídos no caducan.

## Diferencias con kore-laravel

- Las categorías son un enum y no un archivo de configuración: una mal escrita no compila.
- El correo y el push van por la cola; kore-laravel los manda dentro de la petición.
- La tabla `notifications` tiene columnas propias (`user_id`, `category`, `title`...) en lugar del JSON polimórfico de Laravel, y el filtro por categoría no busca dentro de un JSON.
- Los filtros de la página se llaman como los de la API (`category`, `unread`), no `categoria` y `sin_leer`.
