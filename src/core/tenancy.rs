//! El inquilino de la petición y el aislamiento de sus filas (docs/modules/tenancy.md).
//!
//! Vive en el contexto de cada petición, comando o trabajo: sale en los logs, lo heredan los
//! trabajos que se encolan y dos peticiones simultáneas nunca comparten el suyo.

use std::fmt;

use laravel::console::{Console, clap};
use laravel::db::{self, Builder, Condition, Decode, Row, Value};
use laravel::errors::Status;
use laravel::model::{Changes, Column, Columns, Draft, IntoRow, Model};
use laravel::{Application, context};
use serde::Serialize;

use crate::config::toggles::toggles;
use crate::models::Tenant;

const KEY: &str = "tenant";

tokio::task_local! {
    /// Lo pone `central`. No pasa a las tareas de `task::spawn`: ahí vuelve a haber aislamiento.
    static CENTRAL: ();
}

#[derive(Debug, thiserror::Error, Status)]
#[error("no hay inquilino en el contexto: usa las rutas de inquilino, `ForTenants` en un comando o `tenancy::central`")]
#[status(500)]
pub struct NoTenant;

/// Para quien pregunta, una fila de otro inquilino no existe.
#[derive(Debug, thiserror::Error, Status)]
#[error("la fila es de otro inquilino")]
#[status(404)]
pub struct ForeignTenant;

/// `ForeignTenant` al leer una fila. El framework envuelve los errores de lectura en un tipo privado
/// y sólo conserva sus causas, así que va como causa.
#[derive(Debug, thiserror::Error)]
#[error("no se puede leer la fila")]
struct Unreadable(#[source] ForeignTenant);

pub fn is_foreign(error: &laravel::Error) -> bool {
    error.chain().any(|cause| cause.is::<ForeignTenant>())
}

#[derive(Debug, thiserror::Error)]
#[error("{0}")]
struct Misuse(String);

/// Fija el inquilino de esta petición, comando o trabajo. Cambiarlo a mitad es un error: lo que
/// ya corre en paralelo dentro del mismo contexto pasaría a otro inquilino.
pub fn identify(id: &str) -> laravel::Result<()> {
    if !is_valid_id(id) {
        return Err(Misuse(format!("«{id}» no es un identificador de inquilino válido")).into());
    }

    match tenant_id() {
        Some(current) if current != id => Err(Misuse(format!(
            "el contexto ya es del inquilino {current}: no puede pasar a {id}"
        ))
        .into()),
        _ => {
            context::add(KEY, id);

            Ok(())
        }
    }
}

/// Va en claves de caché y en rutas de archivos: ni separadores, ni mayúsculas que un disco sin
/// distinción de caja confunda.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"-_".contains(&byte))
}

/// `None` en la aplicación central y con `TENANCY_ENABLED=false`.
pub fn tenant_id() -> Option<String> {
    context::get(KEY)
}

pub async fn tenant() -> laravel::Result<Option<Tenant>> {
    match tenant_id() {
        Some(id) => Tenant::find(id).await,
        None => Ok(None),
    }
}

/// La única forma de trabajar con las filas de todos los inquilinos a la vez.
pub async fn central<F: Future>(work: F) -> F::Output {
    CENTRAL.scope((), work).await
}

fn is_central() -> bool {
    CENTRAL.try_with(|()| ()).is_ok()
}

/// La clave de caché, de bloqueo o de límite, separada por inquilino. Sin inquilino no cambia.
pub fn cache_key(key: &str) -> String {
    match tenant_id() {
        Some(id) => format!("tenant:{id}:{key}"),
        None => key.to_owned(),
    }
}

/// La ruta dentro de un disco, en la carpeta del inquilino. Sin inquilino no cambia.
pub fn storage_path(path: &str) -> String {
    path_of(tenant_id().as_deref(), path)
}

pub fn path_of(tenant_id: Option<&str>, path: &str) -> String {
    match tenant_id {
        Some(id) => format!("tenants/{id}/{path}"),
        None => path.to_owned(),
    }
}

