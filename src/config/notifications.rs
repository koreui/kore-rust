use laravel::config::Section;
use serde::Serialize;

use crate::core::contracts::notifications::NotificationCategory;

/// Parámetros del módulo Notifications. Quien lo enciende es `NOTIFICATIONS_ENABLED` (`toggles.rs`).
#[derive(Debug, Clone, Section)]
pub struct Notifications {
    /// Días que se conserva un aviso desde que se leyó. Los no leídos no caducan.
    #[env("NOTIFICATIONS_PRUNE_DAYS", default = 90)]
    pub prune_days: u32,
    /// Cada cuántos segundos se refresca la campana; `0` lo apaga. Es una consulta por pestaña abierta.
    #[env("NOTIFICATIONS_BELL_POLL_SECONDS", default = 30)]
    pub bell_poll_seconds: u32,
}

/// Por dónde recibe alguien los avisos de una categoría.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct Channels {
    /// Apagado, el aviso ni se guarda.
    pub in_app: bool,
    pub mail: bool,
    pub push: bool,
}

/// Lo que recibe quien no ha tocado sus preferencias. El push va apagado porque el canal sólo
/// escribe en el log hasta que se conecte un proveedor.
pub const fn default_channels(category: NotificationCategory) -> Channels {
    let mail = match category {
        NotificationCategory::System | NotificationCategory::Account => true,
        NotificationCategory::Activity => false,
    };

    Channels {
        in_app: true,
        mail,
        push: false,
    }
}
