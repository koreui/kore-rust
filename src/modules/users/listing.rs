use laravel::db::Builder;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use utoipa::IntoParams;

use crate::core::access::Role;
use crate::models::User;

/// Filtros del listado, comunes a la página y a la API.
#[laravel::query]
#[derive(Serialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct UserFilters {
    /// Busca en el nombre y en el correo.
    pub search: Option<String>,
    pub role: Option<Role>,
}

/// Los superadministradores se gestionan por consola y no se listan.
pub fn listed(filters: &UserFilters) -> Builder<User> {
    let mut query = User::query().filter(User::role.ne(Role::Superadmin));

    if let Some(search) = &filters.search {
        query = query.filter(User::name.contains(search) | User::email.contains(search));
    }

    if let Some(role) = filters.role {
        query = query.filter(User::role.eq(role));
    }

    query
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum UserSort {
    Id,
    Name,
    CreatedAt,
}

#[laravel::query]
#[derive(Serialize)]
pub struct UserOrder {
    pub sort: Option<UserSort>,
    #[serde(default)]
    pub ascending: bool,
}

pub fn sorted(query: Builder<User>, order: &UserOrder) -> Builder<User> {
    let [ascending, descending] = match order.sort.unwrap_or(UserSort::CreatedAt) {
        UserSort::Id => [User::id.asc(), User::id.desc()],
        UserSort::Name => [User::name.asc(), User::name.desc()],
        UserSort::CreatedAt => [User::created_at.asc(), User::created_at.desc()],
    };

    query
        .order_by(if order.ascending { ascending } else { descending })
        .order_by(User::id.desc())
}
