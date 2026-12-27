use laravel::lang;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;
use utoipa::{OpenApi, ToSchema};

use super::amount;
use super::input::AmountQuery;
use super::postal_codes::{self, PostalCode};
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

#[utoipa::path(get, path = "/mx/amount-in-words", tag = "México", security(()), params(AmountQuery),
    responses((status = 200, description = "El importe en letra", body = Data<AmountInWords>), (status = 422, description = "Importe no válido", body = ApiError)))]
pub async fn amount_in_words(Query(query): Query<AmountQuery>) -> laravel::Result<Json<Data<AmountInWords>>> {
    let amount = query.amount().await?;

    Ok(Json(Data::new(AmountInWords {
        amount: amount.round(2).to_f64().unwrap_or_default(),
        words: amount::in_words(&amount, "PESOS", "M.N.")?,
    })))
}

#[utoipa::path(get, path = "/mx/postal-codes/{postalCode}", tag = "México", security(()), params(("postalCode" = String, Path, description = "Cinco dígitos")),
    responses((status = 200, description = "Estado, municipio y colonias", body = Data<PostalCode>), (status = 422, description = "No son cinco dígitos", body = ApiError)))]
pub async fn postal_code(Params(code): Params<String>) -> laravel::Result<Json<Data<PostalCode>>> {
    if !postal_codes::is_well_formed(&code) {
        return Err(InvalidInput::new()
            .with("postalCode", lang::get!("El código postal son cinco dígitos."))
            .into());
    }

    let found = postal_codes::lookup(&code).await?.or_abort(404)?;

    Ok(Json(Data::new(found)))
}
