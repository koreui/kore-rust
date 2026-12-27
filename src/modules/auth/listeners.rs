use laravel::event::{Event, listener};
use laravel::model::Updated;

use super::tokens;
use crate::models::User;

/// Los scopes de un token se congelan al emitirlo, y Laravel no lo revoca al cambiar la
/// contraseña: sin esto, el token viejo seguiría valiendo hasta caducar.
#[listener]
async fn revoke_stale_tokens(event: Event<Updated<User>>) -> laravel::Result<()> {
    let changes = &event.changes;

    if changes.has(User::role) || changes.has(User::permissions) {
        tokens::revoke_all(&event.model, "permissions_changed").await
    } else if changes.has(User::password) {
        tokens::revoke_all(&event.model, "password_changed").await
    } else {
        Ok(())
    }
}
