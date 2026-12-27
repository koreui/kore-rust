use laravel::db::Json;
use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use webauthn_rs::prelude::Passkey as Credential;

/// Una llave WebAuthn registrada por un usuario. Sólo guarda la clave pública.
#[model]
pub struct Passkey {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    #[serde(skip)]
    pub credential_id: String,
    #[serde(skip)]
    pub credential: Json<Credential>,
    /// El modelo de autenticador, según el navegador. Sólo sirve para ponerle nombre.
    #[serde(skip)]
    pub aaguid: Option<Uuid>,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
