use app::models::{Passkey, User};
use base64::prelude::{BASE64_URL_SAFE_NO_PAD, Engine};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};
use serde_json::Value;
use sha2::{Digest, Sha256};

const SCREEN: &str = "/user/passkeys";

fn without_passkeys() -> Application {
    app::testing::configure().with_env("AUTH_PASSKEYS", "false").create()
}

/// Un autenticador virtual: guarda una llave P-256 y firma lo que le pidan, como un teléfono.
struct Authenticator {
    key: SigningKey,
    id: [u8; 16],
    user_handle: String,
    counter: u32,
}

impl Authenticator {
    const AAGUID: [u8; 16] = [
        0xfb, 0xfc, 0x30, 0x07, 0x15, 0x4e, 0x4e, 0xcc, 0x8c, 0x0b, 0x6e, 0x02, 0x05, 0x57, 0xd7, 0xbd,
    ];

    fn new(seed: u8) -> laravel::Result<Self> {
        Ok(Self {
            key: SigningKey::from_slice(&[seed; 32])?,
            id: [seed; 16],
            user_handle: String::new(),
            counter: 0,
        })
    }

    fn register(&mut self, options: &Value) -> laravel::Result<Value> {
        self.user_handle = options["user"]["id"].as_str().or_abort(404)?.to_owned();

        let point = self.key.verifying_key().to_sec1_point(false);
        let mut data = Self::header(&options["rp"]["id"], 0x45, 0);
        data.extend(Self::AAGUID);
        data.extend([0, 16]);
        data.extend(self.id);
        // Clave COSE: {1: 2 (EC2), 3: -7 (ES256), -1: 1 (P-256), -2: x, -3: y}
        data.extend([0xa5, 0x01, 0x02, 0x03, 0x26, 0x20, 0x01, 0x21, 0x58, 32]);
        data.extend(point.x().or_abort(404)?);
        data.extend([0x22, 0x58, 32]);
        data.extend(point.y().or_abort(404)?);

        // {"fmt": "none", "attStmt": {}, "authData": …}
        let mut attestation = vec![0xa3, 0x63];
        attestation.extend(b"fmt\x64none\x67attStmt\xa0\x68authData\x58");
        attestation.push(u8::try_from(data.len())?);
        attestation.extend(&data);

        Ok(json!({
            "id": encode(self.id),
            "rawId": encode(self.id),
            "type": "public-key",
            "clientExtensionResults": {},
            "response": {
                "clientDataJSON": encode(client_data("webauthn.create", options, &origin())),
                "attestationObject": encode(attestation),
                "authenticatorData": encode(data),
            },
        }))
    }

    fn sign(&mut self, options: &Value) -> laravel::Result<Value> {
        self.sign_from(options, &origin())
    }

    fn sign_from(&mut self, options: &Value, origin: &str) -> laravel::Result<Value> {
        self.counter += 1;

        let client_data = client_data("webauthn.get", options, origin);
        let data = Self::header(&options["rpId"], 0x05, self.counter);
        let signed = [data.as_slice(), Sha256::digest(&client_data).as_slice()].concat();
        let signature: Signature = self.key.sign(&signed);

        Ok(json!({
            "id": encode(self.id),
            "rawId": encode(self.id),
            "type": "public-key",
            "clientExtensionResults": {},
            "response": {
                "clientDataJSON": encode(client_data),
                "authenticatorData": encode(data),
                "signature": encode(signature.to_der()),
                "userHandle": self.user_handle,
            },
        }))
    }

    fn header(rp_id: &Value, flags: u8, counter: u32) -> Vec<u8> {
        let mut data = Sha256::digest(rp_id.as_str().unwrap_or_default()).to_vec();
        data.push(flags);
        data.extend(counter.to_be_bytes());

        data
    }
}

fn origin() -> String {
    laravel::config().app.url.trim_end_matches('/').to_owned()
}

fn encode(bytes: impl AsRef<[u8]>) -> String {
    BASE64_URL_SAFE_NO_PAD.encode(bytes)
}

fn client_data(ceremony: &str, options: &Value, origin: &str) -> Vec<u8> {
    json!({ "type": ceremony, "challenge": options["challenge"], "origin": origin, "crossOrigin": false })
        .to_string()
        .into_bytes()
}

fn options(response: &TestResponse) -> Value {
    response.json()["options"].clone()
}

async fn register(app: &Application, user: &User, seed: u8) -> laravel::Result<Authenticator> {
    let mut authenticator = Authenticator::new(seed)?;
    let challenge = app
        .get("/user/passkeys/options")
        .acting_as(user)
        .password_confirmed()
        .await;

    app.post(SCREEN)
        .acting_as(user)
        .password_confirmed()
        .with_cookies_from(&challenge)
        .json(json!({ "name": "MacBook", "credential": authenticator.register(&options(&challenge))? }))
        .await
        .assert_created()
        .assert_json_path("name", "MacBook");

    Ok(authenticator)
}

#[laravel::test]
async fn a_passkey_is_registered_and_signs_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut authenticator = register(&app, &user, 1).await?;

    app.get(SCREEN)
        .acting_as(&user)
        .password_confirmed()
        .await
        .assert_inertia()
        .component("auth/Passkeys")
        .has_count("passkeys", 1)
        .equals("passkeys.0.name", "MacBook")
        .equals("passkeys.0.authenticator", "Apple Passwords")
        .equals("passkeys.0.last_used_at", json!(null));

    let challenge = app.get("/passkeys/login/options").await;
    challenge.assert_ok();
    app.post("/passkeys/login")
        .with_cookies_from(&challenge)
        .json(json!({ "credential": authenticator.sign(&options(&challenge))? }))
        .await
        .assert_ok()
        .assert_authenticated_as(&user)
        .assert_json_path_where("redirect", |redirect: String| redirect.ends_with("/dashboard"));

    let passkey = Passkey::query().first_or_fail().await?;
    assert!(passkey.last_used_at.is_some());

    Ok(())
}

