//! Ceremonias y gestión de passkeys. Las URL y las formas del JSON son las del cliente oficial,
//! `@laravel/passkeys`.

use std::time::SystemTime;

use base64::prelude::{BASE64_URL_SAFE_NO_PAD, Engine};
use laravel::auth::Auth;
use laravel::http::Created;
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::session::Session;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use webauthn_rs::prelude::{
    CredentialID, DiscoverableAuthentication, Passkey as Credential, PasskeyAuthentication, PasskeyRegistration,
    PublicKeyCredential, RegisterPublicKeyCredential,
};

use super::webauthn::{relying_party, user_handle};
use super::{authenticators, dashboard};
use crate::core::toast;
use crate::models::{Passkey, User};

// Cada reto se saca de la sesión al responderlo, así que sólo sirve una vez...
const REGISTRATION: &str = "passkey.registration";
const LOGIN: &str = "passkey.login";
const CONFIRMATION: &str = "passkey.confirmation";

/// La clave que lee `RequirePassword`. El framework sólo la escribe con la contraseña en la mano.
const PASSWORD_CONFIRMED_AT: &str = "auth.password_confirmed_at";

#[laravel::input]
#[validate(authenticated)]
pub struct StorePasskey {
    #[validate(required, max_length(255), label = "nombre")]
    name: String,
    #[validate(required, label = "passkey")]
    credential: Value,
}

#[laravel::input]
#[validate(anyone)]
pub struct Assertion {
    #[validate(required, label = "passkey")]
    credential: Value,
    #[serde(default)]
    remember: bool,
}

#[derive(Serialize)]
struct Row {
    id: u64,
    name: String,
    authenticator: Option<&'static str>,
    created_at: Timestamp,
    last_used_at: Option<Timestamp>,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let passkeys: Vec<Row> = of(&user)
        .await?
        .into_iter()
        .map(|passkey| Row {
            id: passkey.id,
            name: passkey.name,
            authenticator: passkey.aaguid.and_then(authenticators::label),
            created_at: passkey.created_at,
            last_used_at: passkey.last_used_at,
        })
        .collect();

    Ok(inertia::render("auth/Passkeys", props! { passkeys }))
}

pub async fn registration_options(user: Authenticated<User>, session: Session) -> laravel::Result<Json<Value>> {
    let registered: Vec<CredentialID> = of(&user)
        .await?
        .iter()
        .map(|passkey| passkey.credential.cred_id().clone())
        .collect();

    let (challenge, state) =
        relying_party()?.start_passkey_registration(user_handle(&user)?, &user.email, &user.name, Some(registered))?;
    session.put(REGISTRATION, state);

    let mut options = public_key(&challenge)?;
    // Sin esto, el autenticador puede no guardar a quién pertenece y no serviría para entrar sin
    // escribir el correo...
    options["authenticatorSelection"]["residentKey"] = json!("required");
    options["authenticatorSelection"]["requireResidentKey"] = json!(true);

    Ok(Json(json!({ "options": options })))
}

pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(form): Valid<StorePasskey>,
) -> laravel::Result<Created<Value>> {
    let Some(credential) = register(&session, &form.credential)? else {
        invalid!(credential => lang::get!("No se pudo registrar la passkey. Inténtalo de nuevo."));
    };

    let credential_id = BASE64_URL_SAFE_NO_PAD.encode(credential.cred_id());

    if Passkey::query()
        .filter(Passkey::credential_id.eq(&credential_id))
        .exists()
        .await?
    {
        invalid!(credential => lang::get!("No se pudo registrar la passkey. Inténtalo de nuevo."));
    }

    let passkey = create!(Passkey {
        user_id: user.id,
        name: form.name,
        credential_id,
        credential,
        aaguid: aaguid(&form.credential),
    })
    .await?;

    Ok(Created(json!({ "id": passkey.id.to_string(), "name": passkey.name })))
}

/// Se busca entre las del propio usuario: la de otro es un 404, también para un superadministrador.
pub async fn destroy(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    let passkey = Passkey::query()
        .filter(Passkey::id.eq(id) & Passkey::user_id.eq(user.id))
        .first_or_fail()
        .await?;

    passkey.delete().await?;
    toast::success(lang::get!("Passkey eliminada."))?;

    Ok(Redirect::back())
}

pub async fn login_options(session: Session) -> laravel::Result<Json<Value>> {
    let (challenge, state) = relying_party()?.start_discoverable_authentication()?;
    session.put(LOGIN, state);

    Ok(Json(json!({ "options": public_key(&challenge)? })))
}

/// No pide el 2FA: la passkey ya exige tener el dispositivo y desbloquearlo.
pub async fn login(auth: Auth<User>, session: Session, Valid(form): Valid<Assertion>) -> laravel::Result<Response> {
    let Some(user) = verify_login(&session, &form.credential).await? else {
        invalid!(credential => lang::get!("No se pudo entrar con esa passkey."));
    };

    auth.login(&user).remember(form.remember).await?;

    redirect_as_json(Redirect::intended(dashboard::show, ()))
}

