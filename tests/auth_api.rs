use app::core::access::{Permission, Role};
use app::models::User;
use app::modules::auth::events::{ApiTokenIssued, ApiTokenRevoked};
use laravel::auth::{PersonalAccessToken, TwoFactorCredentials};
use laravel::event;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

const LOGIN: &str = "/api/v1/auth/login";
const ME: &str = "/api/v1/auth/me";

fn without_api() -> Application {
    app::testing::configure().with_env("API_ENABLED", "false").create()
}

fn without_two_factor() -> Application {
    app::testing::configure().with_env("AUTH_2FA_ENABLED", "false").create()
}

fn with_hourly_tokens() -> Application {
    app::testing::configure()
        .with_env("API_TOKEN_EXPIRES_MINUTES", "60")
        .create()
}

fn with_eternal_tokens() -> Application {
    app::testing::configure()
        .with_env("API_TOKEN_EXPIRES_MINUTES", "0")
        .create()
}

fn credentials(user: &User) -> Value {
    json!({ "email": user.email, "password": "password", "device_name": "iPhone" })
}

fn body(response: &TestResponse) -> Value {
    serde_json::from_str(&response.text()).unwrap_or_default()
}

async fn plain_token(user: &User, name: &str) -> laravel::Result<String> {
    Ok(PersonalAccessToken::create(user, name).await?.plain_text().to_owned())
}

#[laravel::test]
async fn login_returns_the_token_and_the_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().role(Role::Admin).create().await?;

    let response = app.post(LOGIN).json(credentials(&user)).await;

    response
        .assert_created()
        .assert_exact_json_structure(json!({
            "data": {
                "token": null,
                "token_type": null,
                "expires_at": null,
                "user": { "id": null, "name": null, "email": null, "roles": null, "permissions": null },
            },
        }))
        .assert_json_path("data.token_type", "Bearer")
        .assert_json_path("data.user.id", user.id)
        .assert_json_path("data.user.roles.0", "Administrador");

    let token = &PersonalAccessToken::of(&user).await?[0];
    assert!(Permission::ALL.iter().all(|permission| token.can(permission.name())));
    assert!(!token.can("permiso.inventado"));

    Ok(())
}

#[laravel::test]
async fn the_scopes_are_the_effective_permissions_and_never_a_wildcard(app: Application) -> laravel::Result<()> {
    let user = User::factory().allowed([Permission::UsersView]).create().await?;

    app.post(LOGIN).json(credentials(&user)).await.assert_created();

    let token = &PersonalAccessToken::of(&user).await?[0];
    assert_eq!(json!(token.scopes), json!(["dashboard.view", "users.view"]));

    let nothing: [&str; 0] = [];
    PersonalAccessToken::create(&user, "Vacío").scopes(nothing).await?;
    let tokens = PersonalAccessToken::of(&user).await?;
    let empty = tokens.iter().find(|token| token.name == "Vacío").unwrap();
    assert_eq!(json!(empty.scopes), json!([]));
    assert!(!empty.can("users.view"));

    Ok(())
}

#[laravel::test(app = with_hourly_tokens)]
async fn the_expiry_is_configurable(app: Application) -> laravel::Result<()> {
    app.freeze_second();
    let user = User::factory().create().await?;

    let response = app.post(LOGIN).json(credentials(&user)).await;
    response.assert_created();

    let expires_at = PersonalAccessToken::of(&user).await?[0].expires_at.unwrap();
    assert_eq!(expires_at, (laravel::now() + 60.minutes()).timestamp());
    assert_eq!(
        body(&response)["data"]["expires_at"],
        json!(expires_at.strftime("%Y-%m-%dT%H:%M:%S+00:00").to_string())
    );

    let token = body(&response)["data"]["token"].as_str().unwrap().to_owned();
    app.travel(61.minutes());
    app.get(ME).token(&token).await.assert_unauthorized();

    Ok(())
}

#[laravel::test(app = with_eternal_tokens)]
async fn zero_minutes_issues_tokens_that_never_expire(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(LOGIN)
        .json(credentials(&user))
        .await
        .assert_created()
        .assert_json_path("data.expires_at", Value::Null);

    assert!(PersonalAccessToken::of(&user).await?[0].expires_at.is_none());

    Ok(())
}

