use ferrum_files::FileStore;
use laravel::event::{Event, listener};
use laravel::model::Deleted;

use crate::config::toggles::toggles;
use crate::models::User;

// `permissions` son los directos: los del rol se deducen de `role`.
ferrum_audit::audited!(User as "User", only: [name, email, account_status, role, permissions]);

/// Los archivos de una cuenta se van con ella.
#[listener(at_dispatch)]
async fn delete_files(event: Event<Deleted<User>>) -> laravel::Result<()> {
    if toggles().files {
        laravel::resolve::<dyn FileStore>()
            .await?
            .delete_for(&event.model.file_owner())
            .await?;
    }

    Ok(())
}
