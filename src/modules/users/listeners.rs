use laravel::event::{Event, listener};
use laravel::model::{Created, Deleted, Updated};

use crate::core::audit::{self, Audited};
use crate::models::User;

impl Audited for User {
    const SUBJECT: &'static str = "User";
    const LOGGED: &'static [&'static str] = &["name", "email", "account_status", "role"];

    fn subject_id(&self) -> u64 {
        self.id
    }
}

// Corren dentro de la transacción del cambio: o se guardan los dos o ninguno.

#[listener(at_dispatch)]
async fn log_created(event: Event<Created<User>>) -> laravel::Result<()> {
    audit::created(&event.model).await
}

#[listener(at_dispatch)]
async fn log_updated(event: Event<Updated<User>>) -> laravel::Result<()> {
    audit::updated(&event.model, &event.changes).await
}

#[listener(at_dispatch)]
async fn log_deleted(event: Event<Deleted<User>>) -> laravel::Result<()> {
    audit::deleted(&event.model).await
}
