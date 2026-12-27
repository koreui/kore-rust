use laravel::db::Builder;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::session::Session;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use laravel::{db, event, lang};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::events::AccountActivated;
use super::registration::Register;
use crate::core::access::{Role, role_choices};
use crate::core::account::AccountStatus;
use crate::core::tables::PageSize;
use crate::models::{InvitationCode, InvitationCodePolicy, User};

/// El código recién creado, para enseñarlo una vez tras guardar.
const CREATED: &str = "invitations.created";

#[laravel::input]
#[validate(authorize(InvitationCodePolicy::create))]
pub struct StoreInvitation {
    #[validate(one_of([Role::Admin, Role::User]), label = "rol")]
    role: Role,
    #[validate(between(1, 10000), label = "límite de registros")]
    max_uses: Option<i32>,
    #[validate(label = "fecha de caducidad")]
    expires_at: Option<Timestamp>,
    #[validate(max_length(255), label = "nota")]
    note: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Availability {
    Available,
    Closed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum InvitationSort {
    Code,
    Role,
    Uses,
    ExpiresAt,
    CreatedAt,
}

#[laravel::query]
#[derive(Serialize)]
pub struct InvitationFilters {
    search: Option<String>,
    state: Option<Availability>,
    sort: Option<InvitationSort>,
    #[serde(default)]
    ascending: bool,
}

pub async fn index(
    actor: Authenticated<User>,
    Query(filters): Query<InvitationFilters>,
    Query(page): Query<PageSize>,
) -> laravel::Result<Page> {
    actor.authorize(InvitationCodePolicy::view_any, ()).await?;

    let invitations = listed(&filters)
        .paginate(page.rows())
        .await?
        .with_query_string()
        .map(|invitation| {
            json!({
                "id": invitation.id,
                "code": invitation.code,
                "role": invitation.role.label(),
                "note": invitation.note,
                "uses": invitation.uses,
                "max_uses": invitation.max_uses,
                "expires_at": invitation.expires_at,
                "expired": invitation.is_expired(),
                "exhausted": invitation.is_exhausted(),
                "created_at": invitation.created_at,
            })
        });

    Ok(inertia::render("invitations/Index", props! { invitations, filters }))
}

pub async fn create(actor: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    actor.authorize(InvitationCodePolicy::create, ()).await?;

    Ok(inertia::render(
        "invitations/Create",
        props! {
            roles => role_choices(),
            created => session.get::<String>(CREATED),
        },
    ))
}

/// Vuelve al formulario, no al listado: es donde se copia el código.
pub async fn store(
    actor: Authenticated<User>,
    session: Session,
    Valid(input): Valid<StoreInvitation>,
) -> laravel::Result<Redirect> {
    if !actor.can_grant(input.role, []) {
        invalid!(role => lang::get!(
            "No puedes repartir el rol «:role»: concede permisos que tú no tienes.",
            role = input.role.label(),
        ));
    }

    if input
        .expires_at
        .is_some_and(|expires_at| expires_at <= laravel::now().timestamp())
    {
        invalid!(expires_at => lang::get!("La fecha de caducidad tiene que ser futura."));
    }

    let invitation = create!(InvitationCode {
        code: free_code().await?,
        role: input.role,
        max_uses: input.max_uses,
        expires_at: input.expires_at,
        created_by: actor.id,
        note: input.note,
    })
    .await?;

    session.flash(CREATED, invitation.code);
    inertia::flash("toast", lang::get!("Código de invitación creado."))?;

    Ok(redirect!(self::create))
}

/// Revoca. Quien ya se registró con el código conserva su cuenta.
pub async fn destroy(actor: Authenticated<User>, mut invitation: InvitationCode) -> laravel::Result<Redirect> {
    actor.authorize(InvitationCodePolicy::delete, &invitation).await?;

    if !invitation.is_expired() {
        update!(invitation {
            expires_at: laravel::now()
        })
        .await?;
    }

    inertia::flash("toast", lang::get!("El código ya no acepta registros."))?;

    Ok(Redirect::back())
}

/// Crea la cuenta que da derecho el código y le suma un uso, con la fila bloqueada: dos registros
/// a la vez no pasan del límite.
pub async fn redeem(form: Register) -> laravel::Result<User> {
    db::transaction(async |_| {
        let code = InvitationCode::normalize(form.invitation_code.as_deref().unwrap_or_default());

        if code.is_empty() {
            invalid!(invitation_code => lang::get!("Necesitas un código de invitación para crear una cuenta."));
        }

        let Some(mut invitation) = InvitationCode::query()
            .filter(InvitationCode::code.eq(&code))
            .lock_for_update()
            .first()
            .await?
        else {
            invalid!(invitation_code => lang::get!("El código de invitación no es válido."));
        };

        if let Some(reason) = invitation.unavailable_reason() {
            invalid!(invitation_code => reason);
        }

        if !Role::ASSIGNABLE.contains(&invitation.role) {
            invalid!(invitation_code => lang::get!("El rol de este código no se puede asignar. Pide uno nuevo."));
        }

        let user = create!(User {
            name: &form.name,
            email: &form.email,
            password: form.password.clone(),
            account_status: AccountStatus::Active,
            activated_at: laravel::now(),
            role: invitation.role,
        })
        .await?;

        update!(invitation { uses += 1 }).await?;

        event::dispatch(AccountActivated {
            user: user.clone(),
            activated_by: None,
        })
        .await?;

        Ok(user)
    })
    .await
}

fn listed(filters: &InvitationFilters) -> Builder<InvitationCode> {
    let mut query = InvitationCode::query();

    if let Some(search) = &filters.search {
        query = query.filter(InvitationCode::code.contains(search) | InvitationCode::note.contains(search));
    }

    let expired = InvitationCode::expires_at.is_not_null() & InvitationCode::expires_at.le(laravel::now());
    let exhausted = InvitationCode::max_uses.is_not_null() & InvitationCode::uses.ge(InvitationCode::max_uses);

    query = match filters.state {
        Some(Availability::Available) => query.filter(!(expired | exhausted)),
        Some(Availability::Closed) => query.filter(expired | exhausted),
        None => query,
    };

    let [ascending, descending] = match filters.sort.unwrap_or(InvitationSort::CreatedAt) {
        InvitationSort::Code => [InvitationCode::code.asc(), InvitationCode::code.desc()],
        InvitationSort::Role => [InvitationCode::role.asc(), InvitationCode::role.desc()],
        InvitationSort::Uses => [InvitationCode::uses.asc(), InvitationCode::uses.desc()],
        InvitationSort::ExpiresAt => [InvitationCode::expires_at.asc(), InvitationCode::expires_at.desc()],
        InvitationSort::CreatedAt => [InvitationCode::created_at.asc(), InvitationCode::created_at.desc()],
    };

    query
        .order_by(if filters.ascending { ascending } else { descending })
        .order_by(InvitationCode::id.desc())
}

async fn free_code() -> laravel::Result<String> {
    loop {
        let code = InvitationCode::generate();

        if !InvitationCode::query()
            .filter(InvitationCode::code.eq(&code))
            .exists()
            .await?
        {
            return Ok(code);
        }
    }
}
