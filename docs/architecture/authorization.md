# Autorización

Los roles y los permisos son enums de `src/core/access.rs`. Un permiso mal escrito no compila, y `cargo test` genera los mismos tipos para TypeScript.

- **`Role`**: `superadmin`, `admin` y `user`. Cada uno declara sus permisos en `Role::permissions`.
- **`Permission`**: `users.view`, `webhooks.manage`…
- Un usuario tiene los de su rol más los directos de su columna `permissions`.

## Quién decide

Una **policy**, junto a su modelo:

```rust
#[policy]
impl UserPolicy {
    pub fn update(user: &User, target: &User) -> bool {
        user.has_permission(Permission::UsersEdit) && user.outranks_or_equals(target)
    }
}
```

Se aplica en el cuerpo, con `#[validate(authorize(UserPolicy::update, route))]`, o en el handler, con `actor.authorize(UserPolicy::view_any, ()).await?`. Una entrada que no declara quién puede usarla no compila.

En React, `useCan()` muestra u oculta. No protege nada: la petición la comprueba la policy.

## Límites

- Nadie concede un rol ni un permiso que no tiene (`User::can_grant`), ni edita o borra a quien tiene más que él.
- El superadministrador no se lista ni se asigna desde la interfaz. Se crea con `cargo run -- users:promote correo@ejemplo.com`.
- `/health` y `/api/docs` son sólo para el superadministrador (`core::operations`): un permiso no basta, porque describen la instalación entera.

## Añadir un permiso

Una variante en `Permission`. El compilador pide su etiqueta, su nombre y su grupo; añádela también a `Permission::ALL`. No hay que migrar ni sembrar nada.

Un permiso retirado se ignora al leer a los usuarios que lo tenían.
