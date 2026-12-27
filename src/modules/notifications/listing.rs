use laravel::db::Builder;
use serde::Serialize;

use crate::core::contracts::notifications::NotificationCategory;
use crate::models::{Notification, User};

/// Filtros de la bandeja, comunes a la página y a la API.
#[laravel::query]
#[derive(Serialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct InboxFilters {
    pub category: Option<NotificationCategory>,
    #[default]
    pub unread: bool,
}

pub fn inbox(user: &User, filters: &InboxFilters) -> Builder<Notification> {
    let mut query = Notification::query().filter(Notification::user_id.eq(user.id));

    if filters.unread {
        query = query.filter(Notification::read_at.is_null());
    }

    if let Some(category) = filters.category {
        query = query.filter(Notification::category.eq(category));
    }

    query
        .order_by(Notification::created_at.desc())
        .order_by(Notification::id.desc())
}
