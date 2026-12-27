# Platform

Ajustes editables, series de folio y features por instalación. No tiene toggle: siempre está encendido.

| Variable | Por defecto | Para qué |
| --- | --- | --- |
| `SETTINGS_CACHE_TTL` | `3600` | Segundos que los ajustes pasan en caché; `0` la desactiva |
| `FEATURE_REPORTS`, `FEATURE_EXPORTS` | `true` | Licencia de la instalación |
| `FEATURE_API_WEBHOOKS` | `false` | Licencia de la instalación |
| `FEATURE_STORE` | `database` | Dónde se guardan las feature flags por usuario |

| Ruta o comando | Qué hace |
| --- | --- |
| `GET /settings` | Pantalla de ajustes. Todas las rutas piden `settings.manage` |
| `PUT /settings` | Guarda todos los valores o ninguno |
| `DELETE /settings/{clave}` | Devuelve un ajuste a su valor por defecto |
| `settings:show` | Valor efectivo de cada ajuste y si viene de la base o de la configuración |
| `features:list` | Features de la instalación con su variable de entorno |

## Ajustes

El catálogo está en `src/config/settings.rs`: clave, etiqueta, tipo, si es obligatorio y valor por defecto. Añadir una entrada basta para que aparezca en la pantalla, se valide y salga en `settings:show`; su etiqueta se traduce en `lang/en.json`.

Desde otro módulo se usa el contrato:

```rust
let settings = laravel::resolve::<dyn Settings>().await?;
let organization = Organization::from_settings(&settings.all().await?);
```

- Una clave que no está en el catálogo es un error (404), también al leer.
- Una fila con `null` significa «guardado y vacío» y tapa el valor por defecto. `forget` borra la fila.
- La caché se invalida al confirmar la transacción. Dentro de una transacción se lee de la base.
- Cada cambio deja una línea en `activity_log` con quién y qué claves, nunca los valores.
- `organization.name` es el nombre que muestran el layout y el título de las páginas.

## Folios

Las series se declaran en `src/config/numbering.rs`; una sin declarar usa `{PREFIX}-{YEAR}-{NUMBER:6}` con prefijo `DOC` y reinicio anual (año UTC).

Un modelo con folio implementa `HasIssuedNumber` (`src/core/numbered.rs`) y llama a `issue_number` **dentro de la transacción que crea el documento**: si se revierte, el folio también, y no queda hueco. Reemitir es un `Conflict` (409).

Crear el contador y subirlo son una sola sentencia (`INSERT … ON CONFLICT DO UPDATE … RETURNING`). Quien llega a la vez espera a que termine la transacción del primero, así que conviene que sea corta. La clave única usa `NULLS NOT DISTINCT` y requiere PostgreSQL 15 o posterior.

## Features por instalación

| Capa | Qué dice | Dónde |
| --- | --- | --- |
| Toggle | El despliegue no trae este código | `src/config/toggles.rs` |
| Feature de instalación | La licencia no lo incluye | `src/config/features.rs` |
| Feature flag | Todavía no le toca a este usuario | `#[flag]` |
| Permiso | Este usuario no puede | `Permission` y policies |

```rust
route.get("/reports", index).middleware(require_feature(Feature::Reports));
```

```tsx
<Feature name="reports">…</Feature>
```

Sin la feature, la ruta responde 403 con «Este módulo no está disponible en esta instalación». El componente sólo oculta; quien cierra es el middleware. Una feature nueva se añade al struct `InstallationFeatures` y al enum `Feature`.

## Feature flags por usuario

Las trae el framework. La tabla `features` está creada y el valor se resuelve una vez por usuario:

```rust
#[flag]
pub fn new_billing(user: &User) -> bool {
    user.email.ends_with("@ejemplo.com")
}

if user.features().active(new_billing).await? { … }
```

## Diferencias con kore-laravel

- Las features son un enum: preguntar por una que no existe no compila, en vez de comportarse como apagada. `features:list` no necesita el aviso de lista vacía.
- `Settings::get` no acepta un valor por defecto del llamador: lo pone el catálogo.
- Los ajustes viajan con su clave (`organization.name`); el «slug» de kore-laravel existía por Livewire.
- `next` usa una sentencia en lugar de `lockForUpdate` con reintento.
- La variable de las feature flags es `FEATURE_STORE`, no `PENNANT_STORE`.
