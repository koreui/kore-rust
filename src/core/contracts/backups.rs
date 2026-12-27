use async_trait::async_trait;
use laravel::time::Timestamp;

#[async_trait]
pub trait Backups: Send + Sync {
    /// Cuándo se hizo la copia más reciente del primer disco de destino.
    async fn newest(&self) -> laravel::Result<Option<Timestamp>>;
}
