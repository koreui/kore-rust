use laravel::crypt::Encrypted;
use laravel::model::model;
use laravel::time::Timestamp;

/// El código de acceso enviado por correo. Sólo vale en el navegador que lo pidió.
#[model]
pub struct OneTimePassword {
    pub id: u64,
    pub user_id: u64,
    #[serde(skip)]
    pub password: Encrypted<String>,
    pub ip_address: String,
    pub user_agent: Option<String>,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
