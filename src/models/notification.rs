use laravel::auth::{Access, policy};
use laravel::db::Builder;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::{Timestamp, ToSpan};
use serde_json::{Value, json};

use super::User;
use crate::core::contracts::notifications::NotificationCategory;

/// Un aviso en la bandeja de alguien.
#[model]
pub struct Notification {
    pub id: Uuid,
    #[serde(skip)]
    pub user_id: u64,
    pub category: NotificationCategory,
    pub title: String,
    pub body: String,
    pub url: Option<String>,
    pub data: Value,
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl Notification {
    pub fn unread_of(user: &User) -> Builder<Self> {
        Self::query()
            .filter(Self::user_id.eq(user.id))
            .filter(Self::read_at.is_null())
    }
}

pub struct NotificationPolicy;

#[policy]
impl NotificationPolicy {
    /// Un 403 confirmaría que ese aviso existe.
    pub fn update(user: &User, notification: &Notification) -> Access {
        if notification.user_id == user.id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

#[factory(Notification)]
pub struct NotificationFactory;

impl NotificationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Notification> {
        create!(Notification {
            user: User::factory(),
            category: NotificationCategory::System,
            title: fake.sentence(),
            body: "Cuerpo del aviso.",
            data: json!({}),
        })
    }

    pub fn category(self, category: NotificationCategory) -> Self {
        self.state(move |notification, _| notification.category(category))
    }

    pub fn titled(self, title: &str) -> Self {
        let title = title.to_owned();

        self.state(move |notification, _| notification.title(title.clone()))
    }

    pub fn read(self, days_ago: i64) -> Self {
        self.state(move |notification, _| notification.read_at(laravel::now() - (days_ago * 24).hours()))
    }
}
