use app::core::access::{Permission, Role};
use app::core::account::AccountStatus;
use app::models::{InvitationCode, User};
use app::modules::auth::events::AccountActivated;
use laravel::event;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

fn with_invitations() -> Application {
    app::testing::configure().with_env("AUTH_INVITATIONS", "true").create()
}

fn without_invitations() -> Application {
    app::testing::configure().with_env("AUTH_INVITATIONS", "false").create()
}

async fn sign_up(app: &Application, email: &str, code: &str) -> TestResponse {
    app.post("/register")
        .from("/register")
        .form([
            ("name", "Ada Lovelace"),
            ("email", email),
            ("password", "clave-segura-1"),
            ("password_confirmation", "clave-segura-1"),
            ("invitation_code", code),
        ])
        .await
}

async fn manager() -> laravel::Result<User> {
    User::factory().allowed([Permission::InvitationsManage]).create().await
}

async fn with_status(status: AccountStatus) -> laravel::Result<User> {
    User::factory().status(status).create().await
}

#[laravel::test(app = with_invitations)]
async fn a_code_gives_its_role_and_activates_the_account(app: Application) -> laravel::Result<()> {
    let events = event::fake().only::<AccountActivated>();
    let invitation = InvitationCode::factory()
        .role(Role::Admin)
        .code("ABCD1234")
        .create()
        .await?;

    app.get("/register").await.assert_inertia().equals("invitations", true);
    sign_up(&app, "ada@example.com", " abcd 1234 ").await.assert_redirect();

    let user = User::first_where(User::email.eq("ada@example.com"))
        .await?
        .expect("the account");
    assert_eq!((user.role, user.account_status), (Role::Admin, AccountStatus::Active));
    assert!(user.activated_at.is_some());
    assert_eq!(InvitationCode::find_or_fail(invitation.id).await?.uses, 1);
    events.assert_dispatched_where::<AccountActivated>(|event| event.activated_by.is_none());

    Ok(())
}

#[laravel::test(app = with_invitations)]
async fn an_unusable_code_creates_nothing_and_says_why(app: Application) -> laravel::Result<()> {
    InvitationCode::factory()
        .code("CADUCADO")
        .expired_days_ago(1)
        .create()
        .await?;
    InvitationCode::factory().code("AGOTADO1").exhausted().create().await?;
    InvitationCode::factory()
        .code("SUPERADM")
        .role(Role::Superadmin)
        .create()
        .await?;

    for (code, message) in [
        ("", "Necesitas un código"),
        ("NOEXISTE", "no es válido"),
        ("CADUCADO", "ya caducó"),
        ("AGOTADO1", "ya alcanzó su límite"),
        ("SUPERADM", "no se puede asignar"),
    ] {
        sign_up(&app, "ada@example.com", code)
            .await
            .assert_invalid_messages(&[("invitation_code", message)])
            .assert_guest();
    }

    assert_eq!(User::query().count().await?, 0);

    Ok(())
}

#[laravel::test(app = with_invitations)]
async fn simultaneous_sign_ups_do_not_exceed_the_limit(app: Application) -> laravel::Result<()> {
    let invitation = InvitationCode::factory().code("UNAVEZ01").max_uses(1).create().await?;

    laravel::task::join!(
        sign_up(&app, "a@example.com", "UNAVEZ01"),
        sign_up(&app, "b@example.com", "UNAVEZ01"),
        sign_up(&app, "c@example.com", "UNAVEZ01"),
    );

    assert_eq!(User::query().count().await?, 1);
    assert_eq!(InvitationCode::find_or_fail(invitation.id).await?.uses, 1);

    Ok(())
}

#[laravel::test(app = with_invitations)]
async fn the_screens_require_the_permission(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let manager = manager().await?;
    let invitation = InvitationCode::factory().create().await?;

    for path in ["/invitations", "/invitations/create"] {
        app.get(path).await.assert_redirect_to("/login");
        app.get(path).acting_as(&user).await.assert_forbidden();
        app.get(path).acting_as(&manager).await.assert_ok();
    }
    app.post("/invitations")
        .acting_as(&user)
        .form([("role", "Usuario")])
        .await
        .assert_forbidden();
    app.delete(format!("/invitations/{}", invitation.id))
        .acting_as(&user)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test(app = with_invitations)]
async fn a_new_code_is_shown_to_copy(app: Application) -> laravel::Result<()> {
    let manager = manager().await?;

    let response = app
        .post("/invitations")
        .acting_as(&manager)
        .json(json!({ "role": "Usuario", "max_uses": 5, "expires_at": "2999-01-01T00:00:00Z", "note": "Equipo" }))
        .await;
    response.assert_redirect_to("/invitations/create");

    let invitation = InvitationCode::query().first_or_fail().await?;
    assert_eq!(invitation.code.len(), 8);
    assert_eq!(InvitationCode::normalize(&invitation.code), invitation.code);
    assert_eq!(
        (invitation.max_uses, invitation.created_by),
        (Some(5), Some(manager.id))
    );

    app.get("/invitations/create")
        .acting_as(&manager)
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .equals("created", &invitation.code);

    Ok(())
}

