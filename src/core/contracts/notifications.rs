use async_trait::async_trait;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use utoipa::ToSchema;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Enum, TS, ToSchema)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum NotificationCategory {
    System,
    Account,
    Activity,
}

impl NotificationCategory {
    pub const ALL: &[Self] = &[Self::System, Self::Account, Self::Activity];

    pub const fn label(self) -> &'static str {
        match self {
            Self::System => "Sistema",
            Self::Account => "Cuenta",
            Self::Activity => "Actividad",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NotificationPayload {
    pub title: String,
    pub body: String,
    pub category: NotificationCategory,
    pub url: Option<String>,
    pub data: serde_json::Value,
    pub mail: bool,
    pub push: bool,
}

impl NotificationPayload {
    pub fn new(title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            body: body.into(),
            category: NotificationCategory::System,
            url: None,
            data: serde_json::json!({}),
            mail: true,
            push: true,
        }
    }
}

#[async_trait]
pub trait Notifier: Send + Sync {
    async fn notify(&self, user_id: u64, payload: NotificationPayload) -> laravel::Result<()>;
    async fn notify_many(&self, user_ids: &[u64], payload: NotificationPayload) -> laravel::Result<()>;
}
