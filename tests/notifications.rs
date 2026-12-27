use std::io;
use std::sync::mpsc;

use app::config::api::Api;
use app::config::notifications::{Notifications, default_channels};
use app::core::contracts::notifications::{NotificationCategory, NotificationPayload, Notifier};
use app::models::{Device, Notification, NotificationPreference, User};
use app::modules::auth::events::ApiTokenIssued;
use laravel::auth::PersonalAccessToken;
use laravel::mail::{self, Message};
use laravel::testing::prelude::*;
use serde_json::Value;

const INBOX: &str = "/api/v1/me/notifications";
const PREFERENCES: &str = "/api/v1/me/notification-preferences";

fn enabled() -> Application {
    app::testing::configure()
        .with_env("NOTIFICATIONS_ENABLED", "true")
        .create()
}

fn with_devices() -> Application {
    app::testing::configure()
        .with_envs([("NOTIFICATIONS_ENABLED", "true"), ("DEVICES_ENABLED", "true")])
        .create()
}

fn without_api() -> Application {
    app::testing::configure()
        .with_envs([("NOTIFICATIONS_ENABLED", "true"), ("API_ENABLED", "false")])
        .create()
}

async fn notify(user_ids: &[u64], payload: NotificationPayload) -> laravel::Result<()> {
    laravel::resolve::<dyn Notifier>()
        .await?
        .notify_many(user_ids, payload)
        .await
}

fn payload(category: NotificationCategory) -> NotificationPayload {
    NotificationPayload {
        category,
        url: Some("/notifications".into()),
        data: json!({ "token_id": 7 }),
        ..NotificationPayload::new("Nuevo inicio de sesión", "Se emitió un token.")
    }
}

/// Avisos en la bandeja de `user`, sin pasar por `Notifier`.
async fn seed(user: &User, count: usize) -> laravel::Result<Vec<Notification>> {
    Notification::factory()
        .count(count)
        .for_(Notification::user, user)
        .create()
        .await
}

async fn unread(user: &User) -> laravel::Result<u64> {
    Notification::unread_of(user).count().await
}

async fn bearer(user: &User) -> laravel::Result<String> {
    Ok(PersonalAccessToken::create(user, "iPhone")
        .await?
        .plain_text()
        .to_owned())
}

async fn prefer(user: &User, in_app: bool, mail: bool, push: bool) -> laravel::Result<()> {
    NotificationPreference::factory()
        .for_(NotificationPreference::user, user)
        .channels(in_app, mail, push)
        .create()
        .await?;

    Ok(())
}

mod notifier {
    use super::*;

