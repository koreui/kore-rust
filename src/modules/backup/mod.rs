//! Copias de seguridad de la base de datos y de los archivos locales, detrás de `BACKUP_ENABLED`.

mod archive;
mod commands;
mod dump;
mod provider;
mod retention;
mod store;

use laravel::schedule::Schedule;

pub use self::provider::BackupProvider;
use crate::config::toggles::Toggles;

/// Primero se limpia, para que quepa la nueva; después se copia y, por último, se comprueba.
pub fn schedule(schedule: &mut Schedule, toggles: &Toggles) {
    if !toggles.backup {
        return;
    }

    schedule.command("backup:clean").daily_at("01:00").on_one_runner();
    schedule
        .command("backup:run")
        .daily_at("02:00")
        .without_overlapping()
        .on_one_runner();
    schedule.command("backup:monitor").daily_at("03:00").on_one_runner();
}
