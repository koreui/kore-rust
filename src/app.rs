use kore_audit::{AuditServiceProvider, RememberCauser};
use kore_backup::BackupServiceProvider;
use kore_files::FilesServiceProvider;
use kore_health::HealthServiceProvider;
use kore_mx::MxProvider;
use kore_tenancy::TenancyProvider;
use kore_webhooks::WebhooksServiceProvider;
use laravel::cookie::EncryptCookies;
use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::Throttle;
use laravel::time::ToSpan;
use laravel::validation::PasswordRule;
use laravel::{Application, inertia, model};

use crate::config::api::Api;
use crate::config::dev::DevTools;
use crate::config::files::{AVATARS, avatar_thumbnail};
use crate::config::security::Security;
use crate::config::toggles::Toggles;
use crate::config::webhooks::EVENTS;
use crate::core::inertia::HandleInertiaRequests;
use crate::core::production::ProductionGuard;
use crate::core::security::browser_policies;
use crate::core::sentry::{SentryProvider, remember_request};
use crate::core::{api, errors};
use crate::models::User;
use crate::modules::auth::{require_active_account, require_active_api_account};
use crate::{config, modules, routes};

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_config(|config, env| {
            DevTools::register(config);
            config::catalogs(config, env);
        })
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_seeders(|seeders, _| {
            seeders.discover("kore_mx");
        })
        .with_providers(|providers| {
            providers.add(ProductionGuard);
            providers.add(SentryProvider);
            providers.add(BackupServiceProvider);
            providers.add(HealthServiceProvider);
            providers.add(AuditServiceProvider);
            providers.add(TenancyProvider);
            providers.add(MxProvider);
            providers.add(
                FilesServiceProvider::new()
                    .tenant(kore_tenancy::tenant_id)
                    .thumbnails(AVATARS, [avatar_thumbnail()]),
            );
            providers.add(WebhooksServiceProvider::new(EVENTS));
        })
        .with_services(|app| {
            app.instance(PasswordRule::min(10).letters().numbers());

            let toggles = app.config().section::<Toggles>().clone();
            modules::services(app, &toggles);
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>().remember_for(30.days());
            auth.tokens().prefix("kore_");
        })
        .with_routing(|routing, config| {
            let config = config.clone();
            let api = config.section::<Toggles>().clone();

            routing
                .web(move |route| {
                    routes::api_docs::routes(route, config.section(), config.section());
                    routes::web::routes(route, &config);
                })
                .api(move |route| routes::api::routes(route, &api))
                .health("/up");
        })
        .with_middleware(|middleware, config| {
            let rate_limit = config.section::<Api>().rate_limit;
            let proxies: Vec<&str> = config
                .section::<Security>()
                .trusted_proxies
                .iter()
                .map(|proxy| proxy.trim())
                .filter(|proxy| !proxy.is_empty())
                .collect();

            if !proxies.is_empty() {
                middleware.trust_proxies(proxies);
                middleware.trust_forwarded_headers(["X-Forwarded-For", "X-Forwarded-Proto"]);
            }

            if config.section::<Toggles>().api {
                middleware.stateful_api();
            }
            let invitations = config.section::<Toggles>().invitations;

            // La suite da a cada test su propia IP para que no compartan los límites de peticiones...
            if config.section::<Toggles>().e2e_harness {
                middleware.trust_proxies(["127.0.0.1", "::1"]);
                middleware.trust_forwarded_headers(["X-Forwarded-For"]);
            }

            // Las escribe el navegador: cómo dejó cada quien el menú y el tema.
            middleware.replace(EncryptCookies::except(["kore_sidebar", "kore_theme"]));

            middleware
                .append(browser_policies)
                .web(|web| {
                    web.prepend(remember_request);
                    web.append(inertia::middleware(HandleInertiaRequests));

                    if invitations {
                        web.append(require_active_account);
                    }

                    web.append(RememberCauser::<User>::new());
                })
                .api(|group| {
                    group.prepend(api::audit_log);
                    group.prepend(remember_request);
                    group.append(Throttle::per_minute(rate_limit).bucket("api"));

                    if invitations {
                        group.append(require_active_api_account);
                    }

                    group.append(RememberCauser::<User>::new());
                });
        })
        .with_errors(|errors, _| {
            errors.render(errors::expired_session);
            errors.respond(errors::api_envelope);
        })
}

pub fn create() -> Application {
    configure().create()
}