#[laravel::test]
async fn an_answer_cannot_be_replayed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut authenticator = register(&app, &user, 2).await?;

    let challenge = app.get("/passkeys/login/options").await;
    let answer = json!({ "credential": authenticator.sign(&options(&challenge))? });
    let first = app
        .post("/passkeys/login")
        .with_cookies_from(&challenge)
        .json(&answer)
        .await;
    first.assert_ok();
    let logout = app.post("/logout").with_cookies_from(&first).await;

    app.post("/passkeys/login")
        .with_cookies_from(&logout)
        .json(&answer)
        .await
        .assert_unprocessable()
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_signature_for_another_site_or_from_an_unknown_key_is_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut authenticator = register(&app, &user, 3).await?;

    let challenge = app.get("/passkeys/login/options").await;
    let phished = authenticator.sign_from(&options(&challenge), "https://malicioso.example")?;
    app.post("/passkeys/login")
        .with_cookies_from(&challenge)
        .json(json!({ "credential": phished }))
        .await
        .assert_unprocessable()
        .assert_guest();

    let challenge = app.get("/passkeys/login/options").await;
    let mut unknown = Authenticator::new(4)?;
    unknown.user_handle.clone_from(&authenticator.user_handle);
    app.post("/passkeys/login")
        .with_cookies_from(&challenge)
        .json(json!({ "credential": unknown.sign(&options(&challenge))? }))
        .await
        .assert_unprocessable()
        .assert_guest();

    // La misma credencial, firmada con otra llave...
    let challenge = app.get("/passkeys/login/options").await;
    unknown.id = authenticator.id;
    app.post("/passkeys/login")
        .with_cookies_from(&challenge)
        .json(json!({ "credential": unknown.sign(&options(&challenge))? }))
        .await
        .assert_unprocessable()
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_passkey_replaces_the_password_confirmation(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut authenticator = register(&app, &user, 5).await?;

    let challenge = app.get("/passkeys/confirm/options").acting_as(&user).await;
    challenge.assert_ok();
    let confirmed = app
        .post("/passkeys/confirm")
        .acting_as(&user)
        .with_cookies_from(&challenge)
        .json(json!({ "credential": authenticator.sign(&options(&challenge))? }))
        .await;
    confirmed.assert_ok();

    app.get(SCREEN)
        .acting_as(&user)
        .with_cookies_from(&confirmed)
        .await
        .assert_ok();

    // La passkey de otro no confirma mi sesión...
    let other = User::factory().create().await?;
    register(&app, &other, 6).await?;
    let challenge = app.get("/passkeys/confirm/options").acting_as(&other).await;
    app.post("/passkeys/confirm")
        .acting_as(&other)
        .with_cookies_from(&challenge)
        .json(json!({ "credential": authenticator.sign(&options(&challenge))? }))
        .await
        .assert_unprocessable();

    Ok(())
}

#[laravel::test]
async fn the_same_device_is_not_registered_twice(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut authenticator = register(&app, &user, 7).await?;
    let other = User::factory().create().await?;

    let challenge = app
        .get("/user/passkeys/options")
        .acting_as(&other)
        .password_confirmed()
        .await;
    app.post(SCREEN)
        .acting_as(&other)
        .password_confirmed()
        .with_cookies_from(&challenge)
        .json(json!({ "name": "Copia", "credential": authenticator.register(&options(&challenge))? }))
        .await
        .assert_unprocessable();

    assert_eq!(Passkey::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn the_screen_asks_for_a_verified_user_with_a_confirmed_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let unverified = User::factory().unverified().create().await?;

    app.get(SCREEN).await.assert_redirect_to("/login");
    app.get(SCREEN)
        .acting_as(&unverified)
        .await
        .assert_redirect_to("/email/verify");
    app.get(SCREEN)
        .acting_as(&user)
        .await
        .assert_redirect_to("/user/confirm-password");
    app.get("/user/passkeys/options")
        .acting_as(&user)
        .await
        .assert_redirect_to("/user/confirm-password");

    Ok(())
}

#[laravel::test]
async fn only_the_owner_sees_and_deletes_a_passkey(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    register(&app, &owner, 8).await?;
    let path = format!("{SCREEN}/{}", Passkey::query().first_or_fail().await?.id);

    let superadmin = User::factory()
        .role(app::core::access::Role::Superadmin)
        .create()
        .await?;

    app.get(SCREEN)
        .acting_as(&superadmin)
        .password_confirmed()
        .await
        .assert_inertia()
        .has_count("passkeys", 0);
    app.delete(&path)
        .acting_as(&superadmin)
        .password_confirmed()
        .await
        .assert_not_found();
    app.delete(&path)
        .acting_as(&owner)
        .await
        .assert_redirect_to("/user/confirm-password");
    assert_eq!(Passkey::query().count().await?, 1);

    app.delete(&path)
        .acting_as(&owner)
        .password_confirmed()
        .await
        .assert_redirect();
    assert_eq!(Passkey::query().count().await?, 0);

    Ok(())
}

#[laravel::test(app = without_passkeys)]
async fn off_leaves_no_route(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(SCREEN)
        .acting_as(&user)
        .password_confirmed()
        .await
        .assert_not_found();
    app.get("/passkeys/login/options").await.assert_not_found();
    app.get("/login").await.assert_inertia().equals("passkeys", false);

    Ok(())
}