#[laravel::test]
async fn login_announces_the_device(app: Application) -> laravel::Result<()> {
    let events = event::fake().only::<ApiTokenIssued>();
    let user = User::factory().create().await?;
    let mut form = credentials(&user);
    form["device_id"] = json!("ABC-123");
    form["platform"] = json!("ios");
    form["app_version"] = json!("1.4.2");

    app.post(LOGIN).json(form).await.assert_created();

    events.assert_dispatched_where::<ApiTokenIssued>(|event| {
        event.user.id == user.id
            && event.token_name == "iPhone"
            && event.device_id.as_deref() == Some("ABC-123")
            && event.platform.as_deref() == Some("ios")
            && event.app_version.as_deref() == Some("1.4.2")
    });

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_and_an_unknown_email_get_the_same_answer(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let wrong = app
        .post(LOGIN)
        .json(json!({ "email": user.email, "password": "otra", "device_name": "iPhone" }))
        .await;
    let unknown = app
        .post(LOGIN)
        .json(json!({ "email": "nadie@example.com", "password": "password", "device_name": "iPhone" }))
        .await;

    wrong
        .assert_unprocessable()
        .assert_json_path("error.code", "validation_failed");
    assert!(body(&wrong)["error"]["details"]["email"].is_array());
    assert_eq!(body(&wrong), body(&unknown));
    assert!(PersonalAccessToken::of(&user).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn login_validates_the_device(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app
        .post(LOGIN)
        .json(json!({ "email": user.email, "password": "password", "platform": "symbian" }))
        .await;

    response.assert_unprocessable();
    let details = &body(&response)["error"]["details"];
    assert!(details["device_name"].is_array());
    assert!(details["platform"].is_array());

    Ok(())
}

#[laravel::test]
async fn the_sixth_login_from_the_same_address_is_throttled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    // Correos distintos: el límite es por IP, no sólo por cuenta...
    for attempt in 0..5 {
        app.post(LOGIN)
            .json(json!({ "email": format!("{attempt}@example.com"), "password": "mal", "device_name": "iPhone" }))
            .await
            .assert_unprocessable();
    }

    app.post(LOGIN)
        .json(credentials(&user))
        .await
        .assert_too_many_requests()
        .assert_json_path("error.code", "throttled")
        .assert_header_present("retry-after");

    Ok(())
}

#[laravel::test]
async fn an_account_with_two_factor_cannot_log_in_through_the_api(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { two_factor: TwoFactorCredentials::generate()? }).await?;

    app.post(LOGIN)
        .json(credentials(&user))
        .await
        .assert_forbidden()
        .assert_json_path("error.code", "two_factor_required");
    assert!(PersonalAccessToken::of(&user).await?.is_empty());

    // Sin la contraseña correcta no se revela que tiene 2FA...
    app.post(LOGIN)
        .json(json!({ "email": user.email, "password": "mal", "device_name": "iPhone" }))
        .await
        .assert_unprocessable();

    Ok(())
}

#[laravel::test(app = without_two_factor)]
async fn stored_two_factor_is_ignored_when_the_toggle_is_off(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { two_factor: TwoFactorCredentials::generate()? }).await?;

    app.post(LOGIN).json(credentials(&user)).await.assert_created();

    Ok(())
}

#[laravel::test]
async fn logout_revokes_only_the_token_in_use(app: Application) -> laravel::Result<()> {
    let events = event::fake().only::<ApiTokenRevoked>();
    let user = User::factory().create().await?;
    let phone = plain_token(&user, "Móvil").await?;
    let tablet = plain_token(&user, "Tablet").await?;

    app.post("/api/v1/auth/logout").token(&phone).await.assert_no_content();

    app.get(ME)
        .token(&phone)
        .await
        .assert_unauthorized()
        .assert_json_path("error.code", "unauthenticated");
    app.get(ME).token(&tablet).await.assert_ok();
    events.assert_dispatched_where::<ApiTokenRevoked>(|event| {
        event.user.id == user.id && event.token_id.is_some() && event.reason == "logout"
    });

    Ok(())
}

#[laravel::test]
async fn logout_all_revokes_every_token(app: Application) -> laravel::Result<()> {
    let events = event::fake().only::<ApiTokenRevoked>();
    let user = User::factory().create().await?;
    let phone = plain_token(&user, "Móvil").await?;
    let tablet = plain_token(&user, "Tablet").await?;

    app.post("/api/v1/auth/logout-all")
        .token(&phone)
        .await
        .assert_no_content();

    app.get(ME).token(&tablet).await.assert_unauthorized();
    assert!(PersonalAccessToken::of(&user).await?.is_empty());
    events.assert_dispatched_where::<ApiTokenRevoked>(|event| {
        event.user.id == user.id && event.token_id.is_none() && event.reason == "logout_all"
    });

    Ok(())
}

#[laravel::test]
async fn refresh_rotates_the_token_with_the_current_permissions(app: Application) -> laravel::Result<()> {
    let events = event::fake().only::<ApiTokenIssued>().only::<ApiTokenRevoked>();
    let user = User::factory().allowed([Permission::UsersView]).create().await?;
    let old = PersonalAccessToken::create(&user, "Móvil")
        .scopes(["permiso.que.ya.no.existe"])
        .await?;

    let response = app.post("/api/v1/auth/refresh").token(old.plain_text()).await;
    response.assert_created().assert_json_path("data.user.id", user.id);

    let new = body(&response)["data"]["token"].as_str().unwrap().to_owned();
    app.get(ME).token(old.plain_text()).await.assert_unauthorized();
    app.get(ME).token(&new).await.assert_ok();

    let tokens = PersonalAccessToken::of(&user).await?;
    assert_eq!(tokens.len(), 1);
    assert_eq!(tokens[0].name, "Móvil");
    assert_eq!(json!(tokens[0].scopes), json!(["dashboard.view", "users.view"]));

    events.assert_dispatched_where::<ApiTokenIssued>(|event| event.token_name == "Móvil");
    events.assert_dispatched_where::<ApiTokenRevoked>(|event| {
        event.reason == "refresh" && event.token_id == u64::try_from(old.token().id).ok()
    });

    Ok(())
}

