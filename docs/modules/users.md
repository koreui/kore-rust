# Users

Alta, edición y borrado de usuarios con su rol y sus permisos directos, en pantalla y por API. Es el módulo de referencia: ver [un CRUD completo](../guides/crud.md). No tiene toggle.

## Rutas

| Ruta | API (`/api/v1`) | Permiso y scope |
| --- | --- | --- |
| `GET /users` | `GET /users`, `GET /users/{id}` | `users.view` |
| `GET /users/create`, `POST /users` | `POST /users` | `users.create` |
| `GET /users/{id}/edit`, `PUT /users/{id}` | `PUT` y `PATCH /users/{id}` | `users.edit` |
| `DELETE /users/{id}` | `DELETE /users/{id}` | `users.delete` |
| `PUT /users/{id}/status` | | `users.edit`; sólo con `AUTH_INVITATIONS` |

La API exige las dos cosas: el scope limita al token y la policy a su dueño. `PATCH` recibe el mismo cuerpo que `PUT`.

El listado se filtra por nombre o correo (`q` en la pantalla, `search` en la API) y por `role`. La pantalla ordena por `id`, `name` o `created_at` (`sort=-created_at,name`; por defecto, lo más reciente); la API, siempre por `id` descendente y con cursor.

## Respuesta de la API

`id`, `name`, `email`, `roles`, `permissions` y `created_at`. `roles` es una lista con el nombre del rol (`Administrador`, `Usuario`) y `permissions` son los efectivos: los del rol más los directos. `GET /auth/me` da lo mismo sin `created_at`. Es una lista blanca (`UserResource`): una columna nueva no se publica sola.

## Reglas

- Nadie concede un rol ni un permiso que no tiene: 422 en `role` o `permissions.N`.
- Nadie edita ni borra una cuenta con más permisos que la suya, ni se borra a sí mismo.
- Los superadministradores no se listan ni se asignan desde aquí: `users:promote <correo>`.
- Una contraseña vacía al editar conserva la actual.

## Estado de la cuenta

Con `AUTH_INVITATIONS`, la edición muestra el estado y permite activar o suspender a quien se puede editar, nunca a uno mismo. `activated_at` guarda la primera activación. Qué bloquea cada estado está en [`auth.md`](auth.md).

## Eventos

`UserCreated`, `UserUpdated` y `UserDeleted` salen de `actions.rs`, para que otro módulo reaccione. Para enterarse de cualquier escritura, venga de donde venga, están `Created<User>`, `Updated<User>` y `Deleted<User>` del framework.

## Auditoría

Cada alta, cambio y borrado de `User` deja una fila en `activity_log` con lo que cambió (`attributes` y `old`) y quién lo hizo, dentro de la misma transacción. Sólo se guardan `name`, `email`, `account_status`, `role` y los permisos directos (`permissions`); un cambio que no toca ninguno no se registra.

Es la librería `kore-audit-rust`. Para auditar otro modelo, declara sus columnas en el `listeners.rs` de su módulo:

```rust
kore_audit::audited!(Order as "Order", only: [status, total]);
```

| Variable | Por defecto | Qué hace |
| --- | --- | --- |
| `AUDIT_ENABLED` | `true` | Apagada no se registra nada |
| `AUDIT_RETENTION_DAYS` | `365` | Días que conserva `activitylog:clean`, que la agenda lanza a diario |

## Diferencias con kore-laravel

| kore-laravel | Kore Rust | Motivo |
| --- | --- | --- |
| Los permisos del rol se marcan al elegirlo y se pueden desmarcar | Salen marcados y bloqueados | Desmarcarlos no los quitaba: el rol los sigue dando |
| La matriz deja marcar permisos que el actor no tiene | Salen bloqueados | El servidor los iba a rechazar |
| Un editor puede cambiar a quien tenga más permisos, salvo al superadministrador | No puede | Evita quedarse con la cuenta de un administrador cambiándole la contraseña |
| La auditoría cubre `User` y `Role`, y no el rol del usuario | Cubre `User` con su rol | Los roles son un enum: no cambian en marcha |
| `activity_log` guarda la clase PHP en `subject_type` | El nombre del modelo (`User`) | No hay clases que resolver |