/// El tipo de la columna `tenant_id` de un modelo de inquilino.
///
/// Leer una fila la decodifica, y decodificar la de otro inquilino falla: da igual por qué camino
/// haya llegado (búsqueda, ruta, relación o trabajo en cola). No se construye a partir de un texto
/// ni se deserializa de una petición.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct TenantId(String);

impl TenantId {
    pub fn current() -> Result<Self, NoTenant> {
        tenant_id().map(Self).ok_or(NoTenant)
    }

    /// Para crear filas desde `central`; fuera, sólo vale el inquilino actual.
    pub fn of(tenant: &Tenant) -> laravel::Result<Self> {
        Self(tenant.id.clone()).allowed()
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn allowed(self) -> laravel::Result<Self> {
        if is_central() || Self::current()? == self {
            Ok(self)
        } else {
            Err(ForeignTenant.into())
        }
    }
}

impl fmt::Display for TenantId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Decode for TenantId {
    fn decode(row: &Row, index: usize) -> laravel::Result<Self> {
        Self(row.try_get(index)?)
            .allowed()
            .map_err(|error| match error.downcast_ref() {
                Some(ForeignTenant) => Unreadable(ForeignTenant).into(),
                None => error,
            })
    }
}

impl From<TenantId> for Value<'_> {
    fn from(id: TenantId) -> Self {
        id.0.into()
    }
}

impl From<&TenantId> for Value<'_> {
    fn from(id: &TenantId) -> Self {
        id.0.clone().into()
    }
}

/// Un modelo cuyas filas son de un inquilino. Se adopta con [`belongs_to_tenant!`](crate::belongs_to_tenant).
///
/// `query()` y las demás funciones que genera `#[model]` no filtran: el código parte siempre de
/// `scoped()`, y `tests/architecture.rs` rechaza lo contrario.
pub trait BelongsToTenant: Model {
    const TENANT_ID: Column<Self, TenantId>;

    /// Las filas del inquilino actual o, dentro de `central`, todas.
    fn scoped() -> Result<Builder<Self>, NoTenant>;

    /// El `filter` de las relaciones hacia este modelo. Sin inquilino no deja pasar ninguna fila.
    fn in_tenant() -> Condition {
        if is_central() {
            return db::all([] as [Condition; 0]);
        }

        match TenantId::current() {
            Ok(id) => Self::TENANT_ID.eq(id),
            Err(NoTenant) => db::any([] as [Condition; 0]),
        }
    }

    /// Un `upsert` que no puede pisar filas ajenas: `unique_by` tiene que incluir `tenant_id`.
    fn upsert_scoped<V: IntoRow<Self>>(
        rows: impl IntoIterator<Item = V> + Send,
        unique_by: impl Columns<Self> + Clone + Send,
        updates: impl Columns<Self> + Send,
    ) -> impl Future<Output = laravel::Result<u64>> + Send;
}

/// Adopta [`BelongsToTenant`] en un `#[model(hooks)]` con una columna `tenant_id: TenantId`.
///
/// Con `own_hooks` el modelo escribe su propio `impl Hooks`, que llama a `tenancy::creating`,
/// `updating` y `deleting`.
#[macro_export]
macro_rules! belongs_to_tenant {
    ($model:ident) => {
        $crate::belongs_to_tenant!($model, own_hooks);

        impl ::laravel::model::Hooks for $model {
            async fn creating(draft: &mut ::laravel::model::Draft<Self>) -> ::laravel::Result<()> {
                $crate::core::tenancy::creating(draft)
            }

            async fn updating(&mut self, changes: &::laravel::model::Changes<Self>) -> ::laravel::Result<()> {
                $crate::core::tenancy::updating(self, changes)
            }

            async fn deleting(&self) -> ::laravel::Result<()> {
                $crate::core::tenancy::deleting(self)
            }
        }
    };
    ($model:ident, own_hooks) => {
        impl $crate::core::tenancy::BelongsToTenant for $model {
            const TENANT_ID: ::laravel::model::Column<Self, $crate::core::tenancy::TenantId> = $model::tenant_id;

            fn scoped() -> ::core::result::Result<::laravel::db::Builder<Self>, $crate::core::tenancy::NoTenant> {
                $crate::core::tenancy::require_tenant()?;

                Ok($model::query().filter(Self::in_tenant()))
            }

            async fn upsert_scoped<V: ::laravel::model::IntoRow<Self>>(
                rows: impl ::core::iter::IntoIterator<Item = V> + Send,
                unique_by: impl ::laravel::model::Columns<Self> + Clone + Send,
                updates: impl ::laravel::model::Columns<Self> + Send,
            ) -> ::laravel::Result<u64> {
                $crate::core::tenancy::require_tenant_in(unique_by.clone())?;

                $model::upsert(rows, unique_by, updates).await
            }
        }
    };
}

