use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::inertia::{self, Inertia, Page};
use laravel::lang;
use laravel::prelude::*;

use super::{dashboard, sessions};
use crate::core::account::AccountStatus;
use crate::core::errors::AccountNotActive;
use crate::models::User;

/// Lo que una cuenta no activa sí puede usar: su sesión, sus datos y la pantalla de espera. Todo lo
/// demás nace cerrado, también una pantalla nueva.
const FREE_PATHS: &[&str] = &[
    "/login",
    "/logout",
    "/register",
    "/forgot-password",
    "/reset-password",
    "/two-factor-challenge",
    "/email",
    "/magic-link",
    "/auth",
    "/account/pending",
    "/user/confirm-password",
    "/user/password",
    "/user/profile",
    "/user/profile-information",
    "/user/two-factor-authentication",
    "/user/confirmed-two-factor-authentication",
    "/user/two-factor-recovery-codes",
    "/api/v1/auth",
];

/// Va en el grupo `web`, no ruta por ruta.
#[middleware]
pub async fn require_active_account(
    auth: Auth<User>,
    inertia: Inertia,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let Some(status) = blocked(&request).await? else {
        return Ok(next.run(request).await);
    };

    // Una petición de Inertia también pide JSON, pero sabe seguir la redirección...
    if request.expects_json() && request.header("x-inertia").is_none() {
        return Err(AccountNotActive(explain(status)).into());
    }

    // Con 303 el navegador sigue con GET aunque la petición fuera PUT o DELETE...
    if status == AccountStatus::Suspended {
        auth.logout().await?;
        inertia.clear_history();

        return Ok(redirect!(sessions::create)
            .status(303)
            .with("status", explain(status))
            .into_response());
    }

    Ok(redirect!(pending).status(303).into_response())
}

/// La misma puerta en el grupo `api`: 403 `account_not_active`.
#[middleware]
pub async fn require_active_api_account(request: Request, next: Next) -> laravel::Result<Response> {
    match blocked(&request).await? {
        Some(status) => Err(AccountNotActive(explain(status)).into()),
        None => Ok(next.run(request).await),
    }
}

/// El estado que impide seguir a quien hace la petición, si es el caso.
async fn blocked(request: &Request) -> laravel::Result<Option<AccountStatus>> {
    if is_free(request.path()) {
        return Ok(None);
    }

    let status = request.user::<User>().await?.map(|user| user.account_status);

    Ok(status.filter(|status| !status.can_operate()))
}

fn explain(status: AccountStatus) -> String {
    if status == AccountStatus::Suspended {
        lang::get!("Tu cuenta está suspendida. Ponte en contacto con el administrador.")
    } else {
        lang::get!("Tu cuenta está en revisión. Te avisaremos en cuanto quede activada.")
    }
}

pub async fn pending(user: Authenticated<User>) -> Response {
    if user.account_status.can_operate() {
        return redirect!(dashboard::show).into_response();
    }

    page().into_response()
}

fn page() -> Page {
    inertia::render("auth/AccountPending", ())
}

fn is_free(path: &str) -> bool {
    let path = format!("/{}", path.trim_matches('/'));

    FREE_PATHS.iter().any(|free| {
        path.strip_prefix(free)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    })
}
