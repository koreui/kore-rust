use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::prelude::*;
use serde_json::json;

use super::input::{StoreUser, UpdateUser};
use super::listing::{UserFilters, listed, sorted};
use super::{actions, avatar, status};
use crate::core::access::{permission_groups, role_choices};
use crate::core::tables::TableQuery;
use crate::core::toast;
use crate::models::{User, UserPolicy};

pub async fn index(
    actor: Authenticated<User>,
    Query(table): Query<TableQuery>,
    Query(filters): Query<UserFilters>,
) -> laravel::Result<Page> {
    actor.authorize(UserPolicy::view_any, ()).await?;

    let filters = UserFilters {
        search: table.q.clone(),
        ..filters
    };
    let users = sorted(listed(&filters), &table)
        .paginate(table.rows())
        .await?
        .with_query_string();
    let avatars = avatar::urls(users.items()).await?;
    let mut rows = Vec::with_capacity(users.items().len());

    for user in users.items() {
        rows.push(json!({
            "id": user.id,
            "name": user.name,
            "email": user.email,
            "role": user.role,
            "role_label": user.role.label(),
            "created_at": user.created_at,
            "avatar": avatars.get(&user.id),
            "can": {
                "update": actor.can(UserPolicy::update, user).await?,
                "delete": actor.can(UserPolicy::delete, user).await?,
            },
        }));
    }

    let mut rows = rows.into_iter();
    let users = users.map(|_| rows.next());

    Ok(inertia::render(
        "users/Index",
        props! {
            users,
            roles => role_choices(),
        },
    ))
}

pub async fn create(actor: Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(UserPolicy::create, ()).await?;

    Ok(inertia::render(
        "users/Form",
        props! {
            user => None::<User>,
            status => None::<status::Panel>,
            avatar => None::<avatar::CurrentAvatar>,
            roles => role_choices(),
            permissions => permission_groups(),
        },
    ))
}

pub async fn store(actor: Authenticated<User>, Valid(input): Valid<StoreUser>) -> laravel::Result<Redirect> {
    actions::create(&actor, input).await?;

    toast::success(lang::get!("Usuario creado."))?;

    Ok(redirect!(index))
}

pub async fn edit(actor: Authenticated<User>, user: User) -> laravel::Result<Page> {
    actor.authorize(UserPolicy::update, &user).await?;

    let avatar = avatar::current(&user).await?;
    let status = status::panel(&actor, &user);

    Ok(inertia::render(
        "users/Form",
        props! {
            user,
            status,
            avatar,
            roles => role_choices(),
            permissions => permission_groups(),
        },
    ))
}

pub async fn update(
    actor: Authenticated<User>,
    user: User,
    Valid(input): Valid<UpdateUser>,
) -> laravel::Result<Redirect> {
    actions::update(&actor, user, input).await?;

    toast::success(lang::get!("Usuario actualizado."))?;

    Ok(redirect!(index))
}

pub async fn destroy(actor: Authenticated<User>, user: User) -> laravel::Result<Redirect> {
    actor.authorize(UserPolicy::delete, &user).await?;

    actions::delete(user).await?;

    toast::success(lang::get!("Usuario eliminado."))?;

    Ok(redirect!(index))
}
