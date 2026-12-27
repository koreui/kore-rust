use std::sync::Arc;

use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use super::commands::{CleanBackups, ListBackups, MonitorBackups, RunBackup};
use super::store::StoredBackups;
use crate::config::toggles::Toggles;
use crate::core::contracts::backups::Backups;

/// Con el toggle apagado no existen los comandos ni el contrato que consulta `/health`.
pub struct BackupProvider;

impl ServiceProvider for BackupProvider {
    fn register(&self, app: &mut Registrar) {
        if !app.config().section::<Toggles>().backup {
            return;
        }

        app.instance_as(Arc::new(StoredBackups) as Arc<dyn Backups>);
        app.commands()
            .add::<RunBackup>()
            .add::<CleanBackups>()
            .add::<MonitorBackups>()
            .add::<ListBackups>();
    }
}
