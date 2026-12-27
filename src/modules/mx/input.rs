use laravel::lang;
use laravel::numeric::Decimal;
use laravel::validation::{InvalidInput, Rule, Rules};
use serde_json::{Map, json};

/// Se lee como texto porque `Query` contesta 400 a un parámetro mal tecleado, y el contrato de la
/// API es 422.
#[laravel::query]
#[derive(utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct AmountQuery {
    amount: Option<String>,
}

impl AmountQuery {
    pub async fn amount(self) -> laravel::Result<Decimal> {
        let text = self.amount.unwrap_or_default();
        let label = lang::get!("importe");

        Rules::new()
            .field(
                "amount",
                vec![
                    Rule::required(),
                    Rule::min_value(0),
                    Rule::max_value(999_999_999_999_u64),
                ],
            )
            .label("amount", label.clone())
            .validate(&Map::from_iter([("amount".to_owned(), json!(text))]))
            .await?;

        Ok(text.parse().map_err(|_| {
            InvalidInput::new().with(
                "amount",
                lang::get!("El campo :campo no es un importe válido.", campo = label),
            )
        })?)
    }
}
