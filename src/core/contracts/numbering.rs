use async_trait::async_trait;
use laravel::time::Timestamp;
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct IssuedNumber {
    pub series: String,
    pub scope: Option<String>,
    pub number: u64,
    pub formatted: String,
    pub issued_at: Timestamp,
}

/// Folios consecutivos sin huecos ni duplicados.
#[async_trait]
pub trait NumberSeries: Send + Sync {
    async fn next(&self, series: &str, scope: Option<&str>) -> laravel::Result<IssuedNumber>;
    /// El siguiente número, sin consumirlo.
    async fn peek(&self, series: &str, scope: Option<&str>) -> laravel::Result<u64>;
}
