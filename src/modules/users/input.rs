use laravel::hash::Password;
use utoipa::ToSchema;

use crate::core::access::{Permission, Role};
use crate::models::{User, UserPolicy};

#[laravel::input]
#[derive(ToSchema)]
#[validate(authorize(UserPolicy::create))]
pub struct StoreUser {
    #[validate(required, max_length(255), label = "nombre")]
    pub name: String,
    #[transform(lowercase)]
    #[validate(
        bail,
        required,
        email,
        max_length(255),
        unique(User::email),
        label = "correo electrónico"
    )]
    pub email: String,
    /// Va acompañada de `password_confirmation`.
    #[validate(required, password, confirmed, label = "contraseña")]
    #[schema(value_type = String)]
    pub password: Password,
    #[validate(one_of([Role::Admin, Role::User]), label = "rol")]
    pub role: Role,
    #[serde(default)]
    pub permissions: Vec<Permission>,
}

#[laravel::input]
#[derive(ToSchema)]
#[validate(authorize(UserPolicy::update, route))]
pub struct UpdateUser {
    #[validate(required, max_length(255), label = "nombre")]
    pub name: String,
    #[transform(lowercase)]
    #[validate(
        bail,
        required,
        email,
        max_length(255),
        unique(User::email, ignore = route),
        label = "correo electrónico"
    )]
    pub email: String,
    /// Vacía conserva la actual.
    #[validate(password, confirmed, label = "contraseña")]
    #[schema(value_type = Option<String>)]
    pub password: Option<Password>,
    #[validate(one_of([Role::Admin, Role::User]), label = "rol")]
    pub role: Role,
    #[serde(default)]
    pub permissions: Vec<Permission>,
}
