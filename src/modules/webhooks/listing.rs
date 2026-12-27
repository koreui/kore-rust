use ferrum_webhooks::{DeliveryStatus, WebhookDelivery, WebhookEndpoint};
use laravel::db::{self, Builder, col};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum EndpointSort {
    Name,
    Open,
    CreatedAt,
}

#[laravel::query]
#[derive(Serialize)]
pub struct EndpointFilters {
    pub search: Option<String>,
    pub active: Option<bool>,
    pub sort: Option<EndpointSort>,
    #[serde(default)]
    pub ascending: bool,
}

pub fn endpoints(filters: &EndpointFilters) -> Builder<WebhookEndpoint> {
    let mut query = WebhookEndpoint::query().with_count_where(
        WebhookEndpoint::deliveries,
        WebhookDelivery::status.is_in(DeliveryStatus::OPEN),
    );

    if let Some(search) = &filters.search {
        query = query.filter(WebhookEndpoint::name.contains(search) | WebhookEndpoint::url.contains(search));
    }

    if let Some(active) = filters.active {
        query = query.filter(WebhookEndpoint::active.eq(active));
    }

    let [ascending, descending] = match filters.sort.unwrap_or(EndpointSort::CreatedAt) {
        EndpointSort::Name => [WebhookEndpoint::name.asc(), WebhookEndpoint::name.desc()],
        EndpointSort::Open => {
            let open = || WebhookEndpoint::deliveries.count_where(WebhookDelivery::status.is_in(DeliveryStatus::OPEN));

            [open().asc(), open().desc()]
        }
        EndpointSort::CreatedAt => [WebhookEndpoint::created_at.asc(), WebhookEndpoint::created_at.desc()],
    };

    query
        .order_by(if filters.ascending { ascending } else { descending })
        .order_by(WebhookEndpoint::id.desc())
}

#[laravel::query]
#[derive(Serialize)]
pub struct DeliveryFilters {
    pub status: Option<DeliveryStatus>,
}

/// Las más recientes de un endpoint. Las anteriores se consultan en la base.
pub fn deliveries(endpoint: &WebhookEndpoint, filters: &DeliveryFilters) -> Builder<WebhookDelivery> {
    let query = WebhookDelivery::query().filter(WebhookDelivery::endpoint_id.eq(endpoint.id));

    match filters.status {
        Some(status) => query.filter(WebhookDelivery::status.eq(status)),
        None => query,
    }
    .order_by(WebhookDelivery::id.desc())
    .limit(50)
}

#[derive(Serialize)]
pub struct StatusSummary {
    status: DeliveryStatus,
    label: &'static str,
    count: i64,
}

#[derive(db::FromRow)]
struct StatusCount {
    status: DeliveryStatus,
    total: i64,
}

/// Cuántas entregas tiene en cada estado, incluidos los que están a cero.
pub async fn summary(endpoint: &WebhookEndpoint) -> laravel::Result<Vec<StatusSummary>> {
    let counts: Vec<StatusCount> = db::table("webhook_deliveries")
        .filter(col("endpoint_id").eq(endpoint.id))
        .select(("status", col("id").count().alias("total")))
        .group_by(["status"])
        .get()
        .await?;

    Ok(DeliveryStatus::ALL
        .into_iter()
        .map(|status| StatusSummary {
            status,
            label: status.label(),
            count: counts
                .iter()
                .find(|count| count.status == status)
                .map_or(0, |count| count.total),
        })
        .collect())
}
