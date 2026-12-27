use std::collections::BTreeMap;

use async_trait::async_trait;
use ferrum_audit::{Activity, AuditCauser as _, Causer};
use laravel::container::singleton;
use laravel::errors::Status;
use laravel::model::create;
use laravel::validation::{Field, Rule, RuleError, Rules, ValidationRule};
use laravel::{cache, db, lang};
use serde_json::{Map, Value, json};

use crate::config::settings::{EditableSetting, SettingKind, SettingsCatalog};
use crate::core::contracts::settings::Settings;
use crate::models::{Setting, User};

/// Todos los ajustes en una sola entrada: el layout los lee en cada petición.
const CACHE_KEY: &str = "settings";

#[derive(Debug, thiserror::Error, Status)]
#[error("El ajuste [{0}] no está declarado en src/config/settings.rs")]
#[status(404)]
pub struct UnknownSetting(String);

struct DatabaseSettings;

#[singleton(as = dyn Settings)]
async fn database_settings() -> laravel::Result<DatabaseSettings> {
    Ok(DatabaseSettings)
}

#[async_trait]
impl Settings for DatabaseSettings {
    async fn get(&self, key: &str) -> laravel::Result<Value> {
        let config = laravel::config();
        let setting = declared(config.section(), key)?;

        Ok(stored().await?.remove(key).unwrap_or_else(|| setting.default.clone()))
    }

    async fn set(&self, key: &str, value: Value, changed_by: u64) -> laravel::Result<()> {
        update(BTreeMap::from([(key.to_owned(), value)]), changed_by).await
    }

    async fn all(&self) -> laravel::Result<BTreeMap<String, Value>> {
        let mut stored = stored().await?;

        Ok(laravel::config()
            .section::<SettingsCatalog>()
            .editable
            .iter()
            .map(|setting| {
                let value = stored.remove(setting.key).unwrap_or_else(|| setting.default.clone());

                (setting.key.to_owned(), value)
            })
            .collect())
    }

    async fn forget(&self, key: &str, changed_by: u64) -> laravel::Result<()> {
        declared(laravel::config().section(), key)?;

        db::transaction(async |_| {
            Setting::query().filter(Setting::key.eq(key)).delete().await?;
            Activity::record(
                "settings",
                "settings.reset",
                Some(Causer::new(User::KIND, changed_by)),
                json!({ "keys": [key] }),
            )
            .await?;

            invalidate().await
        })
        .await
    }
}

/// Guarda todos los valores o ninguno.
pub async fn update(values: BTreeMap<String, Value>, changed_by: u64) -> laravel::Result<()> {
    let config = laravel::config();
    let mut accepted = Vec::with_capacity(values.len());

    for (key, value) in values {
        let setting = declared(config.section(), &key)?;
        accepted.push((setting, normalize(setting.kind, value)));
    }

    validate(&accepted).await?;

    db::transaction(async |_| {
        for (setting, value) in &accepted {
            Setting::update_or_create(
                Setting::key.eq(setting.key),
                create!(Setting {
                    value: Some(value.clone()),
                    changed_by,
                    ..
                }),
            )
            .await?;
        }

        // Las claves y no los valores: la auditoría la lee más gente que esta pantalla.
        let keys: Vec<_> = accepted.iter().map(|(setting, _)| setting.key).collect();
        Activity::record(
            "settings",
            "settings.updated",
            Some(Causer::new(User::KIND, changed_by)),
            json!({ "keys": keys }),
        )
        .await?;

        invalidate().await
    })
    .await
}

/// Las claves con fila propia, sin pasar por la caché.
pub async fn stored_values() -> laravel::Result<BTreeMap<String, Value>> {
    let settings = Setting::all().await?;

    Ok(settings
        .into_iter()
        .map(|setting| (setting.key, setting.value.unwrap_or_default()))
        .collect())
}

/// Dentro de una transacción no se usa la caché: publicaría valores que aún pueden revertirse.
async fn stored() -> laravel::Result<BTreeMap<String, Value>> {
    let ttl = laravel::config().section::<SettingsCatalog>().cache_ttl;

    if ttl.is_zero() || db::in_transaction()? {
        return stored_values().await;
    }

    cache::remember(CACHE_KEY, ttl, stored_values).await
}

/// Tras el commit: antes, una lectura simultánea volvería a guardar los valores viejos.
async fn invalidate() -> laravel::Result<()> {
    db::after_commit(async || {
        cache::forget(CACHE_KEY).await?;

        Ok(())
    })
    .await
}

fn declared<'a>(catalog: &'a SettingsCatalog, key: &str) -> Result<&'a EditableSetting, UnknownSetting> {
    catalog.find(key).ok_or_else(|| UnknownSetting(key.to_owned()))
}

fn normalize(kind: SettingKind, value: Value) -> Value {
    match (kind, value) {
        (_, Value::String(text)) if text.trim().is_empty() => Value::Null,
        (SettingKind::Int, Value::String(text)) => text.trim().parse::<i64>().map_or(Value::String(text), Value::from),
        (_, value) => value,
    }
}

async fn validate(values: &[(&EditableSetting, Value)]) -> laravel::Result<()> {
    let mut rules = Rules::new();
    let mut input = Map::new();

    for (setting, value) in values {
        let mut checks = match setting.kind {
            SettingKind::String => vec![Rule::string(), Rule::max_length(255)],
            SettingKind::Text => vec![Rule::string(), Rule::max_length(2000)],
            SettingKind::Email => vec![Rule::email(), Rule::max_length(255)],
            SettingKind::Bool => vec![Rule::custom(Boolean)],
            SettingKind::Int => vec![Rule::custom(Integer)],
        };

        if setting.required {
            checks.insert(0, Rule::required());
        } else if setting.kind != SettingKind::Bool {
            rules = rules.nullable(setting.key);
        }

        rules = rules
            .field(setting.key, checks)
            .label(setting.key, lang::get!(setting.label).to_lowercase());
        nest(&mut input, setting.key, value.clone());
    }

    Ok(rules.validate(&input).await?)
}

struct Boolean;

impl ValidationRule for Boolean {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_bool()) {
            Some(_) => Ok(()),
            None => Err(field.reject("The :attribute field must be true or false.")),
        }
    }
}

struct Integer;

impl ValidationRule for Integer {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_number()?.as_i64()) {
            Some(_) => Ok(()),
            None => Err(field.reject("The :attribute field must be an integer.")),
        }
    }
}

/// `organization.name` es un campo dentro de otro para el validador.
fn nest(input: &mut Map<String, Value>, key: &str, value: Value) {
    match key.split_once('.') {
        None => {
            input.insert(key.to_owned(), value);
        }
        Some((group, rest)) => {
            if let Value::Object(group) = input.entry(group).or_insert_with(|| json!({})) {
                nest(group, rest, value);
            }
        }
    }
}
