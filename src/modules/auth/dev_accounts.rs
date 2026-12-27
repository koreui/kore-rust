//! Selector de cuentas de demostración. Fuera de `APP_ENV=local`, sus rutas responden 404.

use std::collections::BTreeMap;

use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use super::dashboard;
use crate::config::dev::DevTools;
use crate::models::User;

/// Dominios que nadie puede registrar (RFC 2606 y 6762): una cuenta real nunca termina así.
const RESERVED: &[&str] = &[
    "@example.com",
    "@example.net",
    "@example.org",
    ".test",
    "@test",
    ".example",
    "@example",
    ".invalid",
    "@invalid",
    ".localhost",
    "@localhost",
    ".local",
    "@local",
];

/// Va antes que la autenticación: un 404 no delata que haya algo detrás.
#[middleware]
pub async fn only_in_local(request: Request, next: Next) -> laravel::Result<Response> {
    if !laravel::config().section::<DevTools>().account_switcher {
        return Err(laravel::abort(404));
    }

    Ok(next.run(request).await)
}

pub async fn index(current: Authenticated<User>) -> laravel::Result<Page> {
    let users = User::query().order_by(User::id.asc()).get().await?;
    let mut accounts: BTreeMap<&str, Vec<_>> = BTreeMap::new();

    for user in users.iter().filter(|user| is_demo(&user.email)) {
        accounts.entry(user.role.label()).or_default().push(json!({
            "id": user.id,
            "name": user.name,
            "email": user.email,
            "is_current": user.id == current.id,
        }));
    }

    Ok(inertia::render("auth/DevAccounts", props! { accounts }))
}

pub async fn switch(auth: Auth<User>, user: User) -> laravel::Result<Redirect> {
    if !is_demo(&user.email) {
        return Err(laravel::abort(403));
    }

    auth.login(&user).await?;

    Ok(redirect!(dashboard::show))
}

fn is_demo(email: &str) -> bool {
    let email = email.to_lowercase();

    email.contains('@') && RESERVED.iter().any(|suffix| email.ends_with(suffix))
}

#[cfg(test)]
mod tests {
    use super::is_demo;

    #[test]
    fn only_reserved_domains_are_demo_accounts() {
        for (email, expected) in [
            ("admin@example.com", true),
            ("superadmin@e2e.test", true),
            ("alguien@algo.invalid", true),
            ("Admin@Example.COM", true),
            ("persona@empresa.es", false),
            ("persona@example.com.mx", false),
            ("persona@miexample.com", false),
            ("persona", false),
            ("persona.test", false),
        ] {
            assert_eq!(is_demo(email), expected, "{email}");
        }
    }
}
