use laravel::auth::Auth;
use laravel::http::NoContent;
use laravel::model::update;
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::Serialize;
use utoipa::{OpenApi, ToSchema};

use super::actions;
use crate::core::api::{Data, Labeled, PerPage, cursor_page, iso8601};
use crate::core::errors::ApiError;
use crate::models::{Device, DevicePolicy, Platform, User};

#[derive(OpenApi)]
#[openapi(paths(index, update_push_token, destroy))]
pub struct ApiDocs;

#[derive(Serialize, ToSchema)]
pub struct DeviceResource {
    #[schema(value_type = String, format = "uuid")]
    uuid: Uuid,
    name: Option<String>,
    platform: Option<Labeled<Platform>>,
    app_version: Option<String>,
    last_seen_at: Option<String>,
    revoked_at: Option<String>,
    /// Es el dispositivo que hace la petición.
    current: bool,
}

impl DeviceResource {
    fn new(device: Device, current_token: Option<u64>) -> Self {
        Self {
            uuid: device.uuid,
            name: device.name,
            platform: device.platform.map(|platform| Labeled {
                value: platform,
                label: platform.label().to_owned(),
            }),
            app_version: device.app_version,
            last_seen_at: device.last_seen_at.map(iso8601),
            revoked_at: device.revoked_at.map(iso8601),
            current: current_token.is_some() && device.access_token_id == current_token,
        }
    }
}

#[laravel::input]
#[derive(ToSchema)]
#[validate(authenticated)]
pub struct UpdatePushToken {
    #[validate(required, max_length(1024), label = "token de notificaciones")]
    push_token: String,
}

#[utoipa::path(get, path = "/devices", tag = "Dispositivos", params(PerPage, ("cursor" = Option<String>, Query, description = "El `next_cursor` de la página anterior")),
    responses((status = 200, description = "Una página", body = Data<Vec<DeviceResource>>)))]
pub async fn index(
    auth: Auth<User>,
    user: Authenticated<User>,
    Query(per_page): Query<PerPage>,
) -> laravel::Result<Json<Data<Vec<DeviceResource>>>> {
    let current = current_token(&auth).await?;
    let devices = Device::query()
        .filter(Device::user_id.eq(user.id))
        .order_by(Device::id.desc());

    Ok(Json(
        cursor_page(devices, &per_page, |device| DeviceResource::new(device, current)).await?,
    ))
}

/// El dispositivo sale del token en uso: así una app no puede cambiar el de otro aparato.
#[utoipa::path(put, path = "/devices/current/push-token", tag = "Dispositivos", request_body = UpdatePushToken,
    responses((status = 204, description = "Guardado"), (status = 404, description = "El token no tiene dispositivo", body = ApiError)))]
pub async fn update_push_token(
    auth: Auth<User>,
    user: Authenticated<User>,
    Valid(input): Valid<UpdatePushToken>,
) -> laravel::Result<NoContent> {
    let current = current_token(&auth).await?.or_abort(404)?;
    let mut device = Device::query()
        .filter(Device::user_id.eq(user.id))
        .filter(Device::access_token_id.eq(current))
        .filter(Device::is_active())
        .first_or_fail()
        .await?;

    update!(device {
        push_token: input.push_token,
        last_seen_at: laravel::now(),
    })
    .await?;

    Ok(NoContent)
}

#[utoipa::path(delete, path = "/devices/{device}", tag = "Dispositivos", params(("device" = String, Path, format = "uuid")),
    responses((status = 204, description = "Revocado, con su token")))]
pub async fn destroy(user: Authenticated<User>, device: Device) -> laravel::Result<NoContent> {
    user.authorize(DevicePolicy::delete, &device).await?;

    actions::revoke(&user, device).await?;

    Ok(NoContent)
}

/// `None` si la petición viene de una sesión del navegador.
async fn current_token(auth: &Auth<User>) -> laravel::Result<Option<u64>> {
    Ok(auth.token().await?.map(|token| token.id.unsigned_abs()))
}
