use laravel::model::{create, model};
use laravel::time::Timestamp;
use serde_json::Value;

/// Una línea de la auditoría: quién hizo qué y sobre qué.
#[model(table = "activity_log")]
pub struct Activity {
    pub id: u64,
    pub log_name: Option<String>,
    pub description: String,
    pub subject_type: Option<String>,
    pub subject_id: Option<u64>,
    pub event: Option<String>,
    pub causer_type: Option<String>,
    pub causer_id: Option<u64>,
    pub attribute_changes: Option<Value>,
    pub properties: Option<Value>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Activity {
    pub async fn record(log_name: &str, description: &str, user_id: u64, properties: Value) -> laravel::Result<Self> {
        create!(Self {
            log_name,
            description,
            causer_type: "User",
            causer_id: user_id,
            properties,
        })
        .await
    }
}
