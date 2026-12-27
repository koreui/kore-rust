use laravel::db::Condition;
use laravel::http::client::{Error, Response};
use laravel::model::update;
use laravel::time::{Timestamp, ToSpan};
use serde::Serialize;
use serde_json::Value;

use super::events::WebhookDeliveryQueued;
use super::target::{WebhookClient, explain};
use crate::config::webhooks::{BACKOFF, ERROR_MAX_LENGTH, Webhooks};
use crate::core::webhooks::{DELIVERY_HEADER, EVENT_HEADER, SIGNATURE_HEADER, sign};
use crate::models::{DeliveryStatus, WebhookDelivery};

#[derive(Serialize)]
struct Envelope<'a> {
    id: String,
    event: &'a str,
    created_at: String,
    attempt: u16,
    data: &'a Value,
}

/// Intenta entregar una fila una vez y anota el resultado. Que el receptor falle no es un error
/// del trabajo: el reintento lo lleva `next_attempt_at`, no la cola.
pub async fn deliver(delivery_id: u64) -> laravel::Result<()> {
    let delivery = WebhookDelivery::query()
        .with(WebhookDelivery::endpoint)
        .find(delivery_id)
        .await;

    let delivery = match delivery {
        Ok(delivery) => delivery,
        Err(error) => return fail_unreadable(delivery_id, &error).await,
    };

    let Some(mut delivery) = delivery.filter(|delivery| delivery.status.is_open()) else {
        return Ok(());
    };

    if !delivery.endpoint.active {
        update!(delivery {
            status: DeliveryStatus::Exhausted,
            next_attempt_at: None::<Timestamp>,
            last_error: "El endpoint está desactivado.",
        })
        .await?;

        return Ok(());
    }

    if !claim(&mut delivery).await? {
        return Ok(());
    }

    match send(&delivery).await {
        Ok(response) if response.successful() => {
            update!(delivery {
                attempts: delivery.attempts + 1,
                status: DeliveryStatus::Delivered,
                delivered_at: laravel::now(),
                next_attempt_at: None::<Timestamp>,
                last_error: None::<String>,
                response_status: response.status().as_u16(),
            })
            .await
        }
        Ok(response) => {
            let status = response.status().as_u16();

            fail(delivery, &format!("HTTP {status}"), Some(status)).await
        }
        Err(error) => fail(delivery, &describe(&error), None).await,
    }
}

/// Reserva la fila antes de enviarla: la cola y el barrido pueden cogerla a la vez, y sólo uno
/// cambia el `next_attempt_at` que ambos leyeron. Si el proceso muere a medias, la reserva vence y
/// el barrido la reintenta.
async fn claim(delivery: &mut WebhookDelivery) -> laravel::Result<bool> {
    let read: Condition = match delivery.next_attempt_at {
        Some(at) => WebhookDelivery::next_attempt_at.eq(at),
        None => WebhookDelivery::next_attempt_at.is_null(),
    };

    let claimed = update!(WebhookDelivery::query()
        .filter(WebhookDelivery::id.eq(delivery.id))
        .filter(WebhookDelivery::status.is_in(DeliveryStatus::OPEN))
        .filter(WebhookDelivery::attempts.eq(delivery.attempts))
        .filter(read) {
        next_attempt_at: laravel::now() + 5.minutes(),
    })
    .await?;

    Ok(claimed == 1)
}

/// El secreto no se descifra si `APP_KEY` cambió sin `APP_PREVIOUS_KEYS`. Cuenta como un intento
/// fallido: sin anotarlo, la fila seguiría la primera del barrido y pararía a las demás.
async fn fail_unreadable(delivery_id: u64, error: &laravel::Error) -> laravel::Result<()> {
    tracing::error!(delivery_id, %error, "No se pudo leer el endpoint del webhook");

    let delivery = WebhookDelivery::find(delivery_id).await?;

    let Some(mut delivery) = delivery.filter(|delivery| delivery.status.is_open()) else {
        return Ok(());
    };

    if !claim(&mut delivery).await? {
        return Ok(());
    }

    fail(delivery, "No se pudo leer el endpoint: revisa APP_KEY.", None).await
}

async fn send(delivery: &WebhookDelivery) -> laravel::Result<Response> {
    let client = laravel::resolve::<WebhookClient>().await?;
    let now = laravel::now().timestamp();

    // Se serializa una vez: se firma y se manda la misma cadena...
    let body = serde_json::to_string(&Envelope {
        id: delivery.uuid.to_string(),
        event: &delivery.event,
        created_at: delivery.created_at.strftime("%Y-%m-%dT%H:%M:%S+00:00").to_string(),
        attempt: delivery.attempts + 1,
        data: &delivery.payload,
    })?;
    let signature = sign(&delivery.endpoint.secret, now.as_second(), body.as_bytes())?;

    let response = client
        .post(&delivery.endpoint.url)?
        .header(SIGNATURE_HEADER, signature)
        .header(EVENT_HEADER, delivery.event.as_str())
        .header(DELIVERY_HEADER, delivery.uuid.to_string())
        .body(body, "application/json")
        .await?;

    Ok(response)
}

fn describe(error: &laravel::Error) -> String {
    error
        .downcast_ref::<Error>()
        .map_or_else(|| error.to_string(), |error| explain(error))
}

async fn fail(mut delivery: WebhookDelivery, error: &str, status: Option<u16>) -> laravel::Result<()> {
    let max_attempts = laravel::config().section::<Webhooks>().max_attempts.max(1);
    let attempts = delivery.attempts + 1;
    let exhausted = u32::from(attempts) >= max_attempts;

    update!(delivery {
        attempts,
        status: if exhausted {
            DeliveryStatus::Exhausted
        } else {
            DeliveryStatus::Failed
        },
        next_attempt_at: (!exhausted).then(|| laravel::now() + backoff(attempts).seconds()),
        last_error: error.chars().take(ERROR_MAX_LENGTH).collect::<String>(),
        response_status: status,
    })
    .await
}

fn backoff(attempts: u16) -> i64 {
    let position = usize::from(attempts).clamp(1, BACKOFF.len());

    BACKOFF[position - 1]
}

/// Reencola a mano una entrega y le devuelve todos sus intentos. `false` si ya se entregó.
pub async fn retry(mut delivery: WebhookDelivery) -> laravel::Result<bool> {
    if delivery.status == DeliveryStatus::Delivered {
        return Ok(false);
    }

    update!(delivery {
        attempts: 0_u16,
        status: DeliveryStatus::Pending,
        next_attempt_at: laravel::now(),
        response_status: None::<u16>,
    })
    .await?;

    WebhookDeliveryQueued {
        delivery_id: delivery.id,
        event: delivery.event,
    }
    .dispatch()
    .await?;

    Ok(true)
}

/// Las entregas cerradas que pasaron el plazo. Lo que sigue en juego no caduca.
pub fn prunable(days: u32) -> Condition {
    let cutoff = laravel::now() - (i64::from(days.max(1)) * 24).hours();

    WebhookDelivery::status.is_in(DeliveryStatus::CLOSED) & WebhookDelivery::created_at.lt(cutoff)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_backoff_repeats_its_last_step() {
        assert_eq!(backoff(1), 60);
        assert_eq!(backoff(2), 300);
        assert_eq!(backoff(5), 43_200);
        assert_eq!(backoff(40), 43_200);
    }
}
