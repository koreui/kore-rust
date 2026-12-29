use laravel::inertia::{self, Props, props};
use laravel::lang;
use laravel::prelude::*;
use serde_json::json;

use crate::config::api::Api;
use crate::config::features::InstallationFeatures;
use crate::config::toggles::toggles;
use crate::core::access::Role;
use crate::core::contracts::settings::{Organization, Settings};
use crate::core::inbox::Bell;
use crate::models::User;

/// Un fallo al leer los ajustes no debe tirar todas las pantallas.
async fn organization_name() -> String {
    let settings = async {
        let settings = laravel::resolve::<dyn Settings>().await?;

        Settings::all(&*settings).await
    };

    match settings.await {
        Ok(settings) => Organization::from_settings(&settings).name,
        Err(error) => {
            tracing::error!(%error, "No se pudieron leer los ajustes de la organización");
            laravel::config().app.name.clone()
        }
    }
}

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        let toggles = toggles();
        // Se consulta al pintar la página, después del handler, que pudo marcar avisos como leídos...
        let reader = user
            .clone()
            .filter(|user| toggles.notifications && user.email_verified_at.is_some());

        Ok(props! {
            name => organization_name().await,
            locale => lang::locale(),
            kore_cookies => json!({
                "kore_sidebar": request.cookie("kore_sidebar"),
                "kore_theme": request.cookie("kore_theme"),
            }),
            toggles => json!({
                "invitations": toggles.invitations,
                "passkeys": toggles.passkeys,
                "two_factor": toggles.two_factor,
                "notifications": toggles.notifications,
                "webhooks": toggles.webhooks,
                "files": toggles.files,
                "docs": toggles.docs,
                "mx": toggles.mx,
                "api_docs": toggles.api && laravel::config().section::<Api>().docs,
            }),
            features => laravel::config().section::<InstallationFeatures>().clone(),
            bell => inertia::lazy(async move || match reader {
                Some(user) => Bell::of(&user).await.map(Some),
                None => Ok(None),
            }),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            auth => user.map(|user| json!({
                "id": user.id,
                "name": user.name,
                "email": user.email,
                "role": user.role.label(),
                "superadmin": user.role == Role::Superadmin,
                "permissions": user.effective_permissions(),
            })),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}
