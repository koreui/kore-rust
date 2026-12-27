use ferrum_mx::{Currency, is_well_formed, lookup};
use laravel::lang;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;
use utoipa::{OpenApi, ToSchema};

use super::input::AmountQuery;
use crate::core::api::Data;
use crate::core::errors::ApiError;

#[derive(OpenApi)]
#[openapi(paths(amount_in_words, postal_code))]
pub struct ApiDocs;

#[derive(Serialize, ToSchema)]
pub struct AmountInWords {
    /// El importe ya redondeado, que es el que dice la letra.
    amount: f64,
    words: String,
}

// `ferrum_mx::PostalCode` con su esquema OpenAPI, que la librería no conoce. La conversión nombra
// todos los campos: si la librería cambia uno, no compila.
#[derive(Serialize, ToSchema)]
pub struct PostalCode {
    postal_code: String,
    state: State,
    municipality: String,
    city: Option<String>,
    settlements: Vec<Settlement>,
}

#[derive(Serialize, ToSchema)]
pub struct State {
    code: String,
    name: String,
}

#[derive(Serialize, ToSchema)]
pub struct Settlement {
    name: String,
    #[serde(rename = "type")]
    kind: String,
}

impl From<ferrum_mx::PostalCode> for PostalCode {
    fn from(found: ferrum_mx::PostalCode) -> Self {
        let ferrum_mx::PostalCode {
            postal_code,
            state: ferrum_mx::State { code, name },
            municipality,
            city,
            settlements,
        } = found;

        Self {
            postal_code,
            state: State { code, name },
            municipality,
            city,
            settlements: settlements
                .into_iter()
                .map(|ferrum_mx::Settlement { name, kind }| Settlement { name, kind })
                .collect(),
        }
    }
}

#[utoipa::path(get, path = "/mx/amount-in-words", tag = "México", security(()), params(AmountQuery),
    responses((status = 200, description = "El importe en letra", body = Data<AmountInWords>), (status = 422, description = "Importe no válido", body = ApiError)))]
pub async fn amount_in_words(Query(query): Query<AmountQuery>) -> laravel::Result<Json<Data<AmountInWords>>> {
    let amount = query.amount().await?;

    Ok(Json(Data::new(AmountInWords {
        amount: amount.round(2).to_f64().unwrap_or_default(),
        words: ferrum_mx::amount_in_words(&amount, &Currency::MXN)?,
    })))
}

#[utoipa::path(get, path = "/mx/postal-codes/{postalCode}", tag = "México", security(()), params(("postalCode" = String, Path, description = "Cinco dígitos")),
    responses((status = 200, description = "Estado, municipio y colonias", body = Data<PostalCode>), (status = 422, description = "No son cinco dígitos", body = ApiError)))]
pub async fn postal_code(Params(code): Params<String>) -> laravel::Result<Json<Data<PostalCode>>> {
    if !is_well_formed(&code) {
        return Err(InvalidInput::new()
            .with("postalCode", lang::get!("El código postal son cinco dígitos."))
            .into());
    }

    let found = lookup(&code).await?.or_abort(404)?;

    Ok(Json(Data::new(found.into())))
}
