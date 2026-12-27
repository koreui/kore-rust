use laravel::model::update;

use crate::models::{Notification, User};

/// Marcar otra vez un aviso leído no mueve su fecha.
pub async fn mark_read(mut notification: Notification) -> laravel::Result<Notification> {
    if notification.read_at.is_none() {
        update!(notification {
            read_at: laravel::now()
        })
        .await?;
    }

    Ok(notification)
}

/// Cuántos marcó.
pub async fn mark_all_read(user: &User) -> laravel::Result<u64> {
    update!(Notification::unread_of(user) { read_at: laravel::now() }).await
}
