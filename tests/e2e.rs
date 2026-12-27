#![allow(clippy::unwrap_used)]

use app::core::access::{Permission, PermissionSet, Role};
use app::models::{InvitationCode, Notification, User};
use laravel::config::database::{Database, Source};
use laravel::foundation::ApplicationBuilder;
use laravel::mail::{self, Message};
use laravel::process;
use laravel::testing::prelude::*;
use serde_json::json;

/// La base configurada, con otro nombre: el de `DATABASE_URL` depende de la máquina.
fn database_url(name: &str) -> String {
    let app = app::testing::configure().create();
    let Database { default, connections } = &app.config().database;

    let url = match &connections[default].source {
        Source::Url(url) => url,
        other => unreachable!("DATABASE_URL is a URL, not {other:?}"),
    };
    let (server, _) = url.rsplit_once('/').unwrap();

    format!("{server}/{name}")
}

/// Cada test tiene su buzón: corren en paralelo.
fn open() -> ApplicationBuilder {
    let mailbox = std::env::temp_dir().join(format!("kore-rust-e2e-{}.jsonl", laravel::str::random(16)));

    app::testing::configure().with_envs([
        ("E2E_HARNESS", "true"),
        ("DATABASE_URL", &database_url("kore_rust_harness_test")),
        ("E2E_MAILBOX", &mailbox.to_string_lossy()),
        ("MAIL_MAILER", "e2e"),
    ])
}

fn harness() -> Application {
    open().create()
}

fn harness_with_notifications() -> Application {
    open().with_env("NOTIFICATIONS_ENABLED", "true").create()
}

fn off() -> Application {
    app::testing::configure().with_env("E2E_HARNESS", "false").create()
}

/// Sin `refresh_database`, que sólo admite el entorno `testing`: estas peticiones no llegan a la base.
fn in_production() -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "production"),
            ("APP_DEBUG", "false"),
            ("E2E_HARNESS", "true"),
            ("DATABASE_URL", &database_url("kore_rust_harness_test")),
            ("CACHE_STORE", "memory"),
            ("MAIL_MAILER", "log"),
            ("SESSION_DRIVER", "memory"),
        ])
        .create()
}

fn on_a_real_database() -> Application {
    open()
        .with_envs([("DATABASE_URL", &*database_url("kore_rust")), ("MAIL_MAILER", "log")])
        .create()
}

async fn assert_absent(app: &Application) {
    for url in ["/__e2e__/ping", "/__e2e__/mail/last"] {
        app.get(url).await.assert_not_found();
    }

    for url in [
        "/__e2e__/login-as",
        "/__e2e__/users",
        "/__e2e__/throttle/clear",
        "/__e2e__/command",
    ] {
        app.post(url)
            .json(json!({ "email": "quien@e2e.test", "role": "superadmin" }))
            .await
            .assert_not_found();
    }
}

#[laravel::test(app = off)]
async fn without_the_toggle_there_are_no_routes(app: Application) {
    assert_absent(&app).await;
}

#[laravel::test(app = in_production)]
async fn in_production_the_toggle_has_no_effect(app: Application) {
    assert_absent(&app).await;
}

#[laravel::test(app = on_a_real_database)]
async fn with_a_real_database_the_toggle_has_no_effect(app: Application) {
    assert_absent(&app).await;
}

#[laravel::test(app = off)]
async fn the_seeder_refuses_to_run_without_the_harness() {
    assert!(app::seeders::e2e().await.is_err());
}

#[laravel::test(app = harness)]
async fn the_ping_says_what_it_is_connected_to(app: Application) -> laravel::Result<()> {
    User::factory().count(2).create().await?;

    app.get("/__e2e__/ping").await.assert_ok().assert_json(json!({
        "ok": true,
        "environment": "testing",
        "database": "kore_rust_harness_test",
        "users": 2,
    }));

    Ok(())
}

#[laravel::test(app = harness)]
async fn the_seeder_leaves_one_account_per_access_level() -> laravel::Result<()> {
    app::seeders::e2e().await?;

    let editor = User::first_where(User::email.eq("editor@e2e.test"))
        .await?
        .expect("the editor");

    assert_eq!(User::query().count().await?, 4);
    assert!(editor.has_permission(Permission::UsersEdit));
    assert!(!editor.has_permission(Permission::UsersDelete));
    assert!(
        InvitationCode::first_where(InvitationCode::code.eq("E2E-INVITE"))
            .await?
            .is_some_and(|invitation| invitation.is_usable())
    );

    Ok(())
}

#[laravel::test(app = harness)]
async fn it_signs_in_as_an_account_and_out_again(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app.post("/__e2e__/login-as").json(json!({ "email": user.email })).await;
    response
        .assert_ok()
        .assert_json(json!({ "id": user.id, "email": user.email, "role": "Usuario" }));
    app.get("/dashboard").with_cookies_from(&response).await.assert_ok();

    let response = app.post("/__e2e__/logout").with_cookies_from(&response).await;
    response.assert_ok();
    app.get("/dashboard")
        .with_cookies_from(&response)
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test(app = harness)]
async fn an_unknown_account_is_a_404(app: Application) {
    for url in ["/__e2e__/login-as", "/__e2e__/notify"] {
        app.post(url)
            .json(json!({ "email": "fantasma@e2e.test" }))
            .await
            .assert_not_found()
            .assert_json(json!({ "error": "No existe el usuario «fantasma@e2e.test»." }));
    }
}

