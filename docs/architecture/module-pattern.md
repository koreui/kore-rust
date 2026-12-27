# Módulos

Un módulo es una carpeta plana de `src/modules/`. El modelo a copiar es `users`.

| Archivo | Contiene |
| --- | --- |
| `mod.rs` | `mod` privados, `web_routes`, `api_routes`, `schedule` y, si tiene API, `api_docs` |
| `pages.rs` | Handlers de Inertia |
| `api.rs` | Handlers de la API y su documentación OpenAPI |
| `input.rs` | Los cuerpos, con su validación y su autorización |
| `actions.rs` | Casos de uso: funciones que no saben de HTTP |
| `listing.rs` | Filtros y consulta del listado, comunes a página y API |
| `commands.rs` | Comandos de consola |
| `events.rs` | Lo que otros módulos pueden escuchar. El único `pub mod` |

Sólo se crean los que hacen falta. Con muchos handlers, un archivo por recurso (`avatar.rs`) en lugar de `pages.rs`.

Fuera de la carpeta quedan el modelo con su policy y su factory (`src/models/`), las migraciones, las páginas (`resources/js/pages/<módulo>/`), los tests (`tests/<módulo>.rs`) y su documento (`docs/modules/<módulo>.md`).

## Fronteras

Importar el interior de otro módulo no compila: sus archivos son privados. Para hablar con él hay dos vías.

**Un evento**, cuando el que avisa no necesita respuesta. Lo declara en `events.rs` y quien lo escucha lo importa.

**Un contrato**, cuando hace falta una respuesta. El trait está en `src/core/contracts/`; el módulo que lo implementa lo registra en su función `services` o en un proveedor, sólo si está encendido:

```rust
if !toggles().files {
    return Ok(None);
}

let files = laravel::resolve::<dyn FileStore>().await?;
```

Quien lo pide comprueba antes el toggle: con el módulo apagado, resolver el contrato es un error.

El contrato de una [librería](overview.md#librerías) funciona igual, pero se importa de ella (`ferrum_webhooks::WebhookPublisher`). Su modelo también es suyo: la policy, que depende de `User`, va en el módulo que lo administra (`src/modules/webhooks/policy.rs`).

## Registrarlo

Todo módulo aparece en `src/modules/mod.rs`, que llama a sus funciones. `arch:check` falla si alguna se queda sin llamar.
