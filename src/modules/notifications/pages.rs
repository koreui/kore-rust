use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::prelude::*;

use super::input::UpdatePreferences;
use super::listing::{InboxFilters, inbox};
use super::{actions, preferences};
use crate::core::access::Choice;
use crate::core::contracts::notifications::NotificationCategory;
use crate::core::inbox::{Bell, Notice};
use crate::core::toast;
use crate::models::{Notification, NotificationPolicy, User};

pub async fn index(user: Authenticated<User>, Query(filters): Query<InboxFilters>) -> laravel::Result<Page> {
    let notifications = inbox(&user, &filters)
        .paginate(15)
        .await?
        .with_query_string()
        .map(Notice::from);
    let categories: Vec<_> = NotificationCategory::ALL
        .iter()
        .map(|&category| Choice {
            value: category,
            label: category.label(),
        })
        .collect();

    Ok(inertia::render(
        "notifications/Index",
        props! { notifications, filters, categories },
    ))
}

/// Lo que la campana vuelve a pedir cada `NOTIFICATIONS_BELL_POLL_SECONDS`.
pub async fn bell(user: Authenticated<User>) -> laravel::Result<Json<Bell>> {
    Ok(Json(Bell::of(&user).await?))
}

pub async fn read(user: Authenticated<User>, notification: Notification) -> laravel::Result<Redirect> {
    user.authorize(NotificationPolicy::update, &notification).await?;

    actions::mark_read(notification).await?;

    Ok(Redirect::back())
}

pub async fn read_all(user: Authenticated<User>) -> laravel::Result<Redirect> {
    actions::mark_all_read(&user).await?;

    toast::success(lang::get!("Marcamos tus notificaciones como leídas."))?;

    Ok(Redirect::back())
}

pub async fn preferences(user: Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "notifications/Preferences",
        props! {
            preferences => preferences::all(&user).await?,
            push_available => preferences::push_available(),
        },
    ))
}

pub async fn update_preferences(
    user: Authenticated<User>,
    Valid(input): Valid<UpdatePreferences>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        for preference in input.preferences {
            preferences::save(&user, preference).await?;
        }

        Ok(())
    })
    .await?;

    toast::success(lang::get!("Guardamos tus preferencias."))?;

    Ok(Redirect::back())
}
