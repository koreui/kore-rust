use std::collections::HashMap;

use laravel::lang;
use laravel::model::create;
use serde::Serialize;

use super::input::UpdatePreference;
use crate::config::notifications::{Channels, default_channels};
use crate::config::toggles::toggles;
use crate::core::contracts::notifications::NotificationCategory;
use crate::models::{NotificationPreference, User};

/// Lo que cada persona recibe de una categoría, por id de usuario. Quien falta no eligió nada.
pub async fn chosen(users: &[User], category: NotificationCategory) -> laravel::Result<HashMap<u64, Channels>> {
    let preferences = NotificationPreference::query()
        .filter(NotificationPreference::user_id.is_in(users.iter().map(|user| user.id)))
        .filter(NotificationPreference::category.eq(category))
        .get()
        .await?;

    Ok(preferences
        .iter()
        .map(|preference| (preference.user_id, preference.channels()))
        .collect())
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct CategoryPreference {
    category: NotificationCategory,
    label: String,
    #[serde(flatten)]
    channels: Channels,
}

/// Todas las categorías, con sus valores por defecto ya aplicados.
pub async fn all(user: &User) -> laravel::Result<Vec<CategoryPreference>> {
    let preferences = NotificationPreference::query()
        .filter(NotificationPreference::user_id.eq(user.id))
        .get()
        .await?;

    Ok(NotificationCategory::ALL
        .iter()
        .map(|&category| CategoryPreference {
            category,
            label: lang::get!(category.label()),
            channels: preferences
                .iter()
                .find(|preference| preference.category == category)
                .map_or_else(|| default_channels(category), NotificationPreference::channels),
        })
        .collect())
}

pub async fn save(user: &User, input: UpdatePreference) -> laravel::Result<()> {
    NotificationPreference::update_or_create(
        NotificationPreference::user_id.eq(user.id) & NotificationPreference::category.eq(input.category),
        create!(NotificationPreference {
            in_app: input.in_app,
            mail: input.mail,
            push: input.push,
            ..
        }),
    )
    .await?;

    Ok(())
}

/// Sin inventario de dispositivos no hay a dónde mandar un push.
pub fn push_available() -> bool {
    toggles().devices
}
