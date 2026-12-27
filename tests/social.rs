use app::core::access::Role;
use app::core::account::AccountStatus;
use app::models::User;
use laravel::auth::TwoFactorCredentials;
use laravel::auth::social::{self, Provider};
use laravel::db::{self, values};
use laravel::model::create;
use laravel::testing::prelude::*;

const CALLBACK: &str = "/auth/google/callback";

fn with_social() -> Application {
    app::testing::configure()
        .with_envs([
            ("AUTH_SOCIAL_LOGIN", "true"),
            ("SOCIAL_GOOGLE", "true"),
            ("AUTH_INVITATIONS", "false"),
        ])
        .create()
}

fn with_social_and_invitations() -> Application {
    app::testing::configure()
        .with_envs([
            ("AUTH_SOCIAL_LOGIN", "true"),
            ("SOCIAL_GOOGLE", "true"),
            ("AUTH_INVITATIONS", "true"),
        ])
        .create()
}

fn ada() -> social::FakeUser {
    social::User::fake("google-1")
        .name("Ada Lovelace")
        .verified_email("Ada@Example.com")
}

#[laravel::test(app = with_social)]
async fn a_new_account_is_created_and_recognized_afterwards(app: Application) -> laravel::Result<()> {
    let _social = social::fake().with(Provider::GOOGLE, ada());

    app.get("/login")
        .await
        .assert_inertia()
        .equals("social", json!(["google"]));
    app.get("/auth/google/redirect").await.assert_redirect();
    app.get(CALLBACK).await.assert_redirect_to("/dashboard");

    let user = User::query().first_or_fail().await?;
    assert_eq!((user.email.as_str(), user.role), ("ada@example.com", Role::User));
    assert!(user.email_verified_at.is_some());
    assert_eq!(user.account_status, AccountStatus::Active);

    app.get(CALLBACK).await.assert_authenticated_as(&user);
    assert_eq!(User::query().count().await?, 1);

    Ok(())
}

#[laravel::test(app = with_social)]
async fn a_verified_email_links_the_existing_account(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "ada@example.com" }).await?;
    let _social = social::fake().with(Provider::GOOGLE, ada());

    app.get(CALLBACK).await.assert_authenticated_as(&user);

    let linked = User::find_or_fail(user.id).await?;
    assert_eq!(linked.provider_id.as_deref(), Some("google-1"));

    // Su contraseña sigue sirviendo...
    app.post("/login")
        .form([("email", "ada@example.com"), ("password", "password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test(app = with_social)]
async fn linking_an_unverified_account_voids_its_password(app: Application) -> laravel::Result<()> {
    let squatted = create!(User::factory().unverified() { email: "ada@example.com" }).await?;
    let _social = social::fake().with(Provider::GOOGLE, ada());

    app.get(CALLBACK).await.assert_authenticated_as(&squatted);

    app.post("/login")
        .form([("email", "ada@example.com"), ("password", "password")])
        .await
        .assert_guest();

    Ok(())
}

#[laravel::test(app = with_social)]
async fn linking_an_unverified_account_evicts_whoever_prepared_it(app: Application) -> laravel::Result<()> {
    let credentials = TwoFactorCredentials::generate()?;
    let squatted = create!(User::factory().unverified() {
        email: "ada@example.com",
        two_factor: &credentials,
        provider: Provider::GOOGLE,
        provider_id: "google-del-atacante",
    })
    .await?;
    db::table("passkeys")
        .insert(values! {
            user_id: squatted.id,
            name: "Llave del atacante",
            credential_id: "llave",
            credential: json!({}),
        })
        .await?;
    let _social = social::fake().with(Provider::GOOGLE, ada());

    // Sin el reto de un 2FA que Ada no configuró...
    app.get(CALLBACK).await.assert_authenticated_as(&squatted);

    let linked = User::find_or_fail(squatted.id).await?;
    assert_eq!(linked.provider_id.as_deref(), Some("google-1"));
    assert!(linked.two_factor.is_none());
    assert_eq!(db::table("passkeys").count().await?, 0);

    Ok(())
}

#[laravel::test(app = with_social)]
async fn an_unverified_email_neither_links_nor_creates(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "ada@example.com" }).await?;
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-1").unverified_email("ada@example.com"),
    );

    app.get(CALLBACK).await.assert_redirect_to("/login").assert_guest();
    assert_eq!(User::query().count().await?, 1);

    Ok(())
}

#[laravel::test(app = with_social)]
async fn the_second_factor_is_still_required(app: Application) -> laravel::Result<()> {
    let credentials = TwoFactorCredentials::generate()?;
    create!(User::factory() { email: "ada@example.com", two_factor: &credentials }).await?;
    let _social = social::fake().with(Provider::GOOGLE, ada());

    app.get(CALLBACK)
        .await
        .assert_redirect_to("/two-factor-challenge")
        .assert_guest();

    Ok(())
}

#[laravel::test(app = with_social_and_invitations)]
async fn with_invitations_a_new_account_waits_for_activation(app: Application) -> laravel::Result<()> {
    let _social = social::fake().with(Provider::GOOGLE, ada());

    let response = app.get(CALLBACK).await;
    assert_eq!(
        User::query().first_or_fail().await?.account_status,
        AccountStatus::Pending
    );
    app.get("/dashboard")
        .with_cookies_from(&response)
        .await
        .assert_redirect_to("/account/pending");

    Ok(())
}

#[laravel::test(app = with_social)]
async fn a_disabled_provider_does_not_exist(app: Application) {
    app.get("/auth/github/redirect").await.assert_not_found();
    app.get("/auth/github/callback").await.assert_not_found();
}

#[laravel::test]
async fn off_leaves_no_route(app: Application) {
    app.get("/auth/google/redirect").await.assert_not_found();
    app.get("/login").await.assert_inertia().equals("social", json!([]));
}
