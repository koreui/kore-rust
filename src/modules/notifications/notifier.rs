use async_trait::async_trait;
use laravel::model::row;
use laravel::notification;

use super::messages::{Notice, Recipient};
use super::preferences;
use crate::config::notifications::default_channels;
use crate::core::contracts::notifications::{NotificationPayload, Notifier};
use crate::models::{Notification, User};

/// Guarda el aviso en la bandeja en el acto y manda el correo y el push por la cola.
pub struct InboxNotifier;

#[async_trait]
impl Notifier for InboxNotifier {
    async fn notify(&self, user_id: u64, payload: NotificationPayload) -> laravel::Result<()> {
        self.notify_many(&[user_id], payload).await
    }

    /// Quien ya no existe no recibe nada, y quien está repetido recibe un solo aviso.
    async fn notify_many(&self, user_ids: &[u64], payload: NotificationPayload) -> laravel::Result<()> {
        let users = User::query()
            .filter(User::id.is_in(user_ids.iter().copied()))
            .get()
            .await?;

        let chosen = preferences::chosen(&users, payload.category).await?;
        let recipients: Vec<_> = users
            .into_iter()
            .map(|user| Recipient {
                channels: chosen
                    .get(&user.id)
                    .copied()
                    .unwrap_or_else(|| default_channels(payload.category)),
                user,
            })
            .collect();

        let inbox: Vec<_> = recipients
            .iter()
            .filter(|recipient| recipient.channels.in_app)
            .map(|recipient| {
                row!(Notification {
                    user_id: recipient.user.id,
                    category: payload.category,
                    title: payload.title.clone(),
                    body: payload.body.clone(),
                    url: payload.url.clone(),
                    data: payload.data.clone(),
                })
            })
            .collect();

        if !inbox.is_empty() {
            Notification::insert(inbox).await?;
        }

        notification::to(&recipients).queue(Notice { payload }).await
    }
}
