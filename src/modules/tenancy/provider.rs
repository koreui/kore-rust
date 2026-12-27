use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use super::commands::CreateTenant;
use super::domains::central;
use super::middleware::identify_tenant;
use crate::config::toggles::Toggles;
use crate::core::landing;

/// Apagado no registra nada: las peticiones no pasan por ningún middleware ni consulta de más.
pub struct TenancyProvider;

impl ServiceProvider for TenancyProvider {
    fn register(&self, app: &mut Registrar) {
        if !app.config().section::<Toggles>().tenancy {
            return;
        }

        let central = central(app.config());

        // Las rutas con dominio ganan a las que no lo tienen: en los centrales `/` sigue siendo
        // la portada pública y en el resto es la portada del inquilino...
        app.routing().web(move |route| {
            for domain in &central {
                route.domain(domain).group(|route| {
                    route.get("/", landing::show);
                });
            }
        });

        app.middleware().trust_hosts(["*"]).append(identify_tenant);
        app.commands().add::<CreateTenant>();
    }
}
