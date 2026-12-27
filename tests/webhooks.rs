use app::config::webhooks::{BACKOFF, EVENTS, Webhooks};
use app::core::access::Permission;
use app::core::contracts::webhooks::WebhookPublisher;
use app::core::webhooks::{Signature, sign, webhook_signed};
use app::models::{DeliveryStatus, User, WebhookDelivery, WebhookEndpoint};
use app::modules::auth::events::ApiTokenIssued;
use app::modules::webhooks::events::WebhookDeliveryQueued;
use laravel::db::{self, col, values};
use laravel::event;
use laravel::http::client;
use laravel::testing::prelude::*;
use serde_json::Value;

const EVENT: &str = "auth.api_token.issued";
const INBOUND_SECRET: &str = "secreto-del-emisor";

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

fn three_attempts() -> Application {
    app::testing::configure()
        .with_envs([("WEBHOOKS_ENABLED", "true"), ("WEBHOOKS_MAX_ATTEMPTS", "3")])
        .create()
}

fn batches_of_two() -> Application {
    app::testing::configure()
        .with_envs([("WEBHOOKS_ENABLED", "true"), ("WEBHOOKS_DISPATCH_BATCH", "2")])
        .create()
}

fn receiver(enabled: &'static str, secret: &'static str) -> Application {
    app::testing::configure()
        .with_envs([("WEBHOOKS_ENABLED", enabled), ("WEBHOOKS_INBOUND_SECRET", secret)])
        .with_routing(|routing, _| {
            routing.api(|route| {
                route
                    .post("/_test/hooks", async || "recibido")
                    .middleware(webhook_signed);
            });
        })
        .create()
}

fn receiving() -> Application {
    receiver("true", INBOUND_SECRET)
}

fn receiving_without_a_secret() -> Application {
    receiver("true", "")
}

fn receiving_with_the_module_off() -> Application {
    receiver("false", INBOUND_SECRET)
}

async fn manager() -> laravel::Result<User> {
    User::factory().allowed([Permission::WebhooksManage]).create().await
}

async fn publish(event: &str) -> laravel::Result<()> {
    laravel::resolve::<dyn WebhookPublisher>()
        .await?
        .publish(event, json!({ "id": 7, "total": "10.00" }))
        .await
}

async fn status_of(delivery: &WebhookDelivery) -> laravel::Result<DeliveryStatus> {
    Ok(WebhookDelivery::find_or_fail(delivery.id).await?.status)
}

fn form(name: &str, url: &str, events: &[&str]) -> Value {
    json!({ "name": name, "url": url, "events": events, "active": true })
}

mod outbox {
    use super::*;