pub fn require_tenant() -> Result<(), NoTenant> {
    if is_central() {
        return Ok(());
    }

    TenantId::current().map(drop)
}

/// Sin `tenant_id` en la clave, el conflicto podría ser con la fila de otro inquilino.
pub fn require_tenant_in<M: BelongsToTenant>(unique_by: impl Columns<M>) -> laravel::Result<()> {
    if unique_by.names().contains(&M::TENANT_ID.name()) {
        return Ok(());
    }

    Err(Misuse("`upsert_scoped` necesita `tenant_id` entre las columnas únicas".to_owned()).into())
}

/// Rellena `tenant_id` al crear y rechaza el de otro inquilino.
pub fn creating<M: BelongsToTenant>(draft: &mut Draft<M>) -> laravel::Result<()> {
    let id = match draft.get(M::TENANT_ID) {
        Some(id) => id.clone().allowed()?,
        None => TenantId::current()?,
    };
    draft.set(M::TENANT_ID, id);

    Ok(())
}

/// Una fila no cambia de inquilino, ni se escribe desde el contexto de otro.
pub fn updating<M: BelongsToTenant>(model: &M, changes: &Changes<M>) -> laravel::Result<()> {
    if changes.has(M::TENANT_ID) && !is_central() {
        return Err(ForeignTenant.into());
    }

    deleting(model)
}

pub fn deleting<M: BelongsToTenant>(model: &M) -> laravel::Result<()> {
    M::TENANT_ID.get(model).clone().allowed().map(drop)
}

/// La opción `--tenants` de un comando que trabaja inquilino por inquilino, el equivalente a
/// `tenants:run`:
///
/// ```ignore
/// #[derive(clap::Parser)]
/// #[command(name = "orders:remind")]
/// pub struct Remind {
///     #[command(flatten)]
///     tenants: ForTenants,
/// }
/// ```
#[derive(clap::Args)]
pub struct ForTenants {
    /// Sólo estos inquilinos, separados por comas (por defecto, todos).
    #[arg(long, value_delimiter = ',')]
    tenants: Vec<String>,
}

impl ForTenants {
    /// Ejecuta `work` una vez por inquilino, cada una en su propio contexto. Que uno falle no
    /// detiene a los demás; el código de salida lo cuenta.
    pub async fn run(
        &self,
        app: &Application,
        console: &mut Console,
        work: impl AsyncFn(Tenant) -> laravel::Result<()>,
    ) -> laravel::Result<u8> {
        if !toggles().tenancy {
            console.error("El módulo Tenancy está apagado (TENANCY_ENABLED).");

            return Ok(1);
        }

        let query = Tenant::query().order_by(Tenant::id);
        let tenants = if self.tenants.is_empty() {
            query.get().await?
        } else {
            query.filter(Tenant::id.is_in(&self.tenants)).get().await?
        };

        if let Some(unknown) = self
            .tenants
            .iter()
            .find(|id| tenants.iter().all(|tenant| tenant.id != **id))
        {
            console.error(format!("No hay ningún inquilino {unknown}."));

            return Ok(1);
        }

        let mut code = 0;

        for tenant in tenants {
            let id = tenant.id.clone();
            let done = app
                .scope(async || {
                    identify(&tenant.id)?;

                    work(tenant).await
                })
                .await;

            match done {
                Ok(()) => console.line(format!("{id}: hecho")),
                Err(error) => {
                    code = 1;
                    console.error(format!("{id}: {error:#}"));
                }
            }
        }

        Ok(code)
    }
}