#[laravel::test]
async fn guests_get_the_contract_error(app: Application) {
    for path in ["logout", "logout-all", "refresh"] {
        app.post(format!("/api/v1/auth/{path}"))
            .await
            .assert_unauthorized()
            .assert_json_path("error.code", "unauthenticated");
    }

    app.get("/api/v1/user").await.assert_unauthorized();
    app.get("/api/user").await.assert_not_found();
}

#[laravel::test]
async fn me_answers_on_both_urls_with_the_allowed_fields_only(app: Application) -> laravel::Result<()> {
    let user = User::factory().role(Role::Admin).create().await?;

    for path in [ME, "/api/v1/user"] {
        app.get(path)
            .acting_as(&user)
            .await
            .assert_ok()
            .assert_header("x-ratelimit-limit", "60")
            .assert_header("x-ratelimit-remaining", if path == ME { "59" } else { "58" })
            .assert_exact_json(json!({
                "data": {
                    "id": user.id,
                    "name": user.name,
                    "email": user.email,
                    "roles": ["Administrador"],
                    "permissions": user.effective_permissions(),
                },
            }));
    }

    Ok(())
}

#[laravel::test]
async fn changing_role_permissions_or_password_revokes_the_tokens(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().role(Role::Admin).create().await?;
    let other = User::factory().create().await?;
    plain_token(&other, "Portátil").await?;

    let token = plain_token(&user, "Móvil").await?;
    app.get("/api/v1/users").token(&token).await.assert_ok();

    update!(user { name: "Otro nombre" }).await?;
    assert_eq!(PersonalAccessToken::of(&user).await?.len(), 1);

    let events = event::fake().only::<ApiTokenRevoked>();

    update!(user { role: Role::User }).await?;
    app.get("/api/v1/users").token(&token).await.assert_unauthorized();

    plain_token(&user, "Móvil").await?;
    update!(user {
        permissions: [Permission::UsersView]
            .into_iter()
            .collect::<app::core::access::PermissionSet>()
    })
    .await?;
    assert!(PersonalAccessToken::of(&user).await?.is_empty());

    plain_token(&user, "Móvil").await?;
    update!(user {
        password: "otra-clave-123"
    })
    .await?;
    assert!(PersonalAccessToken::of(&user).await?.is_empty());

    let reasons: Vec<_> = events
        .dispatched::<ApiTokenRevoked>()
        .iter()
        .map(|event| event.reason.clone())
        .collect();
    assert_eq!(
        reasons,
        ["permissions_changed", "permissions_changed", "password_changed"]
    );

    // Sin tokens que retirar no hay nada que anunciar...
    update!(user { role: Role::Admin }).await?;
    events.assert_dispatched_times::<ApiTokenRevoked>(3);
    assert_eq!(PersonalAccessToken::of(&other).await?.len(), 1);

    Ok(())
}

#[laravel::test(app = without_api)]
async fn the_routes_disappear_with_the_api_toggle(app: Application) {
    app.post(LOGIN).json(json!({})).await.assert_not_found();
    app.get(ME).await.assert_not_found();
}

fn behind_a_proxy() -> Application {
    app::testing::configure().with_env("TRUSTED_PROXIES", "*").create()
}

/// El estado del sexto intento de una IP, cuando los cinco primeros fueron de otra.
async fn sixth_attempt_from_another_ip(app: &Application) -> u16 {
    let attempt = async |ip: &str| {
        app.post(LOGIN)
            .json(json!({ "email": "ada@example.com", "password": "mal", "device_name": "x" }))
            .header("X-Forwarded-For", ip)
            .await
            .status()
            .as_u16()
    };

    for _ in 0..5 {
        assert_eq!(attempt("203.0.113.1").await, 422);
    }

    attempt("203.0.113.2").await
}

#[laravel::test(app = behind_a_proxy)]
async fn behind_a_proxy_each_client_has_its_own_limit(app: Application) {
    assert_eq!(sixth_attempt_from_another_ip(&app).await, 422);
}

#[laravel::test]
async fn without_a_trusted_proxy_the_forwarded_ip_is_ignored(app: Application) {
    assert_eq!(sixth_attempt_from_another_ip(&app).await, 429);
}

#[laravel::test]
async fn the_browser_session_also_authenticates_the_api(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let session = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    app.get(ME)
        .header("Accept", "application/json")
        .with_cookies_from(&session)
        .await
        .assert_ok()
        .assert_json_path("data.id", user.id);

    // No hay token que renovar ni que cerrar...
    for uri in ["/api/v1/auth/refresh", "/api/v1/auth/logout"] {
        app.post(uri)
            .json(json!({}))
            .with_cookies_from(&session)
            .await
            .assert_unauthorized();
    }

    Ok(())
}
