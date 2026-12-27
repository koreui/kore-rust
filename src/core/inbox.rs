//! La campana del encabezado. Vive aquí porque la pintan todas las páginas.

use laravel::lang;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::config::notifications::Notifications;
use crate::models::{Notification, User};

const PREVIEW: u64 = 5;

/// Un aviso tal como lo pintan la campana y la bandeja.
#[derive(Serialize)]
pub struct Notice {
    id: Uuid,
    title: String,
    body: String,
    category: String,
    url: Option<String>,
    unread: bool,
    created_at: Timestamp,
}

impl From<Notification> for Notice {
    fn from(notification: Notification) -> Self {
        Self {
            id: notification.id,
            title: notification.title,
            body: notification.body,
            category: lang::get!(notification.category.label()),
            url: notification.url.filter(|url| !url.is_empty()),
            unread: notification.read_at.is_none(),
            created_at: notification.created_at,
        }
    }
}

#[derive(Serialize)]
pub struct Bell {
    unread: u64,
    latest: Vec<Notice>,
    poll_seconds: u32,
}

impl Bell {
    pub async fn of(user: &User) -> laravel::Result<Self> {
        let latest = Notification::query()
            .filter(Notification::user_id.eq(user.id))
            .order_by(Notification::created_at.desc())
            .order_by(Notification::id.desc())
            .limit(PREVIEW)
            .get()
            .await?;

        Ok(Self {
            unread: Notification::unread_of(user).count().await?,
            latest: latest.into_iter().map(Notice::from).collect(),
            poll_seconds: laravel::config().section::<Notifications>().bell_poll_seconds,
        })
    }
}
