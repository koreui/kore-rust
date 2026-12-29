use laravel::config::Section;
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::prelude::*;
use serde_json::json;

use super::input::UpdateSettings;
use super::settings;
use crate::config::settings::SettingsCatalog;
use crate::core::contracts::settings::Settings;
use crate::core::toast;
use crate::models::{SettingPolicy, User};

pub async fn edit(
    actor: Authenticated<User>,
    catalog: Section<SettingsCatalog>,
    settings: Inject<dyn Settings>,
) -> laravel::Result<Page> {
    actor.authorize(SettingPolicy::view, ()).await?;

    let fields: Vec<_> = catalog
        .editable
        .iter()
        .map(|setting| {
            json!({
                "key": setting.key,
                "label": setting.label,
                "kind": setting.kind,
                "required": setting.required,
            })
        })
        .collect();

    Ok(inertia::render(
        "settings/Edit",
        props! { fields, values => settings.all().await? },
    ))
}

pub async fn update(actor: Authenticated<User>, Valid(input): Valid<UpdateSettings>) -> laravel::Result<Redirect> {
    settings::update(input.values, actor.id).await?;

    toast::success(lang::get!("Ajustes guardados correctamente."))?;

    Ok(redirect!(edit))
}

pub async fn destroy(
    actor: Authenticated<User>,
    Params(key): Params<String>,
    settings: Inject<dyn Settings>,
) -> laravel::Result<Redirect> {
    actor.authorize(SettingPolicy::update, ()).await?;

    settings.forget(&key, actor.id).await?;

    toast::success(lang::get!("El ajuste volvió a su valor por defecto."))?;

    Ok(redirect!(edit))
}