#[laravel::test(app = harness)]
async fn it_creates_an_account_with_its_role_and_permissions(app: Application) -> laravel::Result<()> {
    app.post("/__e2e__/users")
        .json(json!({
            "role": "Usuario",
            "email": "creado@e2e.test",
            "name": "Creado por el harness",
            "permissions": ["users.view", "users.edit"],
        }))
        .await
        .assert_created()
        .assert_json(json!({ "email": "creado@e2e.test", "permissions": ["users.view", "users.edit"] }));

    let created = User::first_where(User::email.eq("creado@e2e.test"))
        .await?
        .expect("the account");
    assert_eq!(created.name, "Creado por el harness");
    assert!(created.email_verified_at.is_some());

    // Repetir la llamada actualiza la cuenta, que conserva los permisos que no se mencionan...
    app.post("/__e2e__/users")
        .json(json!({ "role": "Administrador", "email": "creado@e2e.test" }))
        .await
        .assert_created();

    let updated = User::find_or_fail(created.id).await?;
    assert_eq!(updated.role, Role::Admin);
    assert_eq!(
        updated.permissions,
        PermissionSet::from_iter([Permission::UsersView, Permission::UsersEdit])
    );

    // ...y la contraseña por defecto sirve para entrar por el formulario.
    app.post("/login")
        .form([("email", "creado@e2e.test"), ("password", "password")])
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test(app = harness)]
async fn each_account_without_an_email_gets_its_own(app: Application) -> laravel::Result<()> {
    for _ in 0..2 {
        app.post("/__e2e__/users")
            .json(json!({ "role": "Usuario" }))
            .await
            .assert_created();
    }

    let users = User::all().await?;
    assert_eq!(users.len(), 2);
    assert!(users.iter().all(|user| user.email.ends_with("@e2e.test")));

    Ok(())
}

#[laravel::test(app = harness)]
async fn an_unknown_role_creates_nothing(app: Application) -> laravel::Result<()> {
    app.post("/__e2e__/users")
        .json(json!({ "role": "Emperador" }))
        .await
        .assert_unprocessable();

    assert_eq!(User::query().count().await?, 0);

    Ok(())
}

#[laravel::test(app = harness)]
async fn deleting_an_account_twice_is_not_an_error(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for deleted in [1, 0] {
        app.delete("/__e2e__/users")
            .json(json!({ "email": user.email }))
            .await
            .assert_ok()
            .assert_json(json!({ "deleted": deleted }));
    }

    Ok(())
}

#[laravel::test(app = harness)]
async fn clearing_the_throttle_forgets_the_attempts(app: Application) {
    let attempt = async || {
        app.post("/api/v1/auth/login")
            .json(json!({ "email": "nadie@e2e.test", "password": "incorrecta", "device_name": "test" }))
            .await
            .status()
    };

    for _ in 0..5 {
        assert_ne!(attempt().await, 429);
    }
    assert_eq!(attempt().await, 429);

    app.post("/__e2e__/throttle/clear").await.assert_ok();

    assert_ne!(attempt().await, 429);
}

#[laravel::test(app = harness)]
async fn only_the_listed_commands_run(app: Application) {
    let processes = process::fake().with("*", process::result().output("Hecho.\n").exit_code(3));

    for command in ["migrate:fresh", "cache:clear migrate:fresh", ""] {
        app.post("/__e2e__/command")
            .json(json!({ "command": command }))
            .await
            .assert_unprocessable();
    }
    processes.assert_nothing_ran();

    app.post("/__e2e__/command")
        .json(json!({ "command": "cache:clear", "arguments": ["--store=a b; ls"] }))
        .await
        .assert_ok()
        .assert_json(json!({ "exit_code": 3, "output": "Hecho.\n" }));
    // Los argumentos llegan enteros, sin pasar por una shell.
    processes.assert_ran_where(|process| process.arguments() == ["--no-interaction", "cache:clear", "--store=a b; ls"]);
}

#[laravel::test(app = harness)]
async fn the_mailbox_filters_by_recipient(app: Application) -> laravel::Result<()> {
    app.get("/__e2e__/mail/last")
        .await
        .assert_not_found()
        .assert_json(json!({ "error": "El buzón está vacío." }));

    for (to, subject, body) in [
        (
            "buzon@e2e.test",
            "Tu código de acceso",
            "Tu código es 481516. Entra en https://kore-rust.test/x?a=1&b=2",
        ),
        ("otra@e2e.test", "Y otro más", "Tu código es 111111."),
    ] {
        mail::to(to).send(Message::new().subject(subject).text(body)).await?;
    }

    app.get("/__e2e__/mail/last")
        .await
        .assert_ok()
        .assert_json(json!({ "subject": "Y otro más" }));
    app.get("/__e2e__/mail/last?to=buzon@e2e.test")
        .await
        .assert_ok()
        .assert_json(json!({
            "to": "buzon@e2e.test",
            "subject": "Tu código de acceso",
            "otp": "481516",
            "links": ["https://kore-rust.test/x?a=1&b=2"],
        }));
    app.get("/__e2e__/mail/last?to=nadie@e2e.test")
        .await
        .assert_not_found()
        .assert_json(json!({ "error": "No hay ningún correo para «nadie@e2e.test»." }));

    app.delete("/__e2e__/mail").await.assert_ok();
    app.get("/__e2e__/mail/last").await.assert_not_found();

    Ok(())
}

#[laravel::test(app = harness_with_notifications)]
async fn a_notice_goes_through_the_notifier(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/__e2e__/notify")
        .json(json!({ "email": user.email, "title": "Aviso sembrado" }))
        .await
        .assert_created()
        .assert_json(json!({ "ok": true, "unread": 1 }));

    let notices = Notification::unread_of(&user).get().await?;
    assert_eq!(notices[0].title, "Aviso sembrado");

    Ok(())
}

#[laravel::test(app = harness)]
async fn without_notifications_a_notice_is_a_409(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/__e2e__/notify")
        .json(json!({ "email": user.email }))
        .await
        .assert_status(409);

    Ok(())
}
