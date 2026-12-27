use app::core::access::Permission;
use app::models::User;
use app::modules::auth::events::ApiTokenIssued;
use ferrum_webhooks::{DeliveryStatus, WebhookDelivery, WebhookDeliveryQueued, WebhookEndpoint};
use laravel::db;
use laravel::event;
use laravel::http::client;
use laravel::testing::prelude::*;
use serde_json::Value;

const EVENT: &str = "auth.api_token.issued";

fn enabled() -> Application {
    app::testing::configure().with_env("WEBHOOKS_ENABLED", "true").create()
}

/// Admite cualquier destino, para que guardar un endpoint no dependa del DNS.
fn internal_network() -> Application {
    app::testing::configure()
        .with_envs([
            ("WEBHOOKS_ENABLED", "true"),
            ("WEBHOOKS_ALLOW_PRIVATE_NETWORKS", "true"),
        ])
        .create()
}

fn failing_listener() -> Application {
    app::testing::configure()
        .with_events(|events, _| {
            events.listen_at_dispatch(
                async |_: laravel::event::Event<ApiTokenIssued>| -> laravel::Result<()> {
                    Err(laravel::Error::msg("no se pudo publicar"))
                },
            );
        })
        .create()
}

async fn manager() -> laravel::Result<User> {
    User::factory().allowed([Permission::WebhooksManage]).create().await
}

async fn status_of(delivery: &WebhookDelivery) -> laravel::Result<DeliveryStatus> {
    Ok(WebhookDelivery::find_or_fail(delivery.id).await?.status)
}

fn form(name: &str, url: &str, events: &[&str]) -> Value {
    json!({ "name": name, "url": url, "events": events, "active": true })
}

mod outbox {
    use super::*;

    async fn issue_token(user: &User) -> laravel::Result<()> {
        ApiTokenIssued {
            user: user.clone(),
            token_id: 7,
            token_name: "iPhone de Ada".into(),
            device_id: Some("abc".into()),
            platform: Some("ios".into()),
            app_version: Some("1.2.3".into()),
            replaces: None,
        }
        .dispatch()
        .await
    }

    /// Si un listener de la transacción falla, tampoco queda el token.
    #[laravel::test(app = failing_listener)]
    async fn a_token_is_not_issued_without_its_webhook(app: Application) -> laravel::Result<()> {
        let user = User::factory().create().await?;

        app.post("/api/v1/auth/login")
            .json(json!({ "email": user.email, "password": "password", "device_name": "iPhone" }))
            .await
            .assert_status(500);

        assert_eq!(db::table("personal_access_tokens").count().await?, 0);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn publishes_issued_tokens_without_secrets(_app: Application) -> laravel::Result<()> {
        let http = client::fake().with("example.test/*", 200);
        let user = User::factory().create().await?;

        issue_token(&user).await?;
        assert_eq!(WebhookDelivery::query().count().await?, 0);

        WebhookEndpoint::factory().create().await?;
        issue_token(&user).await?;

        let delivery = WebhookDelivery::query().first_or_fail().await?;
        assert_eq!(delivery.event, EVENT);
        assert_eq!(delivery.status, DeliveryStatus::Delivered);
        assert_eq!(
            delivery.payload,
            json!({
                "user": { "id": user.id, "email": user.email },
                "token": { "name": "iPhone de Ada" },
                "client": { "platform": "ios", "app_version": "1.2.3" },
            }),
        );
        http.assert_sent_count(1);

        Ok(())
    }
}

mod screens {
    use super::*;

