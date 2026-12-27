use async_trait::async_trait;

#[async_trait]
pub trait PushTokenDirectory: Send + Sync {
    async fn tokens_for(&self, user_id: u64) -> laravel::Result<Vec<String>>;
}
