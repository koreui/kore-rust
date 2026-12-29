# Un CRUD completo

`src/modules/users/` es el ejemplo de referencia. Para un recurso nuevo:

1. **Modelo**: `src/models/order.rs` con `#[model]`, su policy y su factory. Reexpórtalo en `src/models/mod.rs`.
2. **Migración**: `cargo run -- make:migration create_orders_table`.
3. **Permisos**: variantes de `Permission` en `src/core/access.rs`.
4. **Módulo**: `src/modules/orders/`, declarado en `src/modules/mod.rs`.
5. **Páginas**: `resources/js/pages/orders/`, y su entrada en `resources/js/lib/navigation.ts`.
6. **Tests** en `tests/orders.rs` y **documento** en `docs/modules/orders.md`.

## Quién hace qué

| Archivo | Responsabilidad | Ejemplo en `users` |
| --- | --- | --- |
| `input.rs` | Validar, normalizar y autorizar | `StoreUser`, `UpdateUser` |
| `actions.rs` | Reglas de negocio y escritura | `create`, `update` |
| `listing.rs` | Filtros y orden | `listed(&filters)` |
| `pages.rs` | Props de Inertia, avisos y redirecciones | `index`, `store` |
| `api.rs` | Sobre JSON y códigos de estado | `index`, `store` |

La página y la API llaman a la misma acción y usan el mismo listado:

```rust
pub async fn store(actor: Authenticated<User>, Valid(input): Valid<StoreUser>) -> laravel::Result<Redirect> {
    actions::create(&actor, input).await?;

    toast::success(lang::get!("Usuario creado."))?;

    Ok(redirect!(index))
}
```

## Detalles que conviene copiar

- **Orden estable**: el listado termina en `order_by(User::id.desc())`. Sin desempate, una fila puede salir en dos páginas.
- **Permisos por fila**: `pages::index` manda `can.update` y `can.delete` ya resueltos por la policy.
- **`unique(..., ignore = route)`** al editar, para que el registro no choque consigo mismo.
- **Un error de negocio en un campo**: `invalid!(role => lang::get!("..."))` desde la acción; el formulario lo pinta en su sitio.

## Tests

Por cada pantalla: que abre con permiso, que responde 403 sin él y que el camino normal escribe lo que debe. Ver `tests/users.rs`.
