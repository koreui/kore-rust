use laravel::lang;
use laravel::prelude::*;
use serde::Serialize;

use super::actions;
use crate::config::toggles::toggles;
use crate::core::account::AccountStatus;
use crate::core::errors::Conflict;
use crate::core::toast;
use crate::models::{User, UserPolicy};

#[laravel::input]
#[validate(authorize(UserPolicy::update, route))]
pub struct UpdateStatus {
    #[validate(one_of([AccountStatus::Active, AccountStatus::Suspended]), label = "estado")]
    status: AccountStatus,
}

/// Lo que pinta la edición de usuario. Con las invitaciones apagadas el estado no gobierna nada.
#[derive(Serialize)]
pub struct Panel {
    value: AccountStatus,
    label: &'static str,
    can_change: bool,
}

pub fn panel(actor: &User, user: &User) -> Option<Panel> {
    toggles().invitations.then_some(Panel {
        value: user.account_status,
        label: user.account_status.label(),
        can_change: actor.id != user.id,
    })
}

pub async fn update(
    actor: Authenticated<User>,
    user: User,
    Valid(input): Valid<UpdateStatus>,
) -> laravel::Result<Redirect> {
    match actions::change_status(&actor, user, input.status).await {
        Ok(user) if user.account_status.can_operate() => {
            toast::success(lang::get!("La cuenta ya puede entrar."))?;
        }
        Ok(_) => toast::success(lang::get!("La cuenta quedó suspendida."))?,
        Err(error) => match error.downcast_ref::<Conflict>() {
            Some(Conflict(message)) => toast::error(lang::get!("No se pudo cambiar"), message.clone())?,
            None => return Err(error),
        },
    }

    Ok(Redirect::back())
}
