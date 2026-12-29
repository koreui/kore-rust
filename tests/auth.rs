use app::config::dev::DevTools;
use app::core::access::{Permission, Role};
use app::models::{OneTimePassword, User};
use laravel::auth::{PersonalAccessToken, ResetPasswordEmail, TwoFactorCredentials, VerificationEmail};
use laravel::mail;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

fn without_two_factor() -> Application {
    app::testing::configure().with_env("AUTH_2FA_ENABLED", "false").create()
}

fn without_magic_links() -> Application {
    app::testing::configure().with_env("AUTH_MAGIC_LINKS", "false").create()
}

fn in_local() -> Application {
    // Con `APP_ENV=local` el framework se niega a refrescar la base de pruebas...
    app::testing::configure()
        .with_config(|config, _| {
            config.set(DevTools { account_switcher: true });
        })
        .create()
}

const NEW_PASSWORD: &str = "clave-nueva-123";

async fn with_two_factor() -> laravel::Result<(User, TwoFactorCredentials)> {
    let credentials = TwoFactorCredentials::generate()?;
    let user = create!(User::factory() { two_factor: &credentials }).await?;

    Ok((user, credentials))
}

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
    app.get("/login").await.assert_inertia().component("auth/Login");
}

#[laravel::test]
async fn users_log_in_and_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.to_uppercase().as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected_in_spanish(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "incorrecta")])
        .await
        .assert_invalid_messages(&[("email", "no coinciden")])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn login_is_limited_per_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..5 {
        app.post("/login")
            .form([("email", user.email.as_str()), ("password", "incorrecta")])
            .await
            .assert_guest();
    }

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn visitors_register_without_a_verified_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    app.get("/register").await.assert_inertia().component("auth/Register");
    let response = app
        .post("/register")
        .form([
            ("name", "Ada Lovelace"),
            ("email", "Ada@Example.com"),
            ("password", NEW_PASSWORD),
            ("password_confirmation", NEW_PASSWORD),
        ])
        .await;

    let user = User::first_where(User::email.eq("ada@example.com")).await?.unwrap();
    response.assert_redirect_to("/dashboard").assert_authenticated_as(&user);
    assert_eq!(user.role, Role::User);
    assert!(user.email_verified_at.is_none());
    mail.assert_queued_to::<VerificationEmail>(&user);

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_redirect_to("/email/verify");

    Ok(())
}