    #[laravel::test(app = internal_network)]
    async fn every_action_requires_the_permission(app: Application) -> laravel::Result<()> {
        let stranger = User::factory().create().await?;
        let delivery = WebhookDelivery::factory().exhausted(0).create().await?;
        let endpoint = WebhookEndpoint::find_or_fail(delivery.endpoint_id).await?;
        let path = format!("/webhooks/{}", endpoint.uuid);

        for page in [
            "/webhooks".to_owned(),
            "/webhooks/create".to_owned(),
            path.clone(),
            format!("{path}/edit"),
        ] {
            app.get(&page).await.assert_redirect_to("/login");
            app.get(&page).acting_as(&stranger).await.assert_forbidden();
            app.get(&page).acting_as(&manager().await?).await.assert_ok();
        }

        let input = form("Intruso", "https://hub.example.test/hooks", &["*"]);
        app.post("/webhooks")
            .acting_as(&stranger)
            .json(&input)
            .await
            .assert_forbidden();
        app.put(&path)
            .acting_as(&stranger)
            .json(&input)
            .await
            .assert_forbidden();
        app.delete(&path).acting_as(&stranger).await.assert_forbidden();
        app.post(format!("{path}/secret"))
            .acting_as(&stranger)
            .await
            .assert_forbidden();
        app.post(format!("{path}/deliveries/{}/retry", delivery.uuid))
            .acting_as(&stranger)
            .await
            .assert_forbidden();

        let unchanged = WebhookEndpoint::query().first_or_fail().await?;
        assert_eq!(WebhookEndpoint::query().count().await?, 1);
        assert_eq!(
            (&unchanged.name, unchanged.secret.reveal()?),
            (&endpoint.name, endpoint.secret.reveal()?)
        );
        assert_eq!(status_of(&delivery).await?, DeliveryStatus::Exhausted);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn endpoints_are_addressed_by_uuid(app: Application) -> laravel::Result<()> {
        let endpoint = WebhookEndpoint::factory().create().await?;

        app.get(format!("/webhooks/{}", endpoint.id))
            .acting_as(&manager().await?)
            .await
            .assert_not_found();

        Ok(())
    }

    #[laravel::test(app = internal_network)]
    async fn the_secret_is_generated_encrypted_and_shown_once(app: Application) -> laravel::Result<()> {
        let manager = manager().await?;

        app.post("/webhooks")
            .acting_as(&manager)
            .json(form("Panel central", "https://hub.example.test/hooks", &["*"]))
            .await
            .assert_redirect();

        let endpoint = WebhookEndpoint::query().first_or_fail().await?;
        assert_eq!(endpoint.name, "Panel central");
        assert_eq!(endpoint.created_by, Some(manager.id));
        assert_eq!(endpoint.secret.reveal()?.len(), 48);

        let secret = endpoint.secret.reveal()?.to_owned();
        let stored: Option<String> = db::table("webhook_endpoints").value("secret").await?;
        assert!(stored.is_some_and(|stored| !stored.contains(&secret)));
        assert!(json!(endpoint).get("secret").is_none());

        let path = format!("/webhooks/{}", endpoint.uuid);
        app.get(&path)
            .acting_as(&manager)
            .with_session(json!({ "webhooks.secret": "recién generado" }))
            .await
            .assert_inertia()
            .component("webhooks/Show")
            .equals("secret", "recién generado");
        app.get(&path)
            .acting_as(&manager)
            .await
            .assert_dont_see(endpoint.secret.reveal()?);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn invalid_endpoints_are_rejected(app: Application) -> laravel::Result<()> {
        let manager = manager().await?;

        app.post("/webhooks")
            .acting_as(&manager)
            .json(form("", "", &[]))
            .await
            .assert_invalid(&["name", "url", "events"]);
        app.post("/webhooks")
            .acting_as(&manager)
            .json(form("Raro", "https://8.8.8.8/hooks", &["orders.inventado"]))
            .await
            .assert_invalid(&["events.0"]);
        app.post("/webhooks")
            .acting_as(&manager)
            .json(form("Sin TLS", "http://8.8.8.8/hooks", &["*"]))
            .await
            .assert_invalid_messages(&[("url", "https")]);

        assert_eq!(WebhookEndpoint::query().count().await?, 0);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn an_endpoint_cannot_point_to_the_internal_network(app: Application) -> laravel::Result<()> {
        let manager = manager().await?;
        let endpoint = WebhookEndpoint::factory().create().await?;

        for (url, reason) in [
            ("https://127.0.0.1/hooks", "127.0.0.1"),
            ("https://127.1.2.3/hooks", "127.1.2.3"),
            ("https://0x7f.1/hooks", "127.0.0.1"),
            ("https://2130706433/hooks", "127.0.0.1"),
            ("https://[::1]/hooks", "::1"),
            ("https://169.254.169.254/latest/meta-data/", "169.254.169.254"),
            ("https://[fe80::1]/hooks", "fe80::1"),
            ("https://10.0.0.5/hooks", "10.0.0.5"),
            ("https://172.16.31.9/hooks", "172.16.31.9"),
            ("https://192.168.1.10/hooks", "192.168.1.10"),
            ("https://100.64.0.1/hooks", "100.64.0.1"),
            ("https://[fd00::1]/hooks", "fd00::1"),
            ("https://0.0.0.0/hooks", "0.0.0.0"),
            ("https://[::ffff:127.0.0.1]/hooks", "::ffff:127.0.0.1"),
            ("https://[64:ff9b::7f00:1]/hooks", "64:ff9b::"),
            ("https://[2002:7f00:1::]/hooks", "2002:7f00:1::"),
            ("https://localhost/hooks", "red interna"),
            ("https://receptor.invalid/hooks", "no resuelve"),
        ] {
            app.post("/webhooks")
                .acting_as(&manager)
                .json(form("Interno", url, &["*"]))
                .await
                .assert_invalid_messages(&[("url", reason)]);
        }

        app.post("/webhooks")
            .acting_as(&manager)
            .json(form("Sin host", "https:///", &["*"]))
            .await
            .assert_invalid(&["url"]);
        app.put(format!("/webhooks/{}", endpoint.uuid))
            .acting_as(&manager)
            .json(form("Reapuntado", "https://127.0.0.1:9200/_search", &["*"]))
            .await
            .assert_invalid(&["url"]);

        for url in ["https://8.8.8.8/hooks", "https://[2606:4700:4700::1111]/hooks"] {
            app.post("/webhooks")
                .acting_as(&manager)
                .json(form("Público", url, &["*"]))
                .await
                .assert_valid(&["url"])
                .assert_redirect();
        }

        assert_eq!(WebhookEndpoint::query().count().await?, 3);

        Ok(())
    }

    #[laravel::test(app = internal_network)]
    async fn private_networks_can_be_allowed(app: Application) -> laravel::Result<()> {
        for url in ["https://127.0.0.1/hooks", "https://receptor.invalid/hooks"] {
            app.post("/webhooks")
                .acting_as(&manager().await?)
                .json(form("Clúster", url, &["*"]))
                .await
                .assert_redirect();
        }

        assert_eq!(WebhookEndpoint::query().count().await?, 2);

        Ok(())
    }

    #[laravel::test(app = internal_network)]
    async fn editing_keeps_the_secret(app: Application) -> laravel::Result<()> {
        let endpoint = WebhookEndpoint::factory().create().await?;

        app.put(format!("/webhooks/{}", endpoint.uuid))
            .acting_as(&manager().await?)
            .json(json!({
                "name": "Otro nombre",
                "url": "https://otro.example.test/hooks",
                "events": [EVENT],
                "active": false,
            }))
            .await
            .assert_redirect_to(format!("/webhooks/{}", endpoint.uuid))
            .assert_session_missing("webhooks.secret");

        let updated = WebhookEndpoint::find_or_fail(endpoint.id).await?;
        assert_eq!(updated.name, "Otro nombre");
        assert_eq!(updated.url, "https://otro.example.test/hooks");
        assert_eq!(*updated.subscribed_events, [EVENT]);
        assert!(!updated.active);
        assert_eq!(updated.secret.reveal()?, endpoint.secret.reveal()?);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn the_secret_can_be_rotated(app: Application) -> laravel::Result<()> {
        let endpoint = WebhookEndpoint::factory().create().await?;

        let response = app
            .post(format!("/webhooks/{}/secret", endpoint.uuid))
            .acting_as(&manager().await?)
            .await;

        let rotated = WebhookEndpoint::find_or_fail(endpoint.id).await?;
        assert_ne!(rotated.secret.reveal()?, endpoint.secret.reveal()?);
        response
            .assert_redirect_to(format!("/webhooks/{}", endpoint.uuid))
            .assert_session_has("webhooks.secret", rotated.secret.reveal()?);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn the_list_filters_sorts_and_counts_what_is_open(app: Application) -> laravel::Result<()> {
        let manager = manager().await?;
        let live = WebhookEndpoint::factory().create().name("Integración viva").await?;
        WebhookEndpoint::factory().inactive().create().name("Apagada").await?;
        for delivery in [
            WebhookDelivery::factory(),
            WebhookDelivery::factory().retrying_in(60),
            WebhookDelivery::factory().delivered(0),
        ] {
            delivery.for_(WebhookDelivery::endpoint, &live).create().await?;
        }

        app.get("/webhooks?search=viva")
            .acting_as(&manager)
            .await
            .assert_inertia()
            .component("webhooks/Index")
            .has_count("endpoints.data", 1)
            .equals("endpoints.data.0.name", "Integración viva")
            .equals("endpoints.data.0.all_events", true)
            .equals("endpoints.data.0.open_deliveries", 2);
        app.get("/webhooks?active=false")
            .acting_as(&manager)
            .await
            .assert_inertia()
            .has_count("endpoints.data", 1)
            .equals("endpoints.data.0.name", "Apagada");
        app.get("/webhooks?sort=name&ascending=true")
            .acting_as(&manager)
            .await
            .assert_inertia()
            .equals("endpoints.data.0.name", "Apagada");
        app.get("/webhooks?sort=open")
            .acting_as(&manager)
            .await
            .assert_inertia()
            .equals("endpoints.data.0.name", "Integración viva");

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn deleting_an_endpoint_takes_its_deliveries(app: Application) -> laravel::Result<()> {
        let delivery = WebhookDelivery::factory().create().await?;
        let endpoint = WebhookEndpoint::find_or_fail(delivery.endpoint_id).await?;

        app.delete(format!("/webhooks/{}", endpoint.uuid))
            .acting_as(&manager().await?)
            .await
            .assert_redirect_to("/webhooks");

        app.assert_model_missing(&endpoint).await;
        app.assert_model_missing(&delivery).await;

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn the_detail_lists_and_filters_deliveries(app: Application) -> laravel::Result<()> {
        let manager = manager().await?;
        let endpoint = WebhookEndpoint::factory().create().await?;
        WebhookDelivery::factory().exhausted(0).create().await?;
        for delivery in [
            WebhookDelivery::factory().delivered(0),
            WebhookDelivery::factory().exhausted(0),
        ] {
            delivery.for_(WebhookDelivery::endpoint, &endpoint).create().await?;
        }

        let path = format!("/webhooks/{}", endpoint.uuid);
        app.get(&path)
            .acting_as(&manager)
            .await
            .assert_inertia()
            .has_count("deliveries", 2)
            .has_count("summary", 4)
            .equals("summary.0.count", 0)
            .equals("summary.2.label", "Entregado")
            .equals("summary.2.count", 1)
            .equals("summary.3.count", 1);
        app.get(format!("{path}?status=exhausted"))
            .acting_as(&manager)
            .await
            .assert_inertia()
            .has_count("deliveries", 1)
            .equals("deliveries.0.status", "exhausted");

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn an_exhausted_delivery_is_queued_again(app: Application) -> laravel::Result<()> {
        let events = event::fake().only::<WebhookDeliveryQueued>();
        let manager = manager().await?;
        let exhausted = WebhookDelivery::factory().exhausted(0).create().await?;
        let endpoint = WebhookEndpoint::find_or_fail(exhausted.endpoint_id).await?;
        let delivered = WebhookDelivery::factory()
            .delivered(0)
            .for_(WebhookDelivery::endpoint, &endpoint)
            .create()
            .await?;
        let foreign = WebhookDelivery::factory().exhausted(0).create().await?;
        let retry = |delivery: &WebhookDelivery| {
            app.post(format!(
                "/webhooks/{}/deliveries/{}/retry",
                endpoint.uuid, delivery.uuid
            ))
            .acting_as(&manager)
        };

        retry(&exhausted).await.assert_redirect();
        let queued = WebhookDelivery::find_or_fail(exhausted.id).await?;
        assert_eq!((queued.status, queued.attempts), (DeliveryStatus::Pending, 0));
        assert_eq!(queued.response_status, None);
        assert!(queued.last_error.is_some());
        events.assert_dispatched_times::<WebhookDeliveryQueued>(1);

        retry(&delivered).await.assert_redirect();
        assert_eq!(status_of(&delivered).await?, DeliveryStatus::Delivered);

        retry(&foreign).await.assert_not_found();
        assert_eq!(status_of(&foreign).await?, DeliveryStatus::Exhausted);
        events.assert_dispatched_times::<WebhookDeliveryQueued>(1);

        Ok(())
    }
}
