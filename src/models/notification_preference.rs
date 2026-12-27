use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use super::User;
use crate::config::notifications::Channels;
use crate::core::contracts::notifications::NotificationCategory;

/// Lo que alguien eligió para una categoría. Sin fila vale `config::notifications::default_channels`.
#[model]
pub struct NotificationPreference {
    pub id: u64,
    pub user_id: u64,
    pub category: NotificationCategory,
    pub in_app: bool,
    pub mail: bool,
    pub push: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl NotificationPreference {
    pub const fn channels(&self) -> Channels {
        Channels {
            in_app: self.in_app,
            mail: self.mail,
            push: self.push,
        }
    }
}

#[factory(NotificationPreference)]
pub struct NotificationPreferenceFactory;

impl NotificationPreferenceFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<NotificationPreference> {
        create!(NotificationPreference {
            user: User::factory(),
            category: NotificationCategory::Account,
            in_app: true,
            mail: true,
            push: false,
        })
    }

    pub fn channels(self, in_app: bool, mail: bool, push: bool) -> Self {
        self.state(move |preference, _| preference.in_app(in_app).mail(mail).push(push))
    }
}
