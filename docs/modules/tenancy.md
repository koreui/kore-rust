# Tenancy

Reconoce al inquilino por el dominio de la petición y aísla sus filas en una base compartida (single-db). Es la librería `kore-tenancy-rust`, cuyo README describe las barreras y sus límites. Está apagado por defecto y, apagado, no añade rutas, middleware ni consultas.

## Activar

```bash
kore-rust tenancy:enable                        # escribe TENANCY_ENABLED=true en .env
kore-rust tenants:create "Acme" acme.example.com --plan=pro
```

Reinicia el servidor y la cola después de encenderlo. `tenancy:enable` está disponible siempre; `tenants:create`, sólo con el módulo encendido. El identificador admite `a-z`, `0-9`, `-` y `_`: va en claves de caché y en rutas de archivos.

| Variable | Por defecto | Para qué |
|---|---|---|
| `TENANCY_CENTRAL_DOMAINS` | `127.0.0.1,localhost` | Los dominios de la aplicación central. El de `APP_URL` lo es siempre |
| `TENANCY_GUARD` | encendida, también en producción | Rechaza las consultas sin filtrar antes de enviarlas |

## Rutas

| Dominio | Qué ocurre |
|---|---|
| Central | No hay inquilino. `/` lleva al panel y las rutas de inquilino son un 404 |
| De un inquilino (tabla `domains`) | El inquilino queda en el contexto y `/` es su portada |
| Cualquier otro | 404 |

Con el módulo encendido, esta comprobación sustituye a la de hosts de confianza de Laravel, que sólo admite el dominio de `APP_URL`.

Se declaran en `src/routes/web.rs`: las de los inquilinos, dentro de `tenant_routes`, y las que sólo existen en los dominios centrales, dentro de `central_routes`. `/login`, `/users`, `/settings` y las demás pantallas de Kore Rust no están en ninguno de los dos grupos y responden también en los dominios de inquilinos. Es lo mismo que hace stancl.

`kore_tenancy::tenant_id()` y `tenant()` dan el inquilino en cualquier punto, menos dentro de `tokio::spawn`: usa `laravel::task::spawn`.

## Un modelo de inquilino

1. La migración. La clave compuesta impide que una fila apunte a otra de otro inquilino; ponla en cada relación entre modelos de inquilino.

   ```rust
   tx.schema().create("orders", |table| {
       table.id();
       table.string("tenant_id");
       table.string("code");
       table.foreign("tenant_id").references("tenants", "id").cascade_on_delete();
       table.unique(["tenant_id", "code"]);
       table.unique(["tenant_id", "id"]);
   }).await?;

   // En order_lines:
   table.foreign(["tenant_id", "order_id"]).references("orders", ["tenant_id", "id"]).cascade_on_delete();
   ```

2. El modelo, en `src/models/`:

   ```rust
   use kore_tenancy::{BelongsToTenant, TenantId, belongs_to_tenant};

   #[model(hooks)]
   pub struct Order {
       pub id: u64,
       pub tenant_id: TenantId,
       pub code: String,

       #[has_many(filter = OrderLine::in_tenant())]
       pub order_lines: HasMany<OrderLine>,
   }

   belongs_to_tenant!(Order);
   ```

3. El código parte siempre de `scoped()`:

   ```rust
   let orders = Order::scoped()?.filter(Order::code.starts_with("A")).get().await?;
   let order = Order::scoped()?.find_or_fail(id).await?;
   update!(Order::scoped()? { archived: true }).await?;
   create!(Order { code: "A1" }).await?; // tenant_id se rellena solo
   ```

Una consulta sin filtrar la rechazan `TENANCY_GUARD` al ejecutarse y `tests/architecture.rs` al leer `src/`. Mantén ese test en la CI: avisa antes de desplegar, y en producción un olvido es un error 500, no una fuga.

El 404 de una fila ajena por argumento de ruta (`order: Order`) queda en el log como error, porque la consulta no iba filtrada. Para evitarlo, recibe el id y usa `scoped()?.find_or_fail(id)`.

Para trabajar con las filas de todos, `kore_tenancy::central(async { … })`. Los seeders, los comandos y los tests que toquen filas de inquilino sin tener uno lo necesitan. Un comando que recorre los inquilinos usa `ForTenants`, que le añade `--tenants`.

## Qué es central en Kore Rust

- `User`, `Media`, `Setting`, `Activity`, los webhooks y los demás modelos: un usuario lo es de toda la instalación y puede entrar por el dominio de cualquier inquilino. Las policies no miran el inquilino; si el proyecto necesita pertenencia, añade una tabla `tenant_user` y compruébala en un middleware dentro de `tenant_routes`.
- Los ajustes y los códigos postales, también en caché. Para una clave con datos de un inquilino usa `kore_tenancy::cache_key`; no es automático.
- Los archivos: lo que se sube desde un inquilino se guarda bajo `tenants/{id}/`, y `media.tenant_id` recuerda la carpeta.

## Por qué no hay RLS de PostgreSQL

Las políticas necesitan saber el inquilino en la sesión de PostgreSQL, y el pool del framework no tiene un punto donde fijarlo al prestar una conexión. Las alternativas son peores:

- `SET LOCAL` obliga a una transacción por petición: retiene una conexión todo ese tiempo y las consultas de `task::spawn` fallan dentro de ella.
- Un pool por inquilino con `initialize("SET …")` multiplica las conexiones, y los modelos de los trabajos en cola guardan el nombre de una conexión que el worker puede no tener registrada.

Además, el usuario de `compose.yaml` es superusuario y se salta las políticas sin avisar.

## Una base por inquilino (multi-db)

No está cubierto. Haría falta:

- Crear y borrar la base con el inquilino, y guardar su conexión.
- Registrar la conexión en cada proceso (`DatabaseManager::add_connection`), también en los workers antes de restaurar un trabajo, y envolver cada petición, trabajo y comando en `db::using_connection`.
- Fijar a la conexión central los modelos centrales, las sesiones, la caché y la cola.
- Migraciones separadas para la base central y las de inquilinos, y un comando que recorra estas últimas.
- Limitar las conexiones abiertas y hacer copias de seguridad por base.
