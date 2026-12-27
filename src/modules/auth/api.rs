use std::collections::BTreeSet;

use laravel::auth::{Auth, NewAccessToken};
use laravel::hash::Password;
use laravel::http::{Created, Next, NoContent, middleware};
use laravel::lang;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;
use utoipa::{OpenApi, ToSchema};

use super::tokens::{self, Device};
use crate::config::api::Api;
use crate::config::toggles::toggles;
use crate::core::access::{Permission, Role};
use crate::core::api::{Data, iso8601, throttle_auth};
use crate::core::errors::{ApiError, TwoFactorRequired};
use crate::models::User;

#[derive(OpenApi)]
#[openapi(paths(login, refresh, logout, logout_all, me, user))]
pub struct ApiDocs;

#[laravel::input]
#[derive(ToSchema)]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), label = "correo electrónico")]
    email: String,
    #[validate(required, label = "contraseña")]
    #[schema(value_type = String)]
    password: Password,
    #[validate(required, max_length(255), label = "nombre del dispositivo")]
    device_name: String,
    #[validate(max_length(191), label = "identificador del dispositivo")]
    device_id: Option<String>,
    #[validate(one_of(["ios", "android", "web", "cli"]), label = "plataforma")]
    platform: Option<String>,
    #[validate(max_length(32), label = "versión de la aplicación")]
    app_version: Option<String>,
}

/// Trae también al usuario para que el cliente pinte su menú sin otra petición.
#[derive(Serialize, ToSchema)]
pub struct IssuedToken {
    token: String,
    token_type: &'static str,
    expires_at: Option<String>,
    user: Me,
}

#[derive(Serialize, ToSchema)]
pub struct Me {
    id: u64,
    name: String,
    email: String,
    roles: [Role; 1],
    permissions: BTreeSet<Permission>,
}

impl From<User> for Me {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            roles: [user.role],
            permissions: user.effective_permissions(),
            name: user.name,
            email: user.email,
        }
    }
}

/// Las rutas se registran antes de que exista `laravel::config()`: la cifra se lee al llegar la
/// petición.
#[middleware]
pub async fn throttle_credentials(request: Request, next: Next) -> laravel::Result<Response> {
    let throttle = throttle_auth(laravel::config().section::<Api>());

    throttle.handle(request, next).await
}

/// Cambia unas credenciales por un token.
#[utoipa::path(post, path = "/auth/login", tag = "Autenticación", security(()), request_body = Login,
    responses(
        (status = 201, description = "Token emitido", body = Data<IssuedToken>),
        (status = 403, description = "La cuenta tiene 2FA (`two_factor_required`) o no está activa", body = ApiError),
    ))]
pub async fn login(auth: Auth<User>, Valid(form): Valid<Login>) -> laravel::Result<Created<Data<IssuedToken>>> {
    let Some(user) = auth.validate(&form.email, &form.password).await? else {
        invalid!(email => lang::get!("These credentials do not match our records."));
    };

    // Aceptar sólo la contraseña publicaría una puerta que se salta el segundo factor...
    if toggles().two_factor && user.has_two_factor() {
        return Err(TwoFactorRequired.into());
    }

    let token = tokens::issue(
        &user,
        Device {
            name: form.device_name,
            id: form.device_id,
            platform: form.platform,
            app_version: form.app_version,
            replaces: None,
        },
    )
    .await?;

    Ok(issued(&token, user))
}

/// Cambia el token por otro con los permisos de ahora y el mismo nombre de dispositivo.
#[utoipa::path(post, path = "/auth/refresh", tag = "Autenticación",
    responses((status = 201, description = "Token nuevo; el anterior deja de valer", body = Data<IssuedToken>)))]
pub async fn refresh(
    auth: Auth<User>,
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Created<Data<IssuedToken>>> {
    let current = auth.token().await?.or_abort(401)?;
    let device = Device {
        name: current.name.clone(),
        replaces: Some(current.id.unsigned_abs()),
        ..Device::default()
    };

    let token = tokens::issue(&user, device).await?;
    tokens::revoke(&user, &current, "refresh").await?;

    Ok(issued(&token, user))
}

/// Revoca el token de la petición.
#[utoipa::path(post, path = "/auth/logout", tag = "Autenticación",
    responses((status = 204, description = "Revocado")))]
pub async fn logout(auth: Auth<User>, user: Authenticated<User>) -> laravel::Result<NoContent> {
    let current = auth.token().await?.or_abort(401)?;
    tokens::revoke(&user, &current, "logout").await?;

    Ok(NoContent)
}

/// Incluye el token de la petición: es lo que se espera de un «perdí el teléfono».
#[utoipa::path(post, path = "/auth/logout-all", tag = "Autenticación",
    responses((status = 204, description = "Revocados todos")))]
pub async fn logout_all(user: Authenticated<User>) -> laravel::Result<NoContent> {
    tokens::revoke_all(&user, "logout_all").await?;

    Ok(NoContent)
}

#[utoipa::path(get, path = "/auth/me", tag = "Autenticación",
    responses((status = 200, description = "La cuenta del token", body = Data<Me>)))]
pub async fn me(Authenticated(user): Authenticated<User>) -> Json<Data<Me>> {
    Json(Data::new(user.into()))
}

/// La misma respuesta que `/auth/me`.
#[utoipa::path(get, path = "/user", tag = "Autenticación",
    responses((status = 200, description = "La cuenta del token", body = Data<Me>)))]
pub async fn user(user: Authenticated<User>) -> Json<Data<Me>> {
    me(user).await
}

fn issued(token: &NewAccessToken, user: User) -> Created<Data<IssuedToken>> {
    Created(Data::new(IssuedToken {
        token: token.plain_text().to_owned(),
        token_type: "Bearer",
        expires_at: token.token().expires_at.map(iso8601),
        user: user.into(),
    }))
}