    #[laravel::test(app = enabled)]
    async fn the_notice_is_stored_and_emailed(_app: Application) -> laravel::Result<()> {
        let mail = mail::fake();
        let user = User::factory().create().await?;

        notify(&[user.id], payload(NotificationCategory::Account)).await?;

        let stored = Notification::query().sole().await?;
        assert_eq!(
            (stored.user_id, stored.category),
            (user.id, NotificationCategory::Account)
        );
        assert_eq!(stored.title, "Nuevo inicio de sesión");
        assert_eq!(stored.body, "Se emitió un token.");
        assert_eq!(stored.url.as_deref(), Some("/notifications"));
        assert_eq!(stored.data, json!({ "token_id": 7 }));
        assert_eq!(stored.read_at, None);

        mail.assert_queued_where::<Message>(|email| {
            let html = email.html().unwrap();

            email.has_to(&user.email)
                && email.subject() == "Nuevo inicio de sesión"
                && html.contains("Se emitió un token.")
                && html.contains("http://localhost:8000/notifications")
                && html.contains("Abrir")
        });

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn an_email_without_url_has_no_button(_app: Application) -> laravel::Result<()> {
        let mail = mail::fake();
        let user = User::factory().create().await?;

        notify(&[user.id], NotificationPayload::new("Hola", "Qué tal")).await?;

        mail.assert_queued_where::<Message>(|email| !email.html().unwrap().contains("Abrir"));

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn the_category_decides_the_default_channels(_app: Application) -> laravel::Result<()> {
        let mail = mail::fake();
        let user = User::factory().create().await?;

        notify(&[user.id], payload(NotificationCategory::Activity)).await?;

        assert_eq!(unread(&user).await?, 1);
        mail.assert_nothing_sent();

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn a_saved_preference_beats_the_default(_app: Application) -> laravel::Result<()> {
        let mail = mail::fake();
        let user = User::factory().create().await?;
        prefer(&user, true, false, false).await?;

        notify(&[user.id], payload(NotificationCategory::Account)).await?;

        assert_eq!(unread(&user).await?, 1);
        mail.assert_nothing_sent();

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn a_channel_the_notice_forbids_is_never_used(_app: Application) -> laravel::Result<()> {
        let mail = mail::fake();
        let user = User::factory().create().await?;
        prefer(&user, true, true, false).await?;

        notify(
            &[user.id],
            NotificationPayload {
                mail: false,
                ..payload(NotificationCategory::Account)
            },
        )
        .await?;

        assert_eq!(unread(&user).await?, 1);
        mail.assert_nothing_sent();

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn nothing_reaches_who_silenced_the_category(_app: Application) -> laravel::Result<()> {
        let mail = mail::fake();
        let user = User::factory().create().await?;
        prefer(&user, false, false, false).await?;

        notify(&[user.id], payload(NotificationCategory::Account)).await?;

        assert_eq!(Notification::query().count().await?, 0);
        mail.assert_nothing_sent();

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn each_existing_recipient_gets_one_notice(_app: Application) -> laravel::Result<()> {
        let mail = mail::fake();
        let [ada, lin] = [User::factory().create().await?, User::factory().create().await?];

        notify(
            &[ada.id, lin.id, ada.id, 0, 999_999],
            payload(NotificationCategory::System),
        )
        .await?;

        assert_eq!((unread(&ada).await?, unread(&lin).await?), (1, 1));
        mail.assert_queued_times::<Message>(2);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn missing_recipients_are_not_an_error(_app: Application) -> laravel::Result<()> {
        let mail = mail::fake();

        notify(&[999_999], payload(NotificationCategory::System)).await?;
        notify(&[], payload(NotificationCategory::System)).await?;

        assert_eq!(Notification::query().count().await?, 0);
        mail.assert_nothing_sent();

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn issuing_a_token_notifies_its_owner(_app: Application) -> laravel::Result<()> {
        let mail = mail::fake();
        let [ada, lin] = [User::factory().create().await?, User::factory().create().await?];

        issued(&ada).dispatch().await?;

        let notice = Notification::query().sole().await?;
        assert_eq!(
            (notice.user_id, notice.category),
            (ada.id, NotificationCategory::Account)
        );
        assert_eq!(notice.title, "Nuevo inicio de sesión por API");
        assert_eq!(notice.body, "Se emitió un token para «iPhone de Ada».");
        assert_eq!(
            notice.data,
            json!({ "token_id": 7, "device_id": "device-1", "platform": "ios", "app_version": "2.4.0" }),
        );
        assert_eq!(unread(&lin).await?, 0);
        mail.assert_queued_to::<Message>(&ada);

        Ok(())
    }
}

fn issued(user: &User) -> ApiTokenIssued {
    ApiTokenIssued {
        user: user.clone(),
        token_id: 7,
        token_name: "iPhone de Ada".into(),
        device_id: Some("device-1".into()),
        platform: Some("ios".into()),
        app_version: Some("2.4.0".into()),
        replaces: None,
    }
}

mod push {
    use super::*;

    #[derive(Clone)]
    struct Log(mpsc::Sender<Vec<u8>>);

    impl io::Write for Log {
        fn write(&mut self, line: &[u8]) -> io::Result<usize> {
            self.0.send(line.to_vec()).map_err(io::Error::other)?;

            Ok(line.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// Lo que el canal de push deja en el log al avisar a quien lo tiene encendido.
    async fn logged(user: &User, payload: NotificationPayload) -> laravel::Result<String> {
        let (sender, log) = mpsc::channel();
        let writer = Log(sender);
        let subscriber = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_writer(move || writer.clone())
            .finish();
        let _guard = tracing::subscriber::set_default(subscriber);

        notify(&[user.id], payload).await?;

        let lines = String::from_utf8(log.try_iter().flatten().collect())?;

        Ok(lines
            .lines()
            .filter(|line| line.contains("notifications.push"))
            .collect())
    }

    async fn subscriber(tokens: &[&str]) -> laravel::Result<User> {
        let user = User::factory().create().await?;
        prefer(&user, true, false, true).await?;

        for token in tokens {
            Device::factory()
                .for_(Device::user, &user)
                .create()
                .push_token(*token)
                .await?;
        }

        Ok(user)
    }

    #[laravel::test(app = with_devices)]
    async fn the_log_counts_the_tokens_without_revealing_them(_app: Application) -> laravel::Result<()> {
        let user = subscriber(&["token-secreto-1", "token-secreto-2"]).await?;

        let line = logged(&user, payload(NotificationCategory::Account)).await?;

        assert!(line.contains(&format!("user_id={}", user.id)), "{line}");
        assert!(line.contains("tokens=2"), "{line}");
        assert!(line.contains("Nuevo inicio de sesión"), "{line}");
        assert!(!line.contains("token-secreto"), "{line}");
        assert!(!line.contains("Se emitió un token."), "{line}");

        Ok(())
    }

    #[laravel::test(app = with_devices)]
    async fn nothing_is_logged_without_tokens_or_permission(_app: Application) -> laravel::Result<()> {
        let without_tokens = subscriber(&[]).await?;
        assert_eq!(
            logged(&without_tokens, payload(NotificationCategory::Account)).await?,
            ""
        );

        let user = subscriber(&["token"]).await?;
        let forbidden = NotificationPayload {
            push: false,
            ..payload(NotificationCategory::Account)
        };
        assert_eq!(logged(&user, forbidden).await?, "");

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn without_the_devices_module_the_notice_is_still_stored(_app: Application) -> laravel::Result<()> {
        let user = subscriber(&["token"]).await?;

        let line = logged(&user, payload(NotificationCategory::Account)).await?;

        assert!(line.contains("sin directorio de tokens"), "{line}");
        assert_eq!(unread(&user).await?, 1);

        Ok(())
    }
}

mod pages {
    use super::*;

    #[laravel::test(app = enabled)]
    async fn the_inbox_requires_a_verified_session(app: Application) -> laravel::Result<()> {
        app.get("/notifications").await.assert_redirect_to("/login");

        let user = User::factory().unverified().create().await?;
        app.get("/notifications")
            .acting_as(&user)
            .await
            .assert_redirect_to("/email/verify");
        app.get("/user/profile")
            .acting_as(&user)
            .await
            .assert_inertia()
            .equals("bell", Value::Null);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn the_inbox_shows_only_own_notices(app: Application) -> laravel::Result<()> {
        let [ada, lin] = [User::factory().create().await?, User::factory().create().await?];
        let own = &seed(&ada, 1).await?[0];
        seed(&lin, 1).await?;

        app.get("/notifications")
            .acting_as(&ada)
            .await
            .assert_inertia()
            .component("notifications/Index")
            .has_count("notifications.data", 1)
            .equals("notifications.data.0.title", own.title.as_str())
            .equals("notifications.data.0.category", "Sistema")
            .equals("notifications.data.0.unread", true)
            .has_count("categories", NotificationCategory::ALL.len());

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn the_inbox_is_filtered_and_paginated(app: Application) -> laravel::Result<()> {
        let user = User::factory().create().await?;
        seed(&user, 16).await?;
        Notification::factory()
            .for_(Notification::user, &user)
            .category(NotificationCategory::Account)
            .read(1)
            .create()
            .await?;

        for (query, total) in [
            ("", 17),
            ("?category=account", 1),
            ("?category=account&unread=true", 0),
            ("?unread=1", 16),
            ("?category=inventada", 17),
        ] {
            app.get(format!("/notifications{query}"))
                .acting_as(&user)
                .await
                .assert_inertia()
                .equals("notifications.total", total);
        }
        app.get("/notifications")
            .acting_as(&user)
            .await
            .assert_inertia()
            .has_count("notifications.data", 15);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn the_bell_counts_every_unread_and_shows_the_latest_five(app: Application) -> laravel::Result<()> {
        let [ada, lin] = [User::factory().create().await?, User::factory().create().await?];
        seed(&ada, 6).await?;
        let latest = &seed(&ada, 1).await?[0];

        app.get("/dashboard")
            .acting_as(&ada)
            .await
            .assert_inertia()
            .equals("bell.unread", 7)
            .equals("bell.poll_seconds", 30)
            .has_count("bell.latest", 5)
            .equals("bell.latest.0.id", latest.id.to_string());
        app.get("/notifications/bell")
            .acting_as(&lin)
            .await
            .assert_ok()
            .assert_exact_json(json!({ "unread": 0, "latest": [], "poll_seconds": 30 }));

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn a_notice_is_marked_as_read_once(app: Application) -> laravel::Result<()> {
        let user = User::factory().create().await?;
        let notice = &seed(&user, 2).await?[0];
        let read = || app.post(format!("/notifications/{}/read", notice.id)).acting_as(&user);

        read().await.assert_redirect();
        assert_eq!(unread(&user).await?, 1);
        let first = notice.fresh().await?.unwrap().read_at;

        app.travel(1.hour());
        read().await.assert_redirect();
        assert!(first.is_some());
        assert_eq!(notice.fresh().await?.unwrap().read_at, first);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn a_foreign_notice_is_not_found(app: Application) -> laravel::Result<()> {
        let [ada, lin] = [User::factory().create().await?, User::factory().create().await?];
        let foreign = &seed(&lin, 1).await?[0];

        app.post(format!("/notifications/{}/read", foreign.id))
            .acting_as(&ada)
            .await
            .assert_not_found();

        assert_eq!(unread(&lin).await?, 1);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn all_own_notices_are_marked_as_read(app: Application) -> laravel::Result<()> {
        let [ada, lin] = [User::factory().create().await?, User::factory().create().await?];
        seed(&ada, 2).await?;
        seed(&lin, 1).await?;

        app.post("/notifications/read-all")
            .acting_as(&ada)
            .await
            .assert_redirect();

        assert_eq!((unread(&ada).await?, unread(&lin).await?), (0, 1));

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn preferences_start_from_the_defaults_and_are_saved(app: Application) -> laravel::Result<()> {
        let user = User::factory().create().await?;

        app.get("/notifications/preferences")
            .acting_as(&user)
            .await
            .assert_inertia()
            .component("notifications/Preferences")
            .equals("push_available", false)
            .equals(
                "preferences",
                json!([
                    { "category": "system", "label": "Sistema", "in_app": true, "mail": true, "push": false },
                    { "category": "account", "label": "Cuenta", "in_app": true, "mail": true, "push": false },
                    { "category": "activity", "label": "Actividad", "in_app": true, "mail": false, "push": false },
                ]),
            );

        let save = |preferences: Value| {
            app.put("/notifications/preferences")
                .acting_as(&user)
                .json(json!({ "preferences": preferences }))
        };
        save(json!([
            { "category": "system", "in_app": true, "mail": true, "push": false },
            { "category": "account", "in_app": true, "mail": false, "push": false },
        ]))
        .await
        .assert_redirect();
        save(json!([{ "category": "account", "in_app": false, "mail": false, "push": true }]))
            .await
            .assert_redirect();

        app.get("/notifications/preferences")
            .acting_as(&user)
            .await
            .assert_inertia()
            .equals("preferences.0.mail", true)
            .equals(
                "preferences.1",
                json!({ "category": "account", "label": "Cuenta", "in_app": false, "mail": false, "push": true }),
            );
        assert_eq!(NotificationPreference::query().count().await?, 2);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn an_unknown_category_is_rejected(app: Application) -> laravel::Result<()> {
        let user = User::factory().create().await?;

        app.put("/notifications/preferences")
            .acting_as(&user)
            .json(json!({
                "preferences": [{ "category": "inventada", "in_app": true, "mail": true, "push": true }],
            }))
            .await
            .assert_invalid(&["preferences.0.category"]);

        assert_eq!(NotificationPreference::query().count().await?, 0);

        Ok(())
    }

    #[laravel::test(app = with_devices)]
    async fn push_is_offered_with_the_devices_module(app: Application) -> laravel::Result<()> {
        let user = User::factory().create().await?;

        app.get("/notifications/preferences")
            .acting_as(&user)
            .await
            .assert_inertia()
            .equals("push_available", true);

        Ok(())
    }
}

mod api {
    use super::*;

    #[laravel::test(app = enabled)]
    async fn guests_are_rejected(app: Application) {
        for path in [INBOX, PREFERENCES] {
            app.get(path)
                .await
                .assert_unauthorized()
                .assert_json_path("error.code", "unauthenticated");
        }
    }

    #[laravel::test(app = enabled)]
    async fn the_inbox_lists_own_notices_with_the_counter(app: Application) -> laravel::Result<()> {
        let [ada, lin] = [User::factory().create().await?, User::factory().create().await?];
        notify(
            &[ada.id],
            NotificationPayload {
                mail: false,
                ..payload(NotificationCategory::Account)
            },
        )
        .await?;
        Notification::factory()
            .for_(Notification::user, &ada)
            .read(1)
            .create()
            .await?;
        seed(&lin, 1).await?;

        app.get(INBOX)
            .token(bearer(&ada).await?)
            .await
            .assert_ok()
            .assert_exact_json_structure(json!({
                "data": { "*": ["id", "category", "title", "body", "url", "payload", "read", "read_at", "created_at"] },
                "meta": ["next_cursor", "prev_cursor", "per_page", "unread_count"],
            }))
            .assert_json_count_at("data", 2)
            .assert_json_path("meta.unread_count", 1)
            .assert_json_path("data.1.category", "account")
            .assert_json_path("data.1.url", "/notifications")
            .assert_json_path("data.1.payload.token_id", 7);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn the_inbox_is_filtered_and_its_page_size_is_capped(app: Application) -> laravel::Result<()> {
        let user = User::factory().create().await?;
        let token = bearer(&user).await?;
        seed(&user, 2).await?;
        Notification::factory()
            .for_(Notification::user, &user)
            .category(NotificationCategory::Account)
            .read(1)
            .create()
            .await?;

        for (query, count) in [("category=account", 1), ("unread=1", 2), ("per_page=1", 1)] {
            app.get(format!("{INBOX}?{query}"))
                .token(&token)
                .await
                .assert_ok()
                .assert_json_count_at("data", count);
        }

        let maximum = app.config().section::<Api>().per_page_max;
        app.get(format!("{INBOX}?per_page=100000"))
            .token(&token)
            .await
            .assert_json_path("meta.per_page", maximum);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn reading_a_notice_returns_the_counter(app: Application) -> laravel::Result<()> {
        let user = User::factory().create().await?;
        let notice = &seed(&user, 2).await?[0];

        app.post(format!("{INBOX}/{}/read", notice.id))
            .token(bearer(&user).await?)
            .await
            .assert_ok()
            .assert_json_path("data.read", true)
            .assert_json_path_where("data.read_at", |date: String| !date.is_empty())
            .assert_json_path("meta", json!({ "unread_count": 1 }));

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn a_foreign_notice_is_not_found(app: Application) -> laravel::Result<()> {
        let [ada, lin] = [User::factory().create().await?, User::factory().create().await?];
        let token = bearer(&ada).await?;
        let foreign = &seed(&lin, 1).await?[0];

        for id in [foreign.id.to_string(), "no-es-un-uuid".into()] {
            app.post(format!("{INBOX}/{id}/read"))
                .token(&token)
                .await
                .assert_not_found()
                .assert_json_path("error.code", "not_found");
        }
        assert_eq!(unread(&lin).await?, 1);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn all_notices_are_marked_as_read(app: Application) -> laravel::Result<()> {
        let user = User::factory().create().await?;
        seed(&user, 3).await?;

        app.post(format!("{INBOX}/read-all"))
            .token(bearer(&user).await?)
            .await
            .assert_ok()
            .assert_exact_json(json!({ "data": { "marked": 3, "unread_count": 0 } }));

        assert_eq!(unread(&user).await?, 0);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn a_preference_is_saved_and_the_catalog_returned(app: Application) -> laravel::Result<()> {
        let user = User::factory().create().await?;
        let token = bearer(&user).await?;

        app.get(PREFERENCES)
            .token(&token)
            .await
            .assert_ok()
            .assert_json_count_at("data", NotificationCategory::ALL.len())
            .assert_json_path("data.1.mail", true)
            .assert_json_path("meta", json!({ "push_available": false }));

        app.put(PREFERENCES)
            .token(&token)
            .json(json!({ "category": "account", "in_app": true, "mail": false, "push": false }))
            .await
            .assert_ok()
            .assert_json_path(
                "data.1",
                json!({ "category": "account", "label": "Cuenta", "in_app": true, "mail": false, "push": false }),
            );
        assert_eq!(NotificationPreference::query().count().await?, 1);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn a_preference_needs_a_known_category_and_the_three_channels(app: Application) -> laravel::Result<()> {
        let user = User::factory().create().await?;
        let token = bearer(&user).await?;

        for (body, invalid) in [
            (
                json!({ "category": "inventada", "in_app": true, "mail": true, "push": true }),
                json!(["category"]),
            ),
            (json!({ "category": "account" }), json!(["in_app", "mail", "push"])),
        ] {
            app.put(PREFERENCES)
                .token(&token)
                .json(body)
                .await
                .assert_unprocessable()
                .assert_json_path("error.code", "validation_failed")
                .assert_json_structure(json!({ "error": { "details": invalid } }));
        }

        Ok(())
    }
}

mod prune {
    use super::*;

    async fn read(user: &User, days_ago: i64) -> laravel::Result<Notification> {
        Notification::factory()
            .for_(Notification::user, user)
            .read(days_ago)
            .create()
            .await
    }

    #[laravel::test(app = enabled)]
    async fn only_notices_read_long_ago_are_deleted(app: Application) -> laravel::Result<()> {
        let user = User::factory().create().await?;
        let old = read(&user, 120).await?;
        read(&user, 30).await?;
        Notification::factory()
            .for_(Notification::user, &user)
            .create()
            .created_at(laravel::now() - (3 * 365 * 24).hours())
            .await?;

        app.command("notifications:prune --dry-run")
            .await
            .assert_successful()
            .assert_error_output_contains("Simulacro (--dry-run)")
            .assert_error_output_contains("1 notificación(es)");
        assert_eq!(Notification::query().count().await?, 3);

        app.command("notifications:prune")
            .await
            .assert_successful()
            .assert_error_output_contains("1 notificación(es) leídas borradas");
        assert!(old.fresh().await?.is_none());
        assert_eq!(Notification::query().count().await?, 2);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn the_option_beats_the_configuration_with_a_floor_of_one_day(app: Application) -> laravel::Result<()> {
        let user = User::factory().create().await?;
        read(&user, 40).await?;
        read(&user, 0).await?;

        app.command("notifications:prune --days=30")
            .await
            .assert_error_output_contains("1 notificación(es)");
        app.command("notifications:prune --days=0")
            .await
            .assert_error_output_contains("0 notificación(es)");

        assert_eq!(Notification::query().count().await?, 1);

        Ok(())
    }
}

mod toggle {
    use super::*;

    #[laravel::test]
    async fn off_hides_everything_but_the_tables(app: Application) -> laravel::Result<()> {
        let mail = mail::fake();
        let user = User::factory().create().await?;
        prefer(&user, true, true, true).await?;
        seed(&user, 1).await?;

        assert!(laravel::resolve::<dyn Notifier>().await.is_err());
        for path in ["/notifications", "/notifications/preferences", "/notifications/bell"] {
            app.get(path).acting_as(&user).await.assert_not_found();
        }
        for path in [INBOX, PREFERENCES] {
            app.get(path).token(bearer(&user).await?).await.assert_not_found();
        }
        app.get("/dashboard")
            .acting_as(&user)
            .await
            .assert_inertia()
            .equals("bell", Value::Null);
        app.command("notifications:prune").await.assert_failed();
        app.command("schedule:list")
            .await
            .assert_successful()
            .assert_output_missing("notifications:prune");

        issued(&user).dispatch().await?;
        assert_eq!(Notification::query().count().await?, 1);
        mail.assert_nothing_sent();

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn on_schedules_the_prune(app: Application) {
        app.command("schedule:list")
            .await
            .assert_output_contains("notifications:prune");
    }

    #[laravel::test(app = without_api)]
    async fn without_the_api_the_inbox_stays(app: Application) -> laravel::Result<()> {
        let user = User::factory().create().await?;

        app.get(INBOX).await.assert_not_found();
        app.get("/notifications").acting_as(&user).await.assert_ok();
        app.command("notifications:prune").await.assert_successful();

        Ok(())
    }

    #[laravel::test]
    async fn the_defaults_keep_the_inbox_on(app: Application) {
        let config = app.config().section::<Notifications>();
        assert!(config.prune_days >= 1);
        assert!(config.bell_poll_seconds == 0 || config.bell_poll_seconds >= 10);

        for &category in NotificationCategory::ALL {
            let channels = default_channels(category);
            assert!(channels.in_app && !channels.push);
        }
    }
}
