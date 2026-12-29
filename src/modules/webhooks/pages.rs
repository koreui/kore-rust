use kore_webhooks::{
    DeliveryStatus, RetryOutcome, WebhookDelivery, WebhookEndpoint, endpoints as actions, event_choices,
    retry_delivery as requeue,
};
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::prelude::*;
use laravel::session::Session;
use serde_json::json;

use super::input::{StoreEndpoint, UpdateEndpoint};
use super::listing::{DeliveryFilters, EndpointFilters, deliveries, endpoints, summary};
use super::policy::WebhookEndpointPolicy;
use crate::core::access::Choice;
use crate::core::tables::TableQuery;
use crate::core::toast;
use crate::models::User;

/// El secreto recién generado viaja sólo hasta la siguiente petición.
const SECRET: &str = "webhooks.secret";

pub async fn index(
    actor: Authenticated<User>,
    Query(filters): Query<EndpointFilters>,
    Query(table): Query<TableQuery>,
) -> laravel::Result<Page> {
    actor.authorize(WebhookEndpointPolicy::view_any, ()).await?;

    let endpoints = endpoints(&table, &filters)
        .paginate(table.rows())
        .await?
        .with_query_string()
        .map(|endpoint| {
            json!({
                "uuid": endpoint.uuid,
                "name": endpoint.name,
                "url": endpoint.url,
                "all_events": endpoint.subscribes_to(WebhookEndpoint::ALL_EVENTS),
                "events": endpoint.subscribed_events.len(),
                "active": endpoint.active,
                "open_deliveries": endpoint.deliveries.count(),
                "created_at": endpoint.created_at,
            })
        });

    Ok(inertia::render("webhooks/Index", props! { endpoints }))
}

pub async fn create(actor: Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(WebhookEndpointPolicy::create, ()).await?;

    Ok(inertia::render(
        "webhooks/Form",
        props! {
            endpoint => None::<WebhookEndpoint>,
            events => event_choices().await?,
        },
    ))
}

pub async fn store(
    session: Session,
    actor: Authenticated<User>,
    Valid(input): Valid<StoreEndpoint>,
) -> laravel::Result<Redirect> {
    let endpoint = actions::create(input.into(), Some(actor.id)).await?;

    session.flash(SECRET, endpoint.secret.reveal()?);
    toast::success(lang::get!("Endpoint guardado correctamente."))?;

    Ok(redirect!(show, &endpoint))
}

pub async fn show(
    session: Session,
    actor: Authenticated<User>,
    endpoint: WebhookEndpoint,
    Query(filters): Query<DeliveryFilters>,
) -> laravel::Result<Page> {
    actor.authorize(WebhookEndpointPolicy::view, &endpoint).await?;

    let deliveries: Vec<_> = deliveries(&endpoint, &filters)
        .get()
        .await?
        .into_iter()
        .map(|delivery| {
            json!({
                "uuid": delivery.uuid,
                "event": delivery.event,
                "status": delivery.status,
                "status_label": delivery.status.label(),
                "retryable": delivery.status != DeliveryStatus::Delivered,
                "attempts": delivery.attempts,
                "response_status": delivery.response_status,
                "last_error": delivery.last_error,
                "payload": delivery.payload,
                "created_at": delivery.created_at,
                "next_attempt_at": delivery.next_attempt_at.filter(|_| delivery.status.is_open()),
            })
        })
        .collect();

    let statuses: Vec<_> = DeliveryStatus::ALL
        .into_iter()
        .map(|status| Choice {
            value: status,
            label: status.label(),
        })
        .collect();

    Ok(inertia::render(
        "webhooks/Show",
        props! {
            secret => session.get::<String>(SECRET),
            summary => summary(&endpoint).await?,
            endpoint,
            deliveries,
            statuses,
            filters,
        },
    ))
}

pub async fn edit(actor: Authenticated<User>, endpoint: WebhookEndpoint) -> laravel::Result<Page> {
    actor.authorize(WebhookEndpointPolicy::update, &endpoint).await?;

    Ok(inertia::render(
        "webhooks/Form",
        props! {
            endpoint,
            events => event_choices().await?,
        },
    ))
}

pub async fn update(endpoint: WebhookEndpoint, Valid(input): Valid<UpdateEndpoint>) -> laravel::Result<Redirect> {
    let endpoint = actions::update(endpoint, input.into()).await?;

    toast::success(lang::get!("Endpoint guardado correctamente."))?;

    Ok(redirect!(show, &endpoint))
}

pub async fn destroy(actor: Authenticated<User>, endpoint: WebhookEndpoint) -> laravel::Result<Redirect> {
    actor.authorize(WebhookEndpointPolicy::delete, &endpoint).await?;

    endpoint.delete().await?;

    toast::success(lang::get!("Endpoint eliminado."))?;

    Ok(redirect!(index))
}

pub async fn rotate_secret(
    session: Session,
    actor: Authenticated<User>,
    endpoint: WebhookEndpoint,
) -> laravel::Result<Redirect> {
    actor.authorize(WebhookEndpointPolicy::update, &endpoint).await?;

    let endpoint = actions::rotate_secret(endpoint).await?;

    session.flash(SECRET, endpoint.secret.reveal()?);
    toast::success(lang::get!("Cópialo ahora: no se vuelve a mostrar."))?;

    Ok(redirect!(show, &endpoint))
}

pub async fn retry_delivery(
    actor: Authenticated<User>,
    endpoint: WebhookEndpoint,
    delivery: WebhookDelivery,
) -> laravel::Result<Redirect> {
    actor.authorize(WebhookEndpointPolicy::update, &endpoint).await?;

    match requeue(&delivery).await? {
        RetryOutcome::Queued => toast::success(lang::get!("Entrega reencolada."))?,
        RetryOutcome::AlreadyDone => toast::warning(
            lang::get!("Nada que reintentar"),
            lang::get!("Esta entrega ya se había entregado."),
        )?,
        RetryOutcome::InProgress => toast::warning(
            lang::get!("Nada que reintentar"),
            lang::get!("Esta entrega se está enviando ahora mismo."),
        )?,
    }

    Ok(Redirect::back())
}
