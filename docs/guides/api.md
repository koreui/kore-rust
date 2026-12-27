# La API

Todo está en `/api/v1`. `API_ENABLED=false` la quita entera.

## Contrato

Éxito, con los tipos de `src/core/api.rs`:

```json
{ "data": [], "meta": { "next_cursor": "…", "prev_cursor": null, "per_page": 25 } }
```

Error, escrito siempre por `src/core/errors.rs`:

```json
{ "error": { "code": "validation_failed", "message": "Los datos enviados no son válidos.", "details": { "email": ["…"] } } }
```

Un cliente mira `code`, que es estable; `message` se traduce y puede cambiar.

| Estado | `code` |
| --- | --- |
| 400 | `bad_request` |
| 401 | `unauthenticated` |
| 403 | `forbidden`, `two_factor_required`, `account_not_active` |
| 404 | `not_found` |
| 405 | `method_not_allowed` |
| 409 | `conflict` |
| 422 | `validation_failed`, con `details` por campo |
| 426 | `upgrade_required` |
| 429 | `throttled` |
| 5xx | `server_error`; con `APP_DEBUG=true` añade `debug` |

Los listados van por cursor: `?per_page=` (máximo `API_PER_PAGE_MAX`) y `?cursor=` con el `next_cursor` anterior.

## Autenticación

`POST /api/v1/auth/login` devuelve un token, que se manda en `Authorization: Bearer`. Los detalles, en [el módulo Auth](../modules/auth.md).

## Límites

Por minuto: `API_RATE_LIMIT` en general, `API_AUTH_RATE_LIMIT` en las rutas que reciben credenciales y `API_UPLOADS_RATE_LIMIT` en las de subida. Cada petición deja una línea en los logs, en el target `api`.

## Añadir una ruta

1. El handler en `api.rs`, que devuelve `Data<T>`, `Created` o `NoContent`.
2. La ruta en `api_routes` del módulo.
3. Su documentación, junto al handler:

```rust
/// Lista los pedidos.
#[utoipa::path(get, path = "/orders", tag = "Pedidos",
    params(OrderFilters, PerPage),
    responses((status = 200, description = "Una página", body = Data<Vec<Order>>)))]
pub async fn index(/* … */) {}
```

4. El handler en `#[openapi(paths(...))]` de su `ApiDocs`, y el `api_docs()` del módulo en `src/modules/mod.rs`. Si el módulo tiene toggle, se añade sólo cuando está encendido.

El prefijo, el token y las respuestas 401, 403, 404, 422 y 429 los pone `src/core/openapi.rs`. Una ruta pública declara `security(())`. Los tipos del cuerpo y de la respuesta derivan `ToSchema`; los filtros, `IntoParams`.

`tests/api_docs.rs` falla si una ruta de `/api/v1` no está documentada o si se documenta una que no existe.

## OpenAPI

Con `API_DOCS=true` y sólo para el superadministrador, `/api/docs` es un visor y `/api/docs.json` la especificación. El visor es una página propia: no carga nada de fuera, así que cumple la CSP.

`cargo run -- api:docs --path=openapi.json` la escribe en un archivo, para generar clientes.