#[laravel::test(app = with_invitations)]
async fn nobody_hands_out_a_role_they_could_not_assign(app: Application) -> laravel::Result<()> {
    let manager = manager().await?;
    let admin = User::factory().role(Role::Admin).create().await?;

    for (actor, role) in [(&manager, "Administrador"), (&admin, "superadmin")] {
        app.post("/invitations")
            .acting_as(actor)
            .form([("role", role)])
            .await
            .assert_invalid(&["role"]);
    }
    app.post("/invitations")
        .acting_as(&admin)
        .form([("role", "Usuario"), ("expires_at", "2001-01-01T00:00:00Z")])
        .await
        .assert_invalid(&["expires_at"]);
    assert_eq!(InvitationCode::query().count().await?, 0);

    app.post("/invitations")
        .acting_as(&admin)
        .form([("role", "Administrador")])
        .await
        .assert_redirect_to("/invitations/create");

    Ok(())
}

#[laravel::test(app = with_invitations)]
async fn revoking_closes_the_code_but_keeps_it_listed(app: Application) -> laravel::Result<()> {
    let manager = manager().await?;
    let invitation = InvitationCode::factory().code("ABCD1234").create().await?;
    InvitationCode::factory().exhausted().create().await?;

    app.get("/invitations?state=available")
        .acting_as(&manager)
        .await
        .assert_inertia()
        .has_count("invitations.data", 1)
        .equals("invitations.data.0.code", "ABCD1234");

    app.delete(format!("/invitations/{}", invitation.id))
        .acting_as(&manager)
        .await
        .assert_redirect();

    assert!(!InvitationCode::find_or_fail(invitation.id).await?.is_usable());
    app.get("/invitations?state=closed&sort=uses&ascending=true")
        .acting_as(&manager)
        .await
        .assert_inertia()
        .has_count("invitations.data", 2)
        .equals("invitations.data.0.code", "ABCD1234");

    Ok(())
}

#[laravel::test(app = with_invitations)]
async fn pruning_only_deletes_codes_expired_long_ago(app: Application) -> laravel::Result<()> {
    InvitationCode::factory().expired_days_ago(91).create().await?;
    InvitationCode::factory().expired_days_ago(5).create().await?;
    InvitationCode::factory().exhausted().create().await?;

    app.command("invitations:prune --dry-run").await.assert_successful();
    assert_eq!(InvitationCode::query().count().await?, 3);

    app.command("invitations:prune").await.assert_successful();
    assert_eq!(InvitationCode::query().count().await?, 2);

    app.command("schedule:list")
        .await
        .assert_output_contains("invitations:prune");

    Ok(())
}

#[laravel::test(app = with_invitations)]
async fn a_pending_account_only_reaches_the_waiting_screen(app: Application) -> laravel::Result<()> {
    let pending = with_status(AccountStatus::Pending).await?;
    let active = with_status(AccountStatus::Active).await?;

    app.get("/dashboard").acting_as(&active).await.assert_ok();
    app.get("/account/pending")
        .acting_as(&active)
        .await
        .assert_redirect_to("/dashboard");

    app.get("/dashboard")
        .acting_as(&pending)
        .await
        .assert_redirect_to("/account/pending");
    app.get("/users/1/edit")
        .acting_as(&pending)
        .await
        .assert_redirect_to("/account/pending");
    app.get("/account/pending")
        .acting_as(&pending)
        .await
        .assert_inertia()
        .component("auth/AccountPending");
    app.get("/user/profile").acting_as(&pending).await.assert_ok();
    app.post("/logout").acting_as(&pending).await.assert_guest();

    Ok(())
}

#[laravel::test(app = with_invitations)]
async fn a_suspended_account_loses_its_session(app: Application) -> laravel::Result<()> {
    let suspended = with_status(AccountStatus::Suspended).await?;

    app.get("/dashboard")
        .acting_as(&suspended)
        .await
        .assert_redirect_to("/login")
        .assert_guest()
        .assert_session_has(
            "status",
            "Tu cuenta está suspendida. Ponte en contacto con el administrador.",
        );

    Ok(())
}

#[laravel::test(app = with_invitations)]
async fn the_api_answers_with_its_own_code(app: Application) -> laravel::Result<()> {
    let pending = with_status(AccountStatus::Pending).await?;

    app.get("/api/v1/user")
        .acting_as(&pending)
        .await
        .assert_forbidden()
        .assert_json_path("error.code", "account_not_active")
        .assert_json_path(
            "error.message",
            "Tu cuenta está en revisión. Te avisaremos en cuanto quede activada.",
        );
    app.get("/api/v1/auth/me").acting_as(&pending).await.assert_ok();

    Ok(())
}

#[laravel::test(app = without_invitations)]
async fn off_registration_is_open_and_the_status_rules_nothing(app: Application) -> laravel::Result<()> {
    let admin = User::factory()
        .role(Role::Admin)
        .status(AccountStatus::Suspended)
        .create()
        .await?;

    app.get("/dashboard").acting_as(&admin).await.assert_ok();
    for path in ["/invitations", "/invitations/create", "/account/pending"] {
        app.get(path).acting_as(&admin).await.assert_not_found();
    }

    app.get("/register").await.assert_inertia().equals("invitations", false);
    sign_up(&app, "ada@example.com", "").await.assert_redirect();
    assert_eq!(User::query().count().await?, 2);

    app.command("invitations:prune").await.assert_failed();
    app.command("schedule:list")
        .await
        .assert_output_missing("invitations:prune");

    // Las tablas existen igualmente...
    assert_eq!(InvitationCode::query().count().await?, 0);

    Ok(())
}
