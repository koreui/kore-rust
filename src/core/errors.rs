use laravel::errors::Status;
use laravel::http::middleware::TokenMismatch;
use laravel::lang;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;
use serde_json::json;
use utoipa::ToSchema;

use crate::core::features::FeatureUnavailable;

/// El estado actual del recurso no permite la operación. El mensaje llega al cliente.
#[derive(Debug, thiserror::Error, Status)]
#[error("{0}")]
#[status(409)]
pub struct Conflict(pub String);

/// La cuenta tiene 2FA y este flujo sólo sabe el primer paso.
#[derive(Debug, thiserror::Error, Status)]
#[error("Esta cuenta tiene verificación en dos pasos: inicia sesión desde el navegador.")]
#[status(403)]
pub struct TwoFactorRequired;

#[derive(Debug, thiserror::Error, Status)]
#[error("{0}")]
#[status(403)]
pub struct AccountNotActive(pub String);

/// El cliente está por debajo de la versión mínima.
#[derive(Debug, thiserror::Error, Status)]
#[error("{0}")]
#[status(426)]
pub struct UpgradeRequired(pub String);

/// La forma de `api_envelope`, para la especificación OpenAPI.
#[derive(Serialize, ToSchema)]
pub struct ApiError {
    pub error: ApiErrorBody,
}

#[derive(Serialize, ToSchema)]
pub struct ApiErrorBody {
    /// Identificador estable: es lo que debe mirar un cliente, nunca el mensaje.
    #[schema(example = "validation_failed")]
    pub code: String,
    pub message: String,
    /// Los mensajes por campo, sólo en un 422.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<std::collections::BTreeMap<String, Vec<String>>>,
}

/// Todo error de la API sale como `{ "error": { "code", "message", "details"?, "debug"? } }`.
pub fn api_envelope(response: Response, error: &laravel::Error, request: &Request) -> Response {
    if !request.path().trim_start_matches('/').starts_with("api/") {
        return response;
    }

    let status = response.status();
    let (code, message) = describe(status, error);
    let mut body = json!({ "code": code, "message": message });

    if let Some(invalid) = error.downcast_ref::<InvalidInput>() {
        body["details"] = json!(invalid);
    }

    if status.is_server_error() && laravel::config().app.debug {
        body["debug"] = json!({ "message": error.to_string() });
    }

    response.with_body(Json(json!({ "error": body })))
}

/// La sesión caducó con la pestaña abierta o el formulario se envió dos veces: en vez de una
/// página de error, al login con un aviso. Si la sesión sigue viva, el login lleva al inicio.
pub fn expired_session(_: &TokenMismatch, request: &Request, _: StatusCode) -> Option<Redirect> {
    let is_inertia = request.header("x-inertia").is_some();

    if request.path().trim_start_matches('/').starts_with("api/") || (request.expects_json() && !is_inertia) {
        return None;
    }

    // Con 303 el navegador sigue con GET aunque la petición fuera PUT o DELETE...
    Some(
        Redirect::to("/login")
            .status(303)
            .with("status", lang::get!("Tu sesión expiró. Vuelve a intentarlo.")),
    )
}

fn describe(status: StatusCode, error: &laravel::Error) -> (&'static str, String) {
    if let Some(Conflict(message)) = error.downcast_ref() {
        return ("conflict", message.clone());
    }

    if let Some(error) = error.downcast_ref::<TwoFactorRequired>() {
        return ("two_factor_required", error.to_string());
    }

    if let Some(AccountNotActive(message)) = error.downcast_ref() {
        return ("account_not_active", message.clone());
    }

    if let Some(UpgradeRequired(message)) = error.downcast_ref() {
        return ("upgrade_required", message.clone());
    }

    if let Some(FeatureUnavailable(message)) = error.downcast_ref() {
        return ("forbidden", message.clone());
    }

    match status.as_u16() {
        400 => ("bad_request", lang::get!("La petición está mal formada.")),
        401 => ("unauthenticated", lang::get!("No has iniciado sesión.")),
        403 => ("forbidden", lang::get!("No tienes permiso para hacer esto.")),
        404 => ("not_found", lang::get!("No se encontró el recurso solicitado.")),
        405 => (
            "method_not_allowed",
            lang::get!("El método no está permitido en esta ruta."),
        ),
        409 => (
            "conflict",
            lang::get!("El estado actual del recurso no permite esta operación."),
        ),
        422 => ("validation_failed", lang::get!("Los datos enviados no son válidos.")),
        429 => (
            "throttled",
            lang::get!("Demasiadas peticiones. Inténtalo de nuevo en unos momentos."),
        ),
        500.. => ("server_error", lang::get!("Ocurrió un error inesperado.")),
        _ => ("http_error", lang::get!("La petición no se pudo completar.")),
    }
}
