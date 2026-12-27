use laravel::mail::{Address, Message};
use laravel::notification::{Mail, Receives, ReceivesMail, Selected};
use laravel::view::{data, view};
use laravel::{notification, url};
use serde::{Deserialize, Serialize};

use crate::config::notifications::Channels;
use crate::config::toggles::toggles;
use crate::core::contracts::notifications::{NotificationCategory, NotificationPayload};
use crate::core::contracts::push::PushTokenDirectory;
use crate::models::User;

/// Un destinatario con sus preferencias ya leídas: `channels` no puede consultar la base.
pub struct Recipient {
    pub user: User,
    pub channels: Channels,
}

impl ReceivesMail for Recipient {
    fn mail_address(&self) -> Option<Address> {
        Some(Address::from(&self.user))
    }
}

impl Receives<Push> for Recipient {
    fn route(&self) -> Option<u64> {
        Some(self.user.id)
    }
}

/// La parte de un aviso que sale de la aplicación. A la bandeja lo escribe `InboxNotifier`.
pub struct Notice {
    pub payload: NotificationPayload,
}

#[notification]
impl Notice {
    fn mail(&self, _recipient: &Recipient) -> Message {
        let path = self.payload.url.as_deref().filter(|path| !path.is_empty());

        Message::new().subject(&self.payload.title).view(view(
            "mail.notification",
            data! {
                title => self.payload.title,
                body => self.payload.body,
                url => path.map(|path| url::to(path).to_string()),
            },
        ))
    }

    #[via(Push)]
    fn push(&self, _recipient: &Recipient) -> PushMessage {
        PushMessage {
            category: self.payload.category,
            title: self.payload.title.clone(),
            body: self.payload.body.clone(),
            url: self.payload.url.clone(),
        }
    }

    /// Lo que admite el aviso y además quiere la persona.
    fn channels(&self, recipient: &Recipient, channels: &mut Selected<Self, Recipient>) {
        if self.payload.mail && recipient.channels.mail {
            channels.add(Mail);
        }

        if self.payload.push && recipient.channels.push {
            channels.add(Push);
        }
    }
}

#[derive(Clone, Copy)]
pub struct Push;

#[derive(Serialize, Deserialize)]
pub struct PushMessage {
    pub category: NotificationCategory,
    pub title: String,
    pub body: String,
    pub url: Option<String>,
}

#[notification::channel(name = "push")]
impl Push {
    /// Aquí se conecta FCM, APNs o Expo. Hasta entonces sólo deja una línea en el log, sin los
    /// tokens (son credenciales) ni el cuerpo (puede llevar datos personales).
    async fn send(user_id: u64, message: PushMessage) -> laravel::Result<()> {
        if !toggles().devices {
            tracing::info!(
                user_id,
                "notifications.push: sin directorio de tokens, no se envía nada"
            );

            return Ok(());
        }

        let directory = laravel::resolve::<dyn PushTokenDirectory>().await?;
        let tokens = directory.tokens_for(user_id).await?;

        if !tokens.is_empty() {
            tracing::info!(
                user_id,
                tokens = tokens.len(),
                category = message.category.label(),
                title = message.title,
                url = message.url,
                "notifications.push",
            );
        }

        Ok(())
    }
}
