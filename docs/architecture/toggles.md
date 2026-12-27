# Toggles

Una capacidad opcional se enciende con una variable de entorno. Están en `src/config/toggles.rs`, salvo `TENANCY_ENABLED`, que sólo la lee su librería (`kore_tenancy::Tenancy`), y `cargo run -- about` dice cómo quedan en una instalación.

| Variable | Por defecto | Enciende |
| --- | --- | --- |
| `API_ENABLED` | sí | `/api/v1` |
| `TENANCY_ENABLED` | no | Un inquilino por dominio |
| `BACKUP_ENABLED` | no | Copias de seguridad |
| `DOCS_ENABLED` | no | Visor de documentación en `/docs` |
| `DEVICES_ENABLED` | no | Dispositivos |
| `PDF_ENABLED` | no | Documentos PDF |
| `FILES_ENABLED` | no | Archivos |
| `NOTIFICATIONS_ENABLED` | no | Notificaciones |
| `MX_ENABLED` | no | Catálogos de México |
| `WEBHOOKS_ENABLED` | no | Webhooks |
| `E2E_HARNESS` | no | Rutas de apoyo para los tests E2E |
| `AUTH_2FA_ENABLED` | sí | Verificación en dos pasos |
| `AUTH_MAGIC_LINKS` | sí | Códigos por correo |
| `AUTH_SOCIAL_LOGIN` | no | Acceso con Google y GitHub |
| `SOCIAL_GOOGLE`, `SOCIAL_GITHUB` | no | Cada proveedor |
| `AUTH_PASSKEYS` | sí | Passkeys |
| `AUTH_INVITATIONS` | no | Invitaciones |

Aparte, `API_DOCS` publica la especificación OpenAPI.

Una [librería](overview.md#librerías) lee la misma variable en su propia sección para apagar sus comandos y su agenda. Aquí sólo hace falta el campo si Kore Rust también depende de ella: rutas, listeners o interfaz.

Las variables `FEATURE_*` no son toggles: dicen qué incluye la licencia de una instalación.

## Qué apaga

Rutas, comandos, agenda y efectos. Nunca las tablas ni los permisos (R60): encenderlo después no exige migrar ni volver a repartir permisos. Un listener de un módulo apagado no hace nada.

## Añadir uno

1. El campo en `Toggles` y su línea en `entries()`. Sin la segunda no compila.
2. La variable en `.env.example`.
3. La comprobación dentro del módulo:

```rust
pub fn web_routes(route: &mut Router, toggles: &Toggles) {
    if !toggles.webhooks {
        return;
    }
    // ...
}
```

4. Si la interfaz depende de él, en `core::inertia` y en `Toggles` de `resources/js/types/inertia.ts`; la entrada del menú lleva `toggle`.
5. Un test con el toggle encendido y otro apagado.

`arch:check` falla si nadie lo lee (R11).

## Probarlo

Cada test puede arrancar la aplicación con otro entorno:

```rust
fn with_docs() -> Application {
    app::testing::configure().with_env("DOCS_ENABLED", "true").create()
}

#[laravel::test(app = with_docs)]
async fn the_landing_page_links_to_the_docs_viewer(app: Application) {
    app.get("/").await.assert_inertia().equals("docs_url", "/docs");
}
```
