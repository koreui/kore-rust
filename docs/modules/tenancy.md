# Tenancy

Reconoce al inquilino por el dominio de la petición y aísla sus filas en una base compartida (single-db). Está apagado por defecto y, apagado, no añade rutas, middleware ni consultas.

## Activar

```bash
ferrum tenancy:enable                        # escribe TENANCY_ENABLED=true en .env
ferrum tenants:create "Acme" acme.example.com --plan=pro
```

Reinicia el servidor y la cola después de encenderlo. `tenancy:enable` está disponible siempre; `tenants:create`, sólo con el módulo encendido. El identificador admite `a-z`, `0-9`, `-` y `_`: va en claves de caché y en rutas de archivos.

`TENANCY_CENTRAL_DOMAINS` (por defecto `127.0.0.1,localhost`) son los dominios de la aplicación central. El de `APP_URL` lo es siempre.

## Cómo funciona

| Dominio | Qué ocurre |
|---|---|
| Central | No hay inquilino. `/` lleva al panel y las rutas de inquilino son un 404 |
| De un inquilino (tabla `domains`) | El inquilino queda en el contexto y `/` es su portada |
| Cualquier otro | 404 |

Con el módulo encendido, esta comprobación sustituye a la de hosts de confianza de Laravel, que sólo admite el dominio de `APP_URL`.

Las rutas de inquilino van en `web_routes` de `src/modules/tenancy/mod.rs`, dentro del grupo `tenants_only`.

`core::tenancy::tenant_id()` y `tenant()` dan el inquilino en cualquier punto. Vive en el contexto de la petición, que es propio de cada una y llega a los logs y a `laravel::task::spawn`, pero no a `tokio::spawn`. Un contexto no puede cambiar de inquilino: `identify` con otro distinto falla.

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

   Si necesita sus propios hooks, `belongs_to_tenant!(Order, own_hooks)` y llama desde ellos a `tenancy::creating`, `updating` y `deleting`.

3. El código parte siempre de `scoped()`:

   ```rust
   let orders = Order::scoped()?.filter(Order::code.starts_with("A")).get().await?;
   let order = Order::scoped()?.find_or_fail(id).await?;
   update!(Order::scoped()? { archived: true }).await?;
   create!(Order { code: "A1" }).await?; // tenant_id se rellena solo
   ```

### Qué lo protege

Laravel Rust no tiene global scopes y `#[model]` genera `Order::query()`, que no filtra ni se puede ocultar. Por eso hay tres barreras:

| Barrera | Qué hace |
|---|---|
| `scoped()` | Filtra por el inquilino. Sin inquilino devuelve un error |
| El tipo `TenantId` | Leer una fila de otro inquilino falla, llegue por donde llegue. No se construye desde un texto ni desde una petición |
| `tests/architecture.rs` | Rechaza en `src/` las funciones sin filtro de estos modelos, el SQL que nombra su tabla y las relaciones sin `filter` |

| Operación | Resultado |
|---|---|
| Lecturas, conteos, sumas, paginación, `update!` y `delete` sobre `scoped()` | Sólo filas propias |
| `find`, `all`, `destroy`, `fresh` sin `scoped()` | Error si aparece una fila ajena |
| Argumento de ruta (`order: Order`) | Una fila ajena responde el mismo 404 que una inexistente |
| `create!`, `update!` y `delete` de un modelo | `tenant_id` se rellena; el de otro se rechaza |
| `insert` | Cada fila exige un `TenantId`: `TenantId::current()?` |
| `upsert_scoped` | Exige `tenant_id` en la clave única |
| Relaciones con `filter` | Sólo filas propias, también en `with_count` y `has` |
| Modelos dentro de un trabajo en cola | Se recargan con el inquilino del trabajo |

### Qué no se puede impedir en ejecución

`Order::query().count()`, `pluck` de otras columnas, `update!` y `delete` masivos sin `scoped()`, `Order::upsert`, `update_values` con `tenant_id` y el SQL a mano no leen la fila entera, así que `TenantId` no interviene. De ellos sólo avisa el test de arquitectura, que analiza texto: no ve un alias (`use Order as O`), una función genérica, `update_values` ni un `join` escrito con el constructor de consultas. Mantén ese test en la CI.

El 404 de una fila ajena por argumento de ruta queda en el log como error, porque la consulta no iba filtrada. Para evitarlo, recibe el id y usa `scoped()?.find_or_fail(id)`.

## Contexto central

```rust
let total = tenancy::central(async { Order::scoped()?.count().await }).await?;
```

`central` es la única vía a las filas de todos. Dentro, `scoped()` no filtra y para crear hay que dar `tenant_id: TenantId::of(&tenant)?`. No se hereda en `task::spawn`. Sin inquilino y sin `central`, `scoped()` falla, y también con el módulo apagado.

## Trabajos, listeners y comandos

Los trabajos y listeners en cola se ejecutan con el inquilino que los encoló, sin hacer nada. Uno encolado desde la aplicación central no tiene inquilino; si es para uno concreto, lleva su id y empieza con `tenancy::identify(&self.tenant_id)?`.

Un comando no tiene inquilino. `ForTenants` le añade `--tenants=acme,globex` (por defecto, todos) y lo repite por cada uno en un contexto propio:

```rust
#[derive(clap::Parser)]
#[command(name = "orders:remind")]
pub struct Remind {
    #[command(flatten)]
    tenants: ForTenants,
}

#[laravel::console::command]
impl Remind {
    async fn handle(self, app: &Application, console: &mut Console) -> laravel::Result<u8> {
        self.tenants.run(app, console, async |tenant| remind(&tenant).await).await
    }
}
```

Si un inquilino falla, los demás siguen y el comando termina con error. No hay un `tenants:run` que envuelva cualquier comando: el framework ejecuta cada comando en un contexto nuevo y no permite fijarle valores desde fuera.

## Caché y archivos

- `tenancy::cache_key("informe")` da `tenant:acme:informe`. Úsala en claves, bloqueos y límites con datos de inquilino. No es automático.
- `tenancy::storage_path("informes/mayo.pdf")` da `tenants/acme/informes/mayo.pdf`.
- El módulo Files ya guarda bajo `tenants/{id}/` lo que se sube desde un inquilino; `media.tenant_id` recuerda la carpeta.
- Los ajustes y los códigos postales se quedan en claves comunes porque sus tablas son centrales.
- Redis: Ferrum no lo usa directamente. Con `CACHE_STORE=redis` basta `cache_key`; en órdenes propias, pasa la clave por ella.

## Modelos y rutas centrales

`User`, `Media`, `Setting`, `Activity`, los webhooks y los demás modelos de Ferrum son centrales: un usuario lo es de toda la instalación y puede entrar por el dominio de cualquier inquilino. Las policies no miran el inquilino; si el proyecto necesita pertenencia, añade una tabla `tenant_user` y compruébala en un middleware del grupo `tenants_only`.

`/login`, `/users`, `/settings` y las demás rutas centrales responden también en los dominios de inquilinos. Es lo mismo que hace stancl, donde sólo quedan protegidas las rutas marcadas. Para cerrar una, declárala dentro de `route.domain(dominio_central)`.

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

`tenancy:enable` no tiene `--force` porque no publica archivos: la configuración y las migraciones ya están en el repositorio.
