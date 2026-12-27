//! A dónde se permite mandar un webhook. La URL la elige un usuario, así que sin esto el servidor
//! leería por él los metadatos de la nube o cualquier servicio interno (SSRF).
//!
//! Se comprueba al guardar, para explicarlo en el formulario, y otra vez al conectar: el cliente
//! sólo usa las direcciones que acaba de validar, de modo que cambiar el DNS entre medias no sirve.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;

use laravel::http::client::reqwest::dns::{Addrs, Name, Resolve, Resolving};
use laravel::http::client::reqwest::{Url, redirect, retry};
use laravel::http::client::{Client, PendingRequest};
use laravel::validation::{Field, Message, RuleError, ValidationRule};
use tokio::net::lookup_host;

use crate::config::webhooks::{USER_AGENT, Webhooks};

#[derive(Debug, thiserror::Error)]
pub enum Rejection {
    #[error("La URL del endpoint tiene que usar https.")]
    Insecure,
    #[error("La URL del endpoint no tiene un host válido.")]
    WithoutHost,
    #[error("El host «{0}» no resuelve a ninguna dirección.")]
    Unresolved(String),
    #[error("La URL del endpoint apunta a una dirección de red interna ({0}).")]
    Internal(IpAddr),
}

impl Rejection {
    fn message(&self) -> Message {
        match self {
            Self::Insecure => Message::new("La URL del endpoint tiene que usar https."),
            Self::WithoutHost => Message::new("La URL del endpoint no tiene un host válido."),
            Self::Unresolved(host) => {
                Message::new("El host «:host» no resuelve a ninguna dirección.").with("host", host.clone())
            }
            Self::Internal(address) => Message::new(
                "La URL del endpoint apunta a una dirección de red interna (:address), y desde ahí un webhook puede leer servicios que no están expuestos.",
            )
            .with("address", address.to_string()),
        }
    }
}

/// La URL de un endpoint: `https` salvo en local, y una dirección pública.
pub struct PublicEndpoint;

impl ValidationRule for PublicEndpoint {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(url) = field.value.and_then(|value| value.as_str()) else {
            return Ok(());
        };

        check(url).await.map_err(|rejection| field.reject(rejection.message()))
    }
}

async fn check(url: &str) -> Result<(), Rejection> {
    let config = laravel::config();
    let webhooks = config.section::<Webhooks>();
    let url = Url::parse(url).map_err(|_| Rejection::WithoutHost)?;

    if url.scheme() != "https" && webhooks.require_https && !config.app.env.is_local() {
        return Err(Rejection::Insecure);
    }

    if webhooks.allow_private_networks {
        return Ok(());
    }

    if let Some(address) = literal_address(&url) {
        return ensure_public(address);
    }

    let host = url.host_str().ok_or(Rejection::WithoutHost)?;

    public_addresses(host).await.map(drop)
}

/// La IP escrita en la propia URL. `Url` ya normalizó las formas raras (`0x7f.1`, `2130706433`).
fn literal_address(url: &Url) -> Option<IpAddr> {
    url.host_str()?.trim_matches(['[', ']']).parse().ok()
}

async fn public_addresses(host: &str) -> Result<Vec<SocketAddr>, Rejection> {
    let addresses: Vec<SocketAddr> = lookup_host((host, 0)).await.map(Iterator::collect).unwrap_or_default();

    if addresses.is_empty() {
        return Err(Rejection::Unresolved(host.to_owned()));
    }

    // Una sola dirección interna basta para rechazar: no se elige con cuál conectará...
    for address in &addresses {
        ensure_public(address.ip())?;
    }

    Ok(addresses)
}

fn ensure_public(address: IpAddr) -> Result<(), Rejection> {
    let public = match address {
        IpAddr::V4(address) => is_public_v4(address),
        IpAddr::V6(address) => is_public_v6(address),
    };

    if public {
        Ok(())
    } else {
        Err(Rejection::Internal(address))
    }
}

fn is_public_v4(address: Ipv4Addr) -> bool {
    let [a, b, c, _] = address.octets();

    !(address.is_private()
        || address.is_loopback()
        || address.is_link_local()
        || address.is_documentation()
        || a == 0
        || a >= 224
        // 100.64.0.0/10 (CGNAT), 192.0.0.0/24 (IETF) y 198.18.0.0/15 (pruebas de rendimiento)...
        || (a == 100 && (64..128).contains(&b))
        || (a, b, c) == (192, 0, 0)
        || (a == 198 && matches!(b, 18 | 19)))
}

/// Sólo el espacio global (`2000::/3`) sin los rangos especiales. Deja fuera `::1`, `fe80::/10`,
/// `fc00::/7` y las IPv4 mapeadas (`::ffff:0:0/96`).
fn is_public_v6(address: Ipv6Addr) -> bool {
    match address.segments() {
        // NAT64 lleva la IPv4 real en los últimos 32 bits...
        [0x64, 0xff9b, 0, 0, 0, 0, high, low] => {
            is_public_v4(Ipv4Addr::from_bits(u32::from(high) << 16 | u32::from(low)))
        }
        // Teredo y demás asignaciones IETF, documentación y 6to4...
        [0x2001, 0..=0x1ff | 0xdb8, ..] | [0x2002, ..] => false,
        [first, ..] => first & 0xe000 == 0x2000,
    }
}

struct PublicResolver;

impl Resolve for PublicResolver {
    fn resolve(&self, name: Name) -> Resolving {
        Box::pin(async move {
            let addresses = public_addresses(name.as_str()).await?;

            Ok(Box::new(addresses.into_iter()) as Addrs)
        })
    }
}

/// El cliente con el que salen las entregas. No sigue redirecciones: el destino validado es el
/// único, y un 3xx cuenta como fallo.
pub struct WebhookClient {
    client: Client,
    allow_private_networks: bool,
}

impl WebhookClient {
    pub fn new(config: &Webhooks) -> Self {
        let allow_private_networks = config.allow_private_networks;

        let client = Client::new()
            .user_agent(USER_AGENT)
            .timeout(config.timeout)
            .connect_timeout(config.connect_timeout)
            .configure_transport(move |transport| {
                let transport = transport.redirect(redirect::Policy::none()).retry(retry::never());

                if allow_private_networks {
                    return transport;
                }

                // Un proxy resolvería el nombre por su cuenta y se saltaría la comprobación...
                transport.no_proxy().dns_resolver(Arc::new(PublicResolver))
            });

        Self {
            client,
            allow_private_networks,
        }
    }

    /// Una IP literal no pasa por el resolver, así que se comprueba aquí.
    pub fn post(&self, url: &str) -> laravel::Result<PendingRequest> {
        if !self.allow_private_networks {
            let url = Url::parse(url).map_err(|_| Rejection::WithoutHost)?;

            literal_address(&url).map_or(Ok(()), ensure_public)?;
        }

        Ok(self.client.post(url))
    }
}

/// El mensaje del error con sus causas: el del cliente sólo dice que no pudo enviar la petición.
pub fn explain(error: &(dyn std::error::Error + 'static)) -> String {
    let mut message = error.to_string();
    let mut source = error.source();

    while let Some(cause) = source {
        let cause_message = cause.to_string();

        if !message.contains(&cause_message) {
            message = format!("{message}: {cause_message}");
        }

        source = cause.source();
    }

    message
}
