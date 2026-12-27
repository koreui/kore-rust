use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use utoipa::ToSchema;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum, TS, ToSchema)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum AccountStatus {
    Pending,
    #[default]
    Active,
    Suspended,
}

impl AccountStatus {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Pending => "Pendiente de activación",
            Self::Active => "Activa",
            Self::Suspended => "Suspendida",
        }
    }

    pub const fn can_operate(self) -> bool {
        matches!(self, Self::Active)
    }
}
