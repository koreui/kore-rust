use laravel::container::Container;
use laravel::foundation::ServiceProvider;

/// Impide arrancar en producción con una configuración que expone datos.
pub struct ProductionGuard;

impl ServiceProvider for ProductionGuard {
    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        let app = &app.config().app;

        if app.env.is_production() && app.debug {
            return Err(laravel::Error::msg(
                "APP_DEBUG=true no está permitido con APP_ENV=production",
            ));
        }

        Ok(())
    }
}
