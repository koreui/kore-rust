use std::collections::BTreeSet;

use ferrum_audit::AuditCauser;
use ferrum_files::FileOwner;
use laravel::auth::social::Provider;
use laravel::auth::{Access, Authenticatable, MustVerifyEmail, RememberToken, TwoFactorCredentials, policy};
use laravel::crypt::Encrypted;
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use utoipa::ToSchema;

use crate::core::access::{Permission, PermissionSet, Role};
use crate::core::account::AccountStatus;

#[model]
#[derive(Authenticatable, MustVerifyEmail, ToSchema)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[serde(skip)]
    pub two_factor: Option<Encrypted<TwoFactorCredentials>>,
    #[default]
    pub account_status: AccountStatus,
    pub activated_at: Option<Timestamp>,
    /// La cuenta de Google o GitHub con la que entra, si la hay.
    #[serde(skip)]
    pub provider: Option<Provider>,
    #[serde(skip)]
    pub provider_id: Option<String>,
    pub role: Role,
    /// Permisos directos, que se suman a los del rol.
    #[default]
    pub permissions: PermissionSet,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    /// Con qué nombre guarda `ferrum-files` a quién pertenece un archivo.
    pub const FILE_OWNER: &str = "user";

    pub const fn file_owner(&self) -> FileOwner {
        FileOwner::new(Self::FILE_OWNER, self.id)
    }

    pub fn effective_permissions(&self) -> BTreeSet<Permission> {
        self.role
            .permissions()
            .iter()
            .copied()
            .chain(self.permissions.iter())
            .collect()
    }

    pub fn has_permission(&self, permission: Permission) -> bool {
        self.role.permissions().contains(&permission) || self.permissions.contains(permission)
    }

    /// Si tiene, como mínimo, todos los permisos de la otra cuenta.
    pub fn outranks_or_equals(&self, other: &Self) -> bool {
        if other.role == Role::Superadmin {
            return self.role == Role::Superadmin;
        }

        self.can_grant(other.role, other.permissions.iter())
    }

    /// Nadie concede un rol ni un permiso que no tiene.
    pub fn can_grant(&self, role: Role, permissions: impl IntoIterator<Item = Permission>) -> bool {
        role.permissions()
            .iter()
            .copied()
            .chain(permissions)
            .all(|permission| self.has_permission(permission))
    }
}

impl AuditCauser for User {
    const KIND: &'static str = "User";

    fn causer_id(&self) -> u64 {
        self.id
    }
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Self::new(&user.email).with_name(&user.name)
    }
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub fn view_any(user: &User) -> bool {
        user.has_permission(Permission::UsersView)
    }

    pub fn view(user: &User, target: &User) -> Access {
        if target.role == Role::Superadmin && user.role != Role::Superadmin {
            return Access::deny_as_not_found();
        }

        user.has_permission(Permission::UsersView).into()
    }

    pub fn create(user: &User) -> bool {
        user.has_permission(Permission::UsersCreate)
    }

    pub fn update(user: &User, target: &User) -> bool {
        user.has_permission(Permission::UsersEdit) && user.outranks_or_equals(target)
    }

    pub fn delete(user: &User, target: &User) -> bool {
        user.id != target.id
            && target.role != Role::Superadmin
            && user.has_permission(Permission::UsersDelete)
            && user.outranks_or_equals(target)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
            role: Role::User,
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    pub fn status(self, status: AccountStatus) -> Self {
        self.state(move |user, _| user.account_status(status))
    }

    pub fn role(self, role: Role) -> Self {
        self.state(move |user, _| user.role(role))
    }

    pub fn allowed(self, permissions: impl IntoIterator<Item = Permission>) -> Self {
        let permissions = PermissionSet::from_iter(permissions);

        self.state(move |user, _| user.permissions(permissions.clone()))
    }
}