#[laravel::test]
async fn registration_validates_its_input(app: Application) -> laravel::Result<()> {
    let taken = User::factory().create().await?;

    app.post("/register")
        .form([
            ("name", ""),
            ("email", taken.email.as_str()),
            ("password", "x"),
            ("password_confirmation", "y"),
        ])
        .await
        .assert_invalid(&["name", "email", "password"])
        .assert_guest();
    assert_eq!(User::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_forgotten_password_is_reset_from_the_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    PersonalAccessToken::create(&user, "Móvil").await?;

    app.get("/forgot-password")
        .await
        .assert_inertia()
        .component("auth/ForgotPassword");

    let known = app
        .post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await;
    let unknown = app
        .post("/forgot-password")
        .form([("email", "nadie@example.com")])
        .await;
    let status = "Si ese correo tiene una cuenta, te enviamos un enlace para restablecer la contraseña.";
    known.assert_session_has("status", status);
    unknown.assert_session_has("status", status);
    mail.assert_queued_times::<ResetPasswordEmail>(1);

    let emails = mail.queued::<ResetPasswordEmail>();
    let token = emails[0].mailable().token.as_str();

    app.get(format!("/reset-password/{token}?email={}", user.email))
        .await
        .assert_inertia()
        .component("auth/ResetPassword");

    app.post("/reset-password")
        .form([
            ("token", token),
            ("email", user.email.as_str()),
            ("password", NEW_PASSWORD),
            ("password_confirmation", NEW_PASSWORD),
        ])
        .await
        .assert_redirect_to("/login");

    assert!(PersonalAccessToken::of(&user).await?.is_empty());
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", NEW_PASSWORD)])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn the_email_is_verified_from_the_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.get("/email/verify")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("auth/VerifyEmail");
    app.post("/email/verification-notification")
        .acting_as(&user)
        .await
        .assert_redirect();

    let emails = mail.queued::<VerificationEmail>();
    app.get(&emails[0].mailable().url)
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");
    assert!(User::find_or_fail(user.id).await?.email_verified_at.is_some());

    app.get(format!("/email/verify/{}/falso", user.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/email/verify");

    Ok(())
}

#[laravel::test]
async fn changing_the_email_asks_to_verify_it_again(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let taken = User::factory().create().await?;

    app.get("/user/profile")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("auth/Profile")
        .equals("name", laravel::config().app.name.as_str())
        .equals("auth.name", user.name.as_str());

    app.put("/user/profile-information")
        .acting_as(&user)
        .form([("name", "Grace"), ("email", user.email.as_str())])
        .await
        .assert_valid(&["name", "email"]);
    let user = User::find_or_fail(user.id).await?;
    assert_eq!(user.name, "Grace");
    assert!(user.email_verified_at.is_some());
    mail.assert_nothing_sent();

    app.put("/user/profile-information")
        .acting_as(&user)
        .form([("name", "Grace"), ("email", taken.email.as_str())])
        .await
        .assert_invalid(&["email"]);

    app.put("/user/profile-information")
        .acting_as(&user)
        .form([("name", "Grace"), ("email", "grace@example.com")])
        .await
        .assert_redirect();
    let user = User::find_or_fail(user.id).await?;
    assert!(user.email_verified_at.is_none());
    mail.assert_queued_to::<VerificationEmail>("grace@example.com");

    Ok(())
}

#[laravel::test]
async fn updating_the_password_needs_the_current_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    PersonalAccessToken::create(&user, "Móvil").await?;
    let form = |current: &'static str| {
        [
            ("current_password", current),
            ("password", NEW_PASSWORD),
            ("password_confirmation", NEW_PASSWORD),
        ]
    };

    app.put("/user/password")
        .acting_as(&user)
        .form(form("incorrecta"))
        .await
        .assert_invalid(&["current_password"]);
    assert_eq!(PersonalAccessToken::of(&user).await?.len(), 1);

    app.put("/user/password")
        .acting_as(&user)
        .form(form("password"))
        .await
        .assert_valid(&["current_password", "password"]);
    assert!(PersonalAccessToken::of(&user).await?.is_empty());

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", NEW_PASSWORD)])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn two_factor_is_managed_after_confirming_the_password(app: Application) -> laravel::Result<()> {
    const PAGE: &str = "/user/two-factor-authentication";
    let user = User::factory().create().await?;

    app.get(PAGE)
        .acting_as(&user)
        .await
        .assert_redirect_to("/user/confirm-password");
    app.post("/user/confirm-password")
        .acting_as(&user)
        .form([("password", "incorrecta")])
        .await
        .assert_invalid(&["password"]);
    app.post("/user/confirm-password")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_valid(&["password"]);

    let setup = app.post(PAGE).acting_as(&user).password_confirmed().await;
    assert!(!User::find_or_fail(user.id).await?.has_two_factor());

    app.post("/user/confirmed-two-factor-authentication")
        .acting_as(&user)
        .password_confirmed()
        .with_cookies_from(&setup)
        .form([("code", setup.two_factor_code())])
        .await
        .assert_valid(&["code"]);
    let user = User::find_or_fail(user.id).await?;
    let codes = user.two_factor.as_ref().unwrap().recovery_codes().to_vec();
    assert_eq!(codes.len(), 8);

    app.get(PAGE)
        .acting_as(&user)
        .password_confirmed()
        .await
        .assert_inertia()
        .component("auth/TwoFactor");

    app.post("/user/two-factor-recovery-codes")
        .acting_as(&user)
        .password_confirmed()
        .await
        .assert_redirect_to(PAGE);
    let user = User::find_or_fail(user.id).await?;
    assert_ne!(user.two_factor.as_ref().unwrap().recovery_codes().to_vec(), codes);

    app.delete(PAGE)
        .acting_as(&user)
        .password_confirmed()
        .await
        .assert_redirect_to(PAGE);
    assert!(!User::find_or_fail(user.id).await?.has_two_factor());

    Ok(())
}

#[laravel::test]
async fn login_asks_for_the_second_factor(app: Application) -> laravel::Result<()> {
    let (user, credentials) = with_two_factor().await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_redirect_to("/two-factor-challenge").assert_guest();

    app.get("/two-factor-challenge")
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("auth/TwoFactorChallenge");
    app.post("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("code", "no-es-este")])
        .await
        .assert_invalid(&["code"])
        .assert_guest();
    app.post("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("code", credentials.current_code())])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test(app = without_two_factor)]
async fn the_two_factor_toggle_removes_the_challenge_and_its_screens(app: Application) -> laravel::Result<()> {
    let (user, _) = with_two_factor().await?;

    app.get("/two-factor-challenge").await.assert_not_found();
    app.get("/user/two-factor-authentication")
        .acting_as(&user)
        .password_confirmed()
        .await
        .assert_not_found();
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

async fn request_code(app: &Application, email: &str) -> TestResponse {
    app.post("/magic-link").form([("email", email)]).await
}

#[laravel::test]
async fn a_code_sent_by_email_opens_the_session_once(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let sent = request_code(&app, &user.email).await;
    sent.assert_redirect_to("/magic-link");
    let code = OneTimePassword::query().first().await?.unwrap().password.to_string();
    assert_eq!(code.len(), 6);

    app.post("/magic-link/verify")
        .with_cookies_from(&sent)
        .form([("code", code)])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);
    assert_eq!(OneTimePassword::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn asking_for_a_code_does_not_reveal_whether_the_account_exists(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    let sent = request_code(&app, "nadie@example.com").await;
    sent.assert_redirect_to("/magic-link").assert_valid(&["email"]);
    mail.assert_nothing_sent();

    app.post("/magic-link/verify")
        .with_cookies_from(&sent)
        .form([("code", "123456")])
        .await
        .assert_invalid_messages(&[("code", "Código inválido o expirado.")])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn code_requests_are_limited_per_email(app: Application) {
    for _ in 0..5 {
        request_code(&app, "uno@example.com").await.assert_valid(&["email"]);
    }

    request_code(&app, "uno@example.com")
        .await
        .assert_invalid_messages(&[("email", "Demasiados intentos")]);
    request_code(&app, "dos@example.com").await.assert_valid(&["email"]);
}

#[laravel::test]
async fn a_code_expires_and_only_works_in_the_browser_that_asked_for_it(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let sent = request_code(&app, &user.email).await;
    let code = OneTimePassword::query().first().await?.unwrap().password.to_string();

    app.post("/magic-link/verify")
        .with_cookies_from(&sent)
        .header("user-agent", "Otro navegador")
        .form([("code", code.as_str())])
        .await
        .assert_invalid(&["code"]);

    app.travel(3.minutes());
    app.post("/magic-link/verify")
        .with_cookies_from(&sent)
        .form([("code", code.as_str())])
        .await
        .assert_invalid(&["code"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn five_wrong_codes_block_even_the_right_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let sent = request_code(&app, &user.email).await;
    let code = OneTimePassword::query().first().await?.unwrap().password.to_string();
    let wrong = if code == "000000" { "111111" } else { "000000" };

    for attempt in [wrong, wrong, wrong, wrong, wrong, code.as_str()] {
        app.post("/magic-link/verify")
            .with_cookies_from(&sent)
            .form([("code", attempt)])
            .await
            .assert_invalid(&["code"])
            .assert_guest();
    }

    Ok(())
}

#[laravel::test]
async fn a_code_does_not_skip_the_second_factor(app: Application) -> laravel::Result<()> {
    let (user, _) = with_two_factor().await?;
    let sent = request_code(&app, &user.email).await;
    let code = OneTimePassword::query().first().await?.unwrap().password.to_string();

    app.post("/magic-link/verify")
        .with_cookies_from(&sent)
        .form([("code", code)])
        .await
        .assert_redirect_to("/two-factor-challenge")
        .assert_guest();

    Ok(())
}

#[laravel::test(app = without_magic_links)]
async fn magic_links_disappear_with_their_toggle(app: Application) {
    app.get("/magic-link").await.assert_not_found();
    request_code(&app, "ada@example.com").await.assert_not_found();
}

#[laravel::test]
async fn the_dashboard_shows_the_three_counters(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("stats.0.label", "Usuarios totales")
        .equals("stats.0.value", 1)
        .equals("stats.1.label", "Permisos del sistema")
        .equals("stats.1.value", Permission::ALL.len())
        .equals("stats.2.label", "Módulos activos")
        .equals("stats.2.value", 6);

    Ok(())
}

#[laravel::test]
async fn an_expired_session_goes_back_to_the_login_page(app: Application) -> laravel::Result<()> {
    let expired = || app.post("/login").header("sec-fetch-site", "cross-site");

    expired()
        .form([("email", "ada@example.com")])
        .await
        .assert_redirect_to("/login")
        .assert_session_has("status", "Tu sesión expiró. Vuelve a intentarlo.");
    expired()
        .header("accept", "application/json")
        .json(json!({}))
        .await
        .assert_forbidden();

    // Con la sesión viva, el login no se muestra: lleva al inicio...
    let user = User::factory().create().await?;
    app.get("/login")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn the_account_switcher_does_not_exist_outside_local(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/dev/switch-account").await.assert_not_found();
    app.get("/dev/switch-account").acting_as(&user).await.assert_not_found();
    app.post(format!("/dev/switch-account/{}", user.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test(app = in_local)]
async fn the_account_switcher_enters_demo_accounts_only(app: Application) -> laravel::Result<()> {
    app::seeders::database().await?;
    app::seeders::database().await?;
    assert_eq!(User::query().count().await?, 3);

    let admin = User::first_where(User::email.eq("admin@example.com")).await?.unwrap();
    let user = User::first_where(User::email.eq("user@example.com")).await?.unwrap();
    let real = create!(User::factory() { email: "persona@empresa.es" }).await?;

    app.get("/dev/switch-account").await.assert_redirect_to("/login");
    app.get("/dev/switch-account")
        .acting_as(&admin)
        .await
        .assert_dont_see("persona@empresa.es")
        .assert_inertia()
        .component("auth/DevAccounts")
        .equals("accounts.Administrador.0.is_current", true)
        .equals("accounts.Usuario.0.email", "user@example.com");

    app.post(format!("/dev/switch-account/{}", user.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);
    app.post(format!("/dev/switch-account/{}", real.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    Ok(())
}
