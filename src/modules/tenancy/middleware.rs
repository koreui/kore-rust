use laravel::http::{Next, Request, Response, middleware};

use super::domains::central;
use crate::core::tenancy::{identify, is_foreign, tenant_id};
use crate::models::Domain;

/// Reconoce al inquilino por el dominio. Un dominio que no es central ni de nadie es un 404: aquí
/// sustituye a la lista de hosts de confianza, que no puede conocer los dominios de la base.
#[middleware]
pub async fn identify_tenant(request: Request, next: Next) -> laravel::Result<Response> {
    let host = request.host().to_ascii_lowercase();

    if !central(&laravel::config()).contains(&host) {
        let Some(domain) = Domain::first_where(Domain::domain.eq(host)).await? else {
            laravel::abort!(404);
        };

        identify(&domain.tenant_id)?;
    }

    let response = next.run(request).await;

    // La misma respuesta que si la fila no existiera...
    if response.error().is_some_and(is_foreign) {
        laravel::abort!(404);
    }

    Ok(response)
}

/// Cierra las rutas de los inquilinos en los dominios centrales.
#[middleware]
pub async fn tenants_only(request: Request, next: Next) -> laravel::Result<Response> {
    if tenant_id().is_none() {
        laravel::abort!(404);
    }

    Ok(next.run(request).await)
}
