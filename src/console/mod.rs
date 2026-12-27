mod about;
// Herramientas de desarrollo: no viajan en el binario de producción.
#[cfg(debug_assertions)]
mod arch;
#[cfg(debug_assertions)]
mod mcp;

use laravel::config::Config;
use laravel::schedule::{self, Schedule};

use crate::config::toggles::Toggles;
use crate::modules;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule, config: &Config) {
    schedule.command("queue:prune-batches").daily().on_one_runner();
    schedule.command("queue:flush --hours=168").daily().on_one_runner();
    schedule.command("workflow:prune --hours=168").daily().on_one_runner();

    modules::schedule(schedule, config.section::<Toggles>());
}
