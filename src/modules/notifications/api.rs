use laravel::prelude::*;
use laravel::str::Uuid;
use serde::Serialize;
use serde_json::Value;
use utoipa::{OpenApi, ToSchema};

use super::actions;
use super::input::UpdatePreference;
use super::listing::{InboxFilters, inbox};
use super::preferences::{self, CategoryPreference};
use crate::core::api::{CursorMeta, Data, PerPage, cursor_page, iso8601};
use crate::core::contracts::notifications::NotificationCategory;
use crate::models::{Notification, NotificationPolicy, User};

#[derive(OpenApi)]
#[openapi(paths(index, read, read_all, preferences, update_preference))]
pub struct ApiDocs;

#[derive(Serialize, ToSchema)]
pub struct NotificationResource {
    #[schema(value_type = String, format = "uuid")]
    id: Uuid,
    category: NotificationCategory,
    title: String,
    body: String,
    url: Option<String>,
    payload: Value,
    read: bool,
    read_at: Option<String>,
    created_at: String,
}

impl From<Notification> for NotificationResource {
    fn from(notification: Notification) -> Self {
        Self {
            id: notification.id,
            category: notification.category,
            title: notification.title,
            body: notification.body,
            url: notification.url,
            payload: notification.data,
            read: notification.read_at.is_some(),
            read_at: notification.read_at.map(iso8601),
            created_at: iso8601(notification.created_at),
        }
    }
}

/// El contador viaja en cada respuesta para que la app no tenga que pedirlo aparte.
#[derive(Serialize, ToSchema)]
pub struct InboxMeta {
    #[serde(flatten)]
    cursor: Option<CursorMeta>,
    unread_count: u64,
}

#[derive(Serialize, ToSchema)]
pub struct MarkedAll {
    marked: u64,
    unread_count: u64,
}

#[derive(Serialize, ToSchema)]
pub struct PreferencesMeta {
    push_available: bool,
}

type Preferences = Json<Data<Vec<CategoryPreference>, PreferencesMeta>>;

#[utoipa::path(get, path = "/me/notifications", tag = "Notificaciones", params(InboxFilters, PerPage, ("cursor" = Option<String>, Query, description = "El `next_cursor` de la página anterior")),
    responses((status = 200, description = "Una página", body = Data<Vec<NotificationResource>, InboxMeta>)))]
pub async fn index(
    user: Authenticated<User>,
    Query(filters): Query<InboxFilters>,
    Query(per_page): Query<PerPage>,
) -> laravel::Result<Json<Data<Vec<NotificationResource>, InboxMeta>>> {
    let page = cursor_page(inbox(&user, &filters), &per_page, NotificationResource::from).await?;

    Ok(Json(Data {
        data: page.data,
        meta: Some(InboxMeta {
            cursor: page.meta,
            unread_count: Notification::unread_of(&user).count().await?,
        }),
    }))
}

#[utoipa::path(post, path = "/me/notifications/{notification}/read", tag = "Notificaciones", params(("notification" = String, Path, format = "uuid")),
    responses((status = 200, description = "Marcada como leída", body = Data<NotificationResource, InboxMeta>)))]
pub async fn read(
    user: Authenticated<User>,
    notification: Notification,
) -> laravel::Result<Json<Data<NotificationResource, InboxMeta>>> {
    user.authorize(NotificationPolicy::update, &notification).await?;

    let notification = actions::mark_read(notification).await?;

    Ok(Json(Data {
        data: notification.into(),
        meta: Some(InboxMeta {
            cursor: None,
            unread_count: Notification::unread_of(&user).count().await?,
        }),
    }))
}

#[utoipa::path(post, path = "/me/notifications/read-all", tag = "Notificaciones",
    responses((status = 200, description = "Cuántas se marcaron", body = Data<MarkedAll>)))]
pub async fn read_all(user: Authenticated<User>) -> laravel::Result<Json<Data<MarkedAll>>> {
    Ok(Json(Data::new(MarkedAll {
        marked: actions::mark_all_read(&user).await?,
        unread_count: 0,
    })))
}

#[utoipa::path(get, path = "/me/notification-preferences", tag = "Notificaciones",
    responses((status = 200, description = "Los canales de cada categoría", body = Data<Vec<CategoryPreference>, PreferencesMeta>)))]
pub async fn preferences(user: Authenticated<User>) -> laravel::Result<Preferences> {
    catalog(&user).await
}

#[utoipa::path(put, path = "/me/notification-preferences", tag = "Notificaciones", request_body = UpdatePreference,
    responses((status = 200, description = "El catálogo ya actualizado", body = Data<Vec<CategoryPreference>, PreferencesMeta>)))]
pub async fn update_preference(
    user: Authenticated<User>,
    Valid(input): Valid<UpdatePreference>,
) -> laravel::Result<Preferences> {
    preferences::save(&user, input).await?;

    catalog(&user).await
}

async fn catalog(user: &User) -> laravel::Result<Preferences> {
    Ok(Json(Data {
        data: preferences::all(user).await?,
        meta: Some(PreferencesMeta {
            push_available: preferences::push_available(),
        }),
    }))
}
