use laravel::db::seeder;

use crate::models::MxState;

/// Las 32 entidades federativas. `mx:sepomex:import` también las siembra.
#[seeder]
pub async fn mx_states() -> laravel::Result<()> {
    MxState::seed().await
}