pub async fn confirmation_options(user: Authenticated<User>, session: Session) -> laravel::Result<Json<Value>> {
    let credentials = credentials(of(&user).await?);

    if credentials.is_empty() {
        invalid!(credential => lang::get!("Todavía no tienes passkeys"));
    }

    let (challenge, state) = relying_party()?.start_passkey_authentication(&credentials)?;
    session.put(CONFIRMATION, state);

    Ok(Json(json!({ "options": public_key(&challenge)? })))
}

/// Equivale a volver a escribir la contraseña.
pub async fn confirm(
    user: Authenticated<User>,
    session: Session,
    Valid(form): Valid<Assertion>,
) -> laravel::Result<Response> {
    if !verify_confirmation(&user, &session, &form.credential).await? {
        invalid!(credential => lang::get!("No se pudo confirmar con esa passkey."));
    }

    session.put(PASSWORD_CONFIRMED_AT, SystemTime::try_from(laravel::now().timestamp())?);

    redirect_as_json(Redirect::intended(dashboard::show, ()))
}

fn register(session: &Session, credential: &Value) -> laravel::Result<Option<Credential>> {
    let Some(state) = session.pull::<PasskeyRegistration>(REGISTRATION) else {
        return Ok(None);
    };
    let Ok(response) = RegisterPublicKeyCredential::deserialize(credential) else {
        return Ok(None);
    };

    Ok(relying_party()?.finish_passkey_registration(&response, &state).ok())
}

async fn verify_login(session: &Session, credential: &Value) -> laravel::Result<Option<User>> {
    let Some(state) = session.pull::<DiscoverableAuthentication>(LOGIN) else {
        return Ok(None);
    };
    let Ok(response) = PublicKeyCredential::deserialize(credential) else {
        return Ok(None);
    };
    let relying_party = relying_party()?;
    let Ok((handle, credential_id)) = relying_party.identify_discoverable_authentication(&response) else {
        return Ok(None);
    };

    let Some(passkey) = find(credential_id).await? else {
        return Ok(None);
    };
    let user = User::find_or_fail(passkey.user_id).await?;

    if user_handle(&user)? != handle {
        return Ok(None);
    }

    let Ok(result) = relying_party.finish_discoverable_authentication_v2(&response, state, &*passkey.credential) else {
        return Ok(None);
    };
    mark_as_used(passkey, &result).await?;

    Ok(Some(user))
}

async fn verify_confirmation(user: &User, session: &Session, credential: &Value) -> laravel::Result<bool> {
    let Some(state) = session.pull::<PasskeyAuthentication>(CONFIRMATION) else {
        return Ok(false);
    };
    let Ok(response) = PublicKeyCredential::deserialize(credential) else {
        return Ok(false);
    };
    let Ok(result) = relying_party()?.finish_passkey_authentication(&response, &state) else {
        return Ok(false);
    };
    // Pudo eliminarse entre el reto y la respuesta...
    let Some(passkey) = find(result.cred_id())
        .await?
        .filter(|passkey| passkey.user_id == user.id)
    else {
        return Ok(false);
    };
    mark_as_used(passkey, &result).await?;

    Ok(true)
}

async fn find(credential_id: &[u8]) -> laravel::Result<Option<Passkey>> {
    Passkey::first_where(Passkey::credential_id.eq(BASE64_URL_SAFE_NO_PAD.encode(credential_id))).await
}

/// Guarda también el contador de firmas, con el que se detecta una llave clonada.
async fn mark_as_used(
    mut passkey: Passkey,
    result: &webauthn_rs::prelude::AuthenticationResult,
) -> laravel::Result<()> {
    let mut credential = (*passkey.credential).clone();
    credential.update_credential(result);

    update!(passkey {
        credential,
        last_used_at: laravel::now()
    })
    .await?;

    Ok(())
}

async fn of(user: &User) -> laravel::Result<Vec<Passkey>> {
    Passkey::query()
        .filter(Passkey::user_id.eq(user.id))
        .order_by(Passkey::id.desc())
        .get()
        .await
}

fn credentials(passkeys: Vec<Passkey>) -> Vec<Credential> {
    passkeys
        .into_iter()
        .map(|passkey| (*passkey.credential).clone())
        .collect()
}

fn public_key(challenge: &impl Serialize) -> laravel::Result<Value> {
    Ok(serde_json::to_value(challenge)?["publicKey"].take())
}

/// Los bytes 37 a 52 de los datos del autenticador. Los da el navegador sin firmar: valen para
/// mostrar un nombre, no para decidir nada.
fn aaguid(credential: &Value) -> Option<Uuid> {
    let data = BASE64_URL_SAFE_NO_PAD
        .decode(credential["response"]["authenticatorData"].as_str()?)
        .ok()?;

    Uuid::from_slice(data.get(37..53)?)
        .ok()
        .filter(|aaguid| !aaguid.is_nil())
}

/// El cliente pide con `fetch` y navega él mismo a `redirect`.
fn redirect_as_json(redirect: Redirect) -> laravel::Result<Response> {
    let response = redirect.into_response();
    let location = response
        .headers()
        .get("location")
        .and_then(|location| location.to_str().ok())
        .unwrap_or("/")
        .to_owned();

    Ok(Json(json!({ "redirect": location })).into_response())
}
