use laravel::auth::{Access, policy};
use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::{self, Uuid};
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::User;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Platform {
    Ios,
    Android,
    Web,
    Cli,
}

impl Platform {
    pub const ALL: [Self; 4] = [Self::Ios, Self::Android, Self::Web, Self::Cli];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Ios => "ios",
            Self::Android => "android",
            Self::Web => "web",
            Self::Cli => "cli",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Ios => "iOS",
            Self::Android => "Android",
            Self::Web => "Web",
            Self::Cli => "CLI",
        }
    }
}

/// Un cliente de la API: una app, un navegador o un CLI. Uno por usuario y aparato.
#[model(route_key = "uuid")]
pub struct Device {
    #[serde(skip)]
    pub id: u64,
    pub uuid: Uuid,
    #[serde(skip)]
    pub user_id: u64,
    /// Lo elige el cliente.
    #[serde(skip)]
    pub device_id: String,
    pub name: Option<String>,
    pub platform: Option<Platform>,
    pub app_version: Option<String>,
    /// Quien lo tiene puede mandar avisos a ese teléfono: no sale por la API ni por el log.
    #[serde(skip)]
    pub push_token: Option<String>,
    /// El último token que usó; puede que ya no exista.
    #[serde(skip)]
    pub access_token_id: Option<u64>,
    pub last_seen_at: Option<Timestamp>,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl Device {
    pub fn is_active() -> Condition {
        Self::revoked_at.is_null()
    }
}

pub struct DevicePolicy;

#[policy]
impl DevicePolicy {
    /// Un 403 confirmaría que ese dispositivo existe.
    pub fn delete(user: &User, device: &Device) -> Access {
        if device.user_id == user.id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

#[factory(Device)]
pub struct DeviceFactory;

impl DeviceFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Device> {
        create!(Device {
            uuid: str::uuid(),
            user: User::factory(),
            device_id: str::uuid().to_string(),
            name: fake.name(),
            platform: Platform::Ios,
            app_version: "1.0.0",
            last_seen_at: laravel::now(),
        })
    }

    pub fn revoked(self, days_ago: i64) -> Self {
        self.state(move |device, _| device.revoked_at(laravel::now() - (days_ago * 24).hours()))
    }

    pub fn last_seen(self, days_ago: i64) -> Self {
        self.state(move |device, _| device.last_seen_at(laravel::now() - (days_ago * 24).hours()))
    }
}
