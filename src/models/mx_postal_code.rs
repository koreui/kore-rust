use laravel::model::{BelongsTo, model};

use super::MxState;

/// Un asentamiento del catálogo de SEPOMEX.
#[model(table = "mx_postal_codes")]
pub struct MxPostalCode {
    pub id: u64,
    pub postal_code: String,
    pub settlement: String,
    pub settlement_type: String,
    pub municipality: String,
    pub city: Option<String>,
    pub state_code: String,
    #[belongs_to(foreign_key = "state_code", owner_key = "code")]
    pub state: BelongsTo<MxState>,
}
