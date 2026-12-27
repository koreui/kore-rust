# Devices

Inventario de los aparatos que usan la API: uno por usuario y `device_id`. Permite verlos, cerrar la sesión de uno, guardar su token de push y exigir una versión mínima de la app.

## Activar

`DEVICES_ENABLED=true`. Las rutas necesitan además `API_ENABLED=true`. Con el módulo apagado no hay rutas, comando, agenda ni registro, y el corte por versión deja pasar a todos; la tabla `devices` existe siempre.

| Variable | Por defecto | Qué controla |
|---|---|---|
| `DEVICES_MIN_APP_VERSION` | 0.0.0 | Versión mínima de la app; `0.0.0` no corta a nadie |
| `DEVICES_STALE_AFTER_DAYS` | 180 | Días sin volver a entrar tras los que se revoca |
| `DEVICES_PRUNE_AFTER_DAYS` | 90 | Días que se conserva un dispositivo revocado |
| `DEVICES_PLATFORMS` | ios,android,web,cli | Plataformas que se guardan; una distinta se deja vacía y no impide entrar |

## Alta y baja

Devices escucha los eventos de Auth:

- `ApiTokenIssued` con `device_id` crea el dispositivo o actualiza el que había, aunque estuviera revocado. Sin `device_id` no registra nada.
- `ApiTokenIssued` de una renovación pasa el dispositivo al token nuevo.
- `ApiTokenRevoked` revoca el dispositivo de ese token, o todos los del usuario si no trae token.

`last_seen_at` cambia al entrar, al renovar el token y al guardar el token de push, no en cada petición.

## Rutas

Bajo `/api/v1`, con token y sin scopes: cada quien ve sólo lo suyo, y un dispositivo ajeno responde 404.

| Ruta | Qué hace |
|---|---|
| `GET /devices` | Listado por cursor; `current` marca el que hace la petición |
| `PUT /devices/current/push-token` | Guarda `push_token` en el dispositivo del token en uso; 404 si no tiene uno activo |
| `DELETE /devices/{uuid}` | Lo revoca y borra su token |

El token de push no se publica en ninguna respuesta. Para enviar avisos se resuelve `core::contracts::push::PushTokenDirectory`, que devuelve los de los dispositivos activos, sin repetir.

## Versión mínima

```rust
route.get("/orders", orders::index).middleware(minimum_client_version);
```

`crate::core::client_version::minimum_client_version` compara `X-App-Version` con el mínimo y responde 426 `upgrade_required` si es menor. Sin cabecera, pasa. Ninguna ruta lo trae puesto: ponlo en las de tu dominio y no en el login, para que una app vieja pueda avisar de que hay que actualizar.

El orden es el de `version_compare()` de PHP, no semver: `2.0` es menor que `2.0.0`.

## Limpieza

`devices:cleanup [--dry-run]`, cada día a las 04:00: revoca los abandonados, borra los tokens de los revocados y los caducados de cualquier dispositivo, y purga los revocados que cumplieron su plazo.

## Diferencias con kore-laravel

- Renovar el token conserva el dispositivo. En kore-laravel queda revocado, porque la renovación emite el token nuevo sin `device_id` y retira el anterior.
- El middleware es una función, no el alias `devices.version`.
- Los plazos y las plataformas también se cambian por variable de entorno.
