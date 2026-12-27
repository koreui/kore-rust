use laravel::cache;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::config::mx::Mx;
use crate::models::MxPostalCode;

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct PostalCode {
    pub postal_code: String,
    pub state: State,
    pub municipality: String,
    pub city: Option<String>,
    pub settlements: Vec<Settlement>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct State {
    pub code: String,
    pub name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct Settlement {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
}

/// No rellena con ceros: `1000` es un dato mal copiado, no un código al que le falte uno.
pub fn is_well_formed(code: &str) -> bool {
    code.len() == 5 && code.bytes().all(|byte| byte.is_ascii_digit())
}

/// También guarda en caché los códigos que no existen, para que probar inventados no llegue a la base.
pub async fn lookup(code: &str) -> laravel::Result<Option<PostalCode>> {
    let config = laravel::config();
    let mx = config.section::<Mx>();
    let store = cache::store(mx.cache_store.as_deref().unwrap_or(&config.cache.default))?;

    store
        .remember(&format!("mx:postal-code:{code}"), mx.cache_ttl, async || {
            find(code).await
        })
        .await
}

async fn find(code: &str) -> laravel::Result<Option<PostalCode>> {
    let rows = MxPostalCode::query()
        .with(MxPostalCode::state)
        .filter(MxPostalCode::postal_code.eq(code))
        .order_by(MxPostalCode::settlement.asc())
        .get()
        .await?;

    let Some(first) = rows.first() else {
        return Ok(None);
    };

    Ok(Some(PostalCode {
        postal_code: first.postal_code.clone(),
        state: State {
            code: first.state_code.clone(),
            name: first.state.name.clone(),
        },
        municipality: first.municipality.clone(),
        city: first.city.clone(),
        settlements: rows
            .iter()
            .map(|row| Settlement {
                name: row.settlement.clone(),
                kind: row.settlement_type.clone(),
            })
            .collect(),
    }))
}
