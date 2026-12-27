use std::collections::BTreeSet;

use async_trait::async_trait;

use crate::core::contracts::push::PushTokenDirectory;
use crate::models::Device;

/// Los de los dispositivos activos y sin repetir: reinstalar la app puede devolver el mismo token
/// en dos filas.
pub struct DevicePushTokens;

#[async_trait]
impl PushTokenDirectory for DevicePushTokens {
    async fn tokens_for(&self, user_id: u64) -> laravel::Result<Vec<String>> {
        let tokens = Device::query()
            .filter(Device::user_id.eq(user_id))
            .filter(Device::is_active())
            .pluck(Device::push_token)
            .await?;

        Ok(tokens
            .into_iter()
            .flatten()
            .filter(|token| !token.is_empty())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect())
    }
}
