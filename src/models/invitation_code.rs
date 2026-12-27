use laravel::auth::policy;
use laravel::lang;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str;
use laravel::time::{Timestamp, ToSpan};

use super::User;
use crate::core::access::{Permission, Role};

/// Un código con el que alguien puede registrarse mientras `AUTH_INVITATIONS` esté encendido.
///
/// No se edita ni tiene un «activo»: revocarlo es adelantar su caducidad.
#[model]
pub struct InvitationCode {
    pub id: u64,
    pub code: String,
    pub role: Role,
    /// Sin valor, sin límite de registros.
    pub max_uses: Option<i32>,
    #[default]
    pub uses: i32,
    pub expires_at: Option<Timestamp>,
    pub created_by: Option<u64>,
    pub note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "created_by")]
    pub creator: BelongsTo<Option<User>>,
}

impl InvitationCode {
    const GENERATED_LENGTH: usize = 8;

    pub fn generate() -> String {
        str::random(Self::GENERATED_LENGTH).to_uppercase()
    }

    /// Quien lo teclea no debe fallar por mayúsculas ni por los espacios que se cuelan al pegarlo.
    pub fn normalize(code: &str) -> String {
        code.split_whitespace().collect::<String>().to_uppercase()
    }

    pub fn is_expired(&self) -> bool {
        self.expires_at
            .is_some_and(|expires_at| expires_at <= laravel::now().timestamp())
    }

    pub fn is_exhausted(&self) -> bool {
        self.max_uses.is_some_and(|max_uses| self.uses >= max_uses)
    }

    pub fn is_usable(&self) -> bool {
        !self.is_expired() && !self.is_exhausted()
    }

    /// Por qué no admite más registros, si es el caso.
    pub fn unavailable_reason(&self) -> Option<String> {
        if self.is_expired() {
            Some(lang::get!("Este código de invitación ya caducó."))
        } else if self.is_exhausted() {
            Some(lang::get!(
                "Este código de invitación ya alcanzó su límite de registros."
            ))
        } else {
            None
        }
    }
}

pub struct InvitationCodePolicy;

/// Repartir y revocar son la misma decisión: un solo permiso.
#[policy]
impl InvitationCodePolicy {
    pub fn view_any(user: &User) -> bool {
        user.has_permission(Permission::InvitationsManage)
    }

    pub fn create(user: &User) -> bool {
        user.has_permission(Permission::InvitationsManage)
    }

    pub fn delete(user: &User, _invitation: &InvitationCode) -> bool {
        user.has_permission(Permission::InvitationsManage)
    }
}

#[factory(InvitationCode)]
pub struct InvitationCodeFactory;

impl InvitationCodeFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<InvitationCode> {
        create!(InvitationCode {
            code: InvitationCode::generate(),
            role: Role::User,
        })
    }

    pub fn role(self, role: Role) -> Self {
        self.state(move |invitation, _| invitation.role(role))
    }

    pub fn code(self, code: &'static str) -> Self {
        self.state(move |invitation, _| invitation.code(code))
    }

    pub fn max_uses(self, max_uses: i32) -> Self {
        self.state(move |invitation, _| invitation.max_uses(max_uses))
    }

    pub fn expired_days_ago(self, days: i64) -> Self {
        self.state(move |invitation, _| invitation.expires_at(laravel::now() - (days * 24).hours()))
    }

    pub fn exhausted(self) -> Self {
        self.state(|invitation, _| invitation.max_uses(3).uses(3))
    }
}