    #[laravel::test(app = enabled)]
    async fn writes_a_row_per_active_and_subscribed_endpoint(_app: Application) -> laravel::Result<()> {
        let events = event::fake().only::<WebhookDeliveryQueued>();
        let all = WebhookEndpoint::factory().create().await?;
        let exact = WebhookEndpoint::factory().subscribed_to(&[EVENT]).create().await?;
        WebhookEndpoint::factory()
            .subscribed_to(&["orders.paid"])
            .create()
            .await?;
        WebhookEndpoint::factory().inactive().create().await?;

        publish(EVENT).await?;

        let deliveries = WebhookDelivery::query()
            .order_by(WebhookDelivery::id.asc())
            .get()
            .await?;
        let endpoints: Vec<_> = deliveries.iter().map(|delivery| delivery.endpoint_id).collect();
        assert_eq!(endpoints, [all.id, exact.id]);

        for delivery in &deliveries {
            assert_eq!((delivery.status, delivery.attempts), (DeliveryStatus::Pending, 0));
            assert_eq!(delivery.event, EVENT);
            assert_eq!(delivery.payload, json!({ "id": 7, "total": "10.00" }));
            assert!(delivery.next_attempt_at.is_some());
        }

        events.assert_dispatched_times::<WebhookDeliveryQueued>(2);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn rejects_an_event_outside_the_catalog(_app: Application) -> laravel::Result<()> {
        WebhookEndpoint::factory().create().await?;

        assert!(publish("orders.inventado").await.is_err());
        assert_eq!(WebhookDelivery::query().count().await?, 0);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn is_rolled_back_with_the_transaction(_app: Application) -> laravel::Result<()> {
        let http = client::fake();
        WebhookEndpoint::factory().create().await?;

        let result: laravel::Result<()> = db::transaction(async |_| {
            publish(EVENT).await?;

            Err(laravel::Error::msg("el pedido falló después de publicar"))
        })
        .await;

        assert!(result.is_err());
        assert_eq!(WebhookDelivery::query().count().await?, 0);
        http.assert_nothing_sent();

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn delivers_only_after_the_commit(_app: Application) -> laravel::Result<()> {
        let http = client::fake();
        WebhookEndpoint::factory().create().await?;

        db::transaction(async |_| {
            publish(EVENT).await?;
            http.assert_nothing_sent();

            Ok(())
        })
        .await?;

        http.assert_sent_count(1);

        Ok(())
    }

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

mod delivering {
    use super::*;

    async fn attempt(delivery: &WebhookDelivery) -> laravel::Result<WebhookDelivery> {
        WebhookDeliveryQueued {
            delivery_id: delivery.id,
            event: delivery.event.clone(),
        }
        .dispatch()
        .await?;

        WebhookDelivery::find_or_fail(delivery.id).await
    }

    #[laravel::test(app = enabled)]
    async fn a_2xx_closes_the_delivery(_app: Application) -> laravel::Result<()> {
        let _http = client::fake().with("example.test/*", 204);
        let delivery = WebhookDelivery::factory().create().await?;

        let delivery = attempt(&delivery).await?;

        assert_eq!((delivery.status, delivery.attempts), (DeliveryStatus::Delivered, 1));
        assert_eq!(delivery.response_status, Some(204));
        assert!(delivery.delivered_at.is_some());
        assert_eq!((delivery.next_attempt_at, delivery.last_error), (None, None));

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn the_request_is_signed_and_identifies_the_delivery(_app: Application) -> laravel::Result<()> {
        let http = client::fake().with("example.test/*", 200);
        let delivery = WebhookDelivery::factory().create().await?;
        let endpoint = WebhookEndpoint::find_or_fail(delivery.endpoint_id).await?;

        attempt(&delivery).await?;

        http.assert_sent(|request| {
            let body: Value = request.json().unwrap();
            let signature = Signature::parse(request.header("X-Kore-Signature").unwrap()).unwrap();
            let now = laravel::now().timestamp().as_second();

            request.method() == "POST"
                && request.url() == endpoint.url
                && request.has_header("content-type", "application/json")
                && request.has_header("X-Kore-Event", EVENT)
                && request.has_header("X-Kore-Delivery", &delivery.uuid.to_string())
                && body["id"] == delivery.uuid.to_string()
                && body["event"] == EVENT
                && body["attempt"] == 1
                && body["data"] == delivery.payload
                && body["created_at"].as_str().unwrap().ends_with("+00:00")
                && signature.verifies(&endpoint.secret, request.body(), 300, now)
        });

        Ok(())
    }

    #[laravel::test(app = three_attempts)]
    async fn a_failure_backs_off_until_the_attempts_run_out(app: Application) -> laravel::Result<()> {
        let _http = client::fake().with("example.test/*", 503);
        app.freeze_second();
        let delivery = WebhookDelivery::factory().create().await?;

        let first = attempt(&delivery).await?;
        assert_eq!((first.status, first.attempts), (DeliveryStatus::Failed, 1));
        assert_eq!(first.response_status, Some(503));
        assert_eq!(first.last_error.as_deref(), Some("HTTP 503"));
        assert_eq!(first.next_attempt_at, Some((laravel::now() + 60.seconds()).timestamp()));

        let second = attempt(&delivery).await?;
        assert_eq!(second.attempts, 2);
        assert_eq!(
            second.next_attempt_at,
            Some((laravel::now() + 300.seconds()).timestamp())
        );

        let third = attempt(&delivery).await?;
        assert_eq!((third.status, third.attempts), (DeliveryStatus::Exhausted, 3));
        assert_eq!(third.next_attempt_at, None);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn an_unreadable_secret_does_not_stop_the_others(app: Application) -> laravel::Result<()> {
        let _http = client::fake().with("example.test/*", 200);
        let broken = WebhookDelivery::factory().create().await?;
        let healthy = WebhookDelivery::factory().create().await?;
        db::table("webhook_endpoints")
            .filter(col("id").eq(broken.endpoint_id.cast_signed()))
            .update(values! { secret: "cifrado con otra APP_KEY" })
            .await?;

        app.command("webhooks:dispatch").await.assert_successful();

        assert_eq!(status_of(&healthy).await?, DeliveryStatus::Delivered);
        let broken = WebhookDelivery::find_or_fail(broken.id).await?;
        assert_eq!((broken.status, broken.attempts), (DeliveryStatus::Failed, 1));
        assert!(broken.next_attempt_at.is_some_and(|at| at > laravel::now().timestamp()));

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn a_connection_error_is_noted_without_failing_the_job(_app: Application) -> laravel::Result<()> {
        let _http = client::fake().with("example.test/*", client::failed_connection());
        let delivery = WebhookDelivery::factory().create().await?;

        let delivery = attempt(&delivery).await?;

        assert_eq!((delivery.status, delivery.attempts), (DeliveryStatus::Failed, 1));
        assert_eq!(delivery.response_status, None);
        assert!(delivery.last_error.is_some_and(|error| !error.is_empty()));

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn a_redirect_is_a_failure(_app: Application) -> laravel::Result<()> {
        let http = client::fake().with(
            "example.test/*",
            client::response()
                .status(302)
                .header("location", "https://169.254.169.254/"),
        );
        let delivery = WebhookDelivery::factory().create().await?;

        let delivery = attempt(&delivery).await?;

        assert_eq!(delivery.last_error.as_deref(), Some("HTTP 302"));
        http.assert_sent_count(1);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn an_internal_address_is_never_contacted(_app: Application) -> laravel::Result<()> {
        let http = client::fake();
        let endpoint = WebhookEndpoint::factory()
            .create()
            .url("https://169.254.169.254/latest/meta-data/")
            .await?;
        let delivery = WebhookDelivery::factory()
            .for_(WebhookDelivery::endpoint, &endpoint)
            .create()
            .await?;

        let delivery = attempt(&delivery).await?;

        assert_eq!(delivery.status, DeliveryStatus::Failed);
        assert!(
            delivery
                .last_error
                .is_some_and(|error| error.contains("169.254.169.254"))
        );
        http.assert_nothing_sent();

        Ok(())
    }

    /// Sin fake: el nombre resuelve a una dirección interna y el cliente se niega a conectar.
    #[laravel::test(app = enabled)]
    async fn a_name_that_resolves_to_an_internal_address_is_refused(_app: Application) -> laravel::Result<()> {
        let endpoint = WebhookEndpoint::factory()
            .create()
            .url("https://localhost:1/hooks")
            .await?;
        let delivery = WebhookDelivery::factory()
            .for_(WebhookDelivery::endpoint, &endpoint)
            .create()
            .await?;

        let delivery = attempt(&delivery).await?;

        assert_eq!(delivery.status, DeliveryStatus::Failed);
        assert!(delivery.last_error.is_some_and(|error| error.contains("red interna")));

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn a_closed_or_missing_delivery_is_not_sent(_app: Application) -> laravel::Result<()> {
        let http = client::fake();
        let delivery = WebhookDelivery::factory().delivered(0).create().await?;

        attempt(&delivery).await?;
        WebhookDeliveryQueued {
            delivery_id: 9_999,
            event: EVENT.into(),
        }
        .dispatch()
        .await?;

        http.assert_nothing_sent();

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn a_disabled_endpoint_closes_it_without_spending_attempts(_app: Application) -> laravel::Result<()> {
        let http = client::fake();
        let endpoint = WebhookEndpoint::factory().inactive().create().await?;
        let delivery = WebhookDelivery::factory()
            .for_(WebhookDelivery::endpoint, &endpoint)
            .create()
            .await?;

        let delivery = attempt(&delivery).await?;

        http.assert_nothing_sent();
        assert_eq!((delivery.status, delivery.attempts), (DeliveryStatus::Exhausted, 0));
        assert!(delivery.last_error.is_some_and(|error| error.contains("desactivado")));

        Ok(())
    }
}

mod commands {
    use super::*;

    #[laravel::test(app = enabled)]
    async fn dispatch_sends_only_what_is_due(app: Application) -> laravel::Result<()> {
        let http = client::fake();
        let due = WebhookDelivery::factory().create().await?;
        let later = WebhookDelivery::factory().retrying_in(3_600).create().await?;
        WebhookDelivery::factory().delivered(0).create().await?;
        WebhookDelivery::factory().exhausted(0).create().await?;

        app.command("webhooks:dispatch").await.assert_successful();

        http.assert_sent_count(1);
        assert_eq!(status_of(&due).await?, DeliveryStatus::Delivered);
        assert_eq!(status_of(&later).await?, DeliveryStatus::Failed);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn dispatch_can_be_rehearsed(app: Application) -> laravel::Result<()> {
        let http = client::fake();
        let delivery = WebhookDelivery::factory().create().await?;

        app.command("webhooks:dispatch --dry-run")
            .await
            .assert_successful()
            .assert_error_output_contains("se intentarían 1 entrega(s)");

        http.assert_nothing_sent();
        assert_eq!(status_of(&delivery).await?, DeliveryStatus::Pending);

        Ok(())
    }

    #[laravel::test(app = batches_of_two)]
    async fn dispatch_respects_the_batch(app: Application) -> laravel::Result<()> {
        let http = client::fake();
        WebhookDelivery::factory().count(5).create().await?;

        app.command("webhooks:dispatch").await.assert_successful();
        http.assert_sent_count(2);

        app.command("webhooks:dispatch --limit=1").await.assert_successful();
        http.assert_sent_count(3);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn prune_takes_only_old_closed_deliveries(app: Application) -> laravel::Result<()> {
        WebhookDelivery::factory().delivered(40).create().await?;
        WebhookDelivery::factory().exhausted(40).create().await?;
        let recent = WebhookDelivery::factory().delivered(5).create().await?;
        let open = WebhookDelivery::factory()
            .retrying_in(600)
            .create()
            .created_at(laravel::now() - (40 * 24).hours())
            .await?;

        app.command("webhooks:prune --dry-run")
            .await
            .assert_successful()
            .assert_error_output_contains("se borrarían 2 entrega(s)");
        assert_eq!(WebhookDelivery::query().count().await?, 4);

        app.command("webhooks:prune").await.assert_successful();
        let left = WebhookDelivery::query()
            .order_by(WebhookDelivery::id.asc())
            .pluck(WebhookDelivery::id)
            .await?;
        assert_eq!(left, [recent.id, open.id]);

        app.command("webhooks:prune --days=3").await.assert_successful();
        app.assert_model_missing(&recent).await;
        app.assert_model_exists(&open).await;

        Ok(())
    }
}

mod receiving {
    use super::*;

    const BODY: &str = r#"{"event": "orders.created",  "name": "  con espacios  "}"#;

    fn header(secret: &str, offset: i64) -> laravel::Result<String> {
        sign(secret, laravel::now().timestamp().as_second() + offset, BODY.as_bytes())
    }

    async fn post(app: &Application, header: &str, body: &'static str) -> laravel::testing::TestResponse {
        app.post("/api/_test/hooks")
            .header("x-kore-signature", header)
            .header("content-type", "application/json")
            .body(body)
            .await
    }

    #[laravel::test(app = receiving)]
    async fn only_a_fresh_signature_of_the_exact_body_gets_in(app: Application) -> laravel::Result<()> {
        post(&app, &header(INBOUND_SECRET, 0)?, BODY).await.assert_ok();

        post(&app, &header("otro-secreto", 0)?, BODY)
            .await
            .assert_unauthorized();
        post(&app, &header(INBOUND_SECRET, 0)?, r#"{"event":"orders.deleted"}"#)
            .await
            .assert_unauthorized();
        post(&app, &header(INBOUND_SECRET, -600)?, BODY)
            .await
            .assert_unauthorized();
        post(&app, &header(INBOUND_SECRET, 600)?, BODY)
            .await
            .assert_unauthorized();
        post(&app, "sin formato", BODY).await.assert_unauthorized();
        app.post("/api/_test/hooks").await.assert_unauthorized();

        Ok(())
    }

    #[laravel::test(app = receiving_without_a_secret)]
    async fn without_a_secret_the_route_does_not_exist(app: Application) -> laravel::Result<()> {
        post(&app, &header(INBOUND_SECRET, 0)?, BODY).await.assert_not_found();

        Ok(())
    }

    #[laravel::test(app = receiving_with_the_module_off)]
    async fn with_the_module_off_the_route_does_not_exist(app: Application) -> laravel::Result<()> {
        post(&app, &header(INBOUND_SECRET, 0)?, BODY).await.assert_not_found();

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
            (&unchanged.name, &*unchanged.secret),
            (&endpoint.name, &*endpoint.secret)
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
        assert_eq!(endpoint.secret.len(), 48);

        let stored: Option<String> = db::table("webhook_endpoints").value("secret").await?;
        assert!(stored.is_some_and(|stored| !stored.contains(&*endpoint.secret)));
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
            .assert_dont_see(&endpoint.secret);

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
        assert_eq!(*updated.secret, *endpoint.secret);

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
        assert_ne!(*rotated.secret, *endpoint.secret);
        response
            .assert_redirect_to(format!("/webhooks/{}", endpoint.uuid))
            .assert_session_has("webhooks.secret", rotated.secret.as_str());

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

mod toggle {
    use super::*;

    #[laravel::test]
    async fn off_hides_everything_but_the_tables(app: Application) -> laravel::Result<()> {
        let http = client::fake();
        let user = User::factory().allowed([Permission::WebhooksManage]).create().await?;
        let delivery = WebhookDelivery::factory().create().await?;

        app.get("/webhooks").acting_as(&user).await.assert_not_found();
        app.command("webhooks:dispatch").await.assert_failed();
        app.command("webhooks:prune").await.assert_failed();
        assert!(laravel::resolve::<dyn WebhookPublisher>().await.is_err());

        ApiTokenIssued {
            user,
            token_id: 7,
            token_name: "CLI".into(),
            device_id: None,
            platform: None,
            app_version: None,
            replaces: None,
        }
        .dispatch()
        .await?;
        WebhookDeliveryQueued {
            delivery_id: delivery.id,
            event: EVENT.into(),
        }
        .dispatch()
        .await?;

        http.assert_nothing_sent();
        assert_eq!(WebhookDelivery::query().count().await?, 1);
        app.command("schedule:list")
            .await
            .assert_successful()
            .assert_output_missing("webhooks:");

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn on_schedules_both_commands(app: Application) {
        app.command("schedule:list")
            .await
            .assert_successful()
            .assert_output_contains("webhooks:dispatch")
            .assert_output_contains("webhooks:prune");
    }

    #[laravel::test]
    async fn the_defaults_are_safe(app: Application) {
        let config = app.config().section::<Webhooks>();

        assert!(config.require_https);
        assert!(!config.allow_private_networks);
        assert_eq!(config.inbound_secret, None);
        assert_eq!(config.tolerance_seconds, 300);
        assert!(BACKOFF.is_sorted());
        assert!(config.max_attempts as usize > BACKOFF.len());
        assert!(EVENTS.iter().any(|(name, _)| *name == EVENT));
    }
}
