use std::collections::BTreeSet;

use laravel::http::{Created, NoContent};
use laravel::prelude::*;
use serde::Serialize;
use utoipa::{OpenApi, ToSchema};

use super::actions;
use super::input::{StoreUser, UpdateUser};
use super::listing::{UserFilters, listed};
use crate::core::access::{Permission, Role};
use crate::core::api::{Data, PerPage, cursor_page, iso8601};
use crate::models::{User, UserPolicy};

#[derive(OpenApi)]
#[openapi(paths(index, store, show, update, destroy))]
pub struct ApiDocs;

/// Lista blanca: una columna nueva del modelo no se publica sola.
#[derive(Serialize, ToSchema)]
pub struct UserResource {
    id: u64,
    name: String,
    email: String,
    roles: [Role; 1],
    /// Los efectivos: los del rol más los directos.
    permissions: BTreeSet<Permission>,
    created_at: String,
}

impl From<User> for UserResource {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            roles: [user.role],
            permissions: user.effective_permissions(),
            created_at: iso8601(user.created_at),
            name: user.name,
            email: user.email,
        }
    }
}

/// Lista los usuarios, sin los superadministradores.
#[utoipa::path(get, path = "/users", tag = "Usuarios",
    params(UserFilters, PerPage, ("cursor" = Option<String>, Query, description = "El `next_cursor` de la página anterior")),
    responses((status = 200, description = "Una página", body = Data<Vec<UserResource>>)))]
pub async fn index(
    actor: Authenticated<User>,
    Query(filters): Query<UserFilters>,
    Query(per_page): Query<PerPage>,
) -> laravel::Result<Json<Data<Vec<UserResource>>>> {
    actor.authorize(UserPolicy::view_any, ()).await?;

    let users = listed(&filters).order_by(User::id.desc());

    Ok(Json(cursor_page(users, &per_page, UserResource::from).await?))
}

#[utoipa::path(get, path = "/users/{user}", tag = "Usuarios", params(("user" = u64, Path)),
    responses((status = 200, description = "El usuario", body = Data<UserResource>)))]
pub async fn show(actor: Authenticated<User>, user: User) -> laravel::Result<Json<Data<UserResource>>> {
    actor.authorize(UserPolicy::view, &user).await?;

    Ok(Json(Data::new(user.into())))
}

#[utoipa::path(post, path = "/users", tag = "Usuarios", request_body = StoreUser,
    responses((status = 201, description = "Creado", body = Data<UserResource>)))]
pub async fn store(
    actor: Authenticated<User>,
    Valid(input): Valid<StoreUser>,
) -> laravel::Result<Created<Data<UserResource>>> {
    let user = actions::create(&actor, input).await?;

    Ok(Created(Data::new(user.into())))
}

#[utoipa::path(method(put, patch), path = "/users/{user}", tag = "Usuarios", params(("user" = u64, Path)), request_body = UpdateUser,
    responses((status = 200, description = "Actualizado", body = Data<UserResource>)))]
pub async fn update(
    actor: Authenticated<User>,
    user: User,
    Valid(input): Valid<UpdateUser>,
) -> laravel::Result<Json<Data<UserResource>>> {
    let user = actions::update(&actor, user, input).await?;

    Ok(Json(Data::new(user.into())))
}

#[utoipa::path(delete, path = "/users/{user}", tag = "Usuarios", params(("user" = u64, Path)),
    responses((status = 204, description = "Eliminado")))]
pub async fn destroy(actor: Authenticated<User>, user: User) -> laravel::Result<NoContent> {
    actor.authorize(UserPolicy::delete, &user).await?;

    actions::delete(user).await?;

    Ok(NoContent)
}
