use async_trait::async_trait;
use laravel::container::singleton;
use laravel::db;
use laravel::time::ZonedDateTime;

use crate::config::numbering::{Numbering, Reset, Series};
use crate::core::contracts::numbering::{IssuedNumber, NumberSeries};

struct DatabaseNumberSeries;

#[singleton(as = dyn NumberSeries)]
async fn database_number_series() -> laravel::Result<DatabaseNumberSeries> {
    Ok(DatabaseNumberSeries)
}

#[async_trait]
impl NumberSeries for DatabaseNumberSeries {
    /// Crear el contador y subirlo son la misma sentencia: quien llega a la vez espera en la fila
    /// hasta que termina la transacción del primero, también en la primera emisión.
    async fn next(&self, series: &str, scope: Option<&str>) -> laravel::Result<IssuedNumber> {
        let definition = definition(series);
        let now = laravel::now();
        let period = period(&definition, &now);
        let start = definition.start;

        let number: u64 = db::query!(
            "INSERT INTO number_sequences (series, scope, period, last_number, created_at, updated_at)
             VALUES ({series}, {scope}, {period}, {start}, {now}, {now})
             ON CONFLICT (series, scope, period)
             DO UPDATE SET last_number = number_sequences.last_number + 1, updated_at = excluded.updated_at
             RETURNING last_number"
        )
        .scalar()
        .await?
        .ok_or_else(|| laravel::Error::msg("number_sequences no devolvió el folio"))?;

        Ok(IssuedNumber {
            series: series.to_owned(),
            scope: scope.map(str::to_owned),
            number,
            formatted: render(&definition, number, scope, &now),
            issued_at: now.timestamp(),
        })
    }

    async fn peek(&self, series: &str, scope: Option<&str>) -> laravel::Result<u64> {
        let definition = definition(series);
        let period = period(&definition, &laravel::now());

        let last: Option<u64> = db::query!(
            "SELECT last_number FROM number_sequences
             WHERE series = {series}
               AND scope IS NOT DISTINCT FROM {scope}
               AND period IS NOT DISTINCT FROM {period}"
        )
        .scalar()
        .await?;

        Ok(last.map_or(definition.start, |last| last + 1))
    }
}

fn definition(series: &str) -> Series {
    laravel::config().section::<Numbering>().series(series)
}

fn period(series: &Series, at: &ZonedDateTime) -> Option<String> {
    match series.reset {
        Reset::Never => None,
        Reset::Yearly => Some(at.year().to_string()),
    }
}

fn render(series: &Series, number: u64, scope: Option<&str>, at: &ZonedDateTime) -> String {
    let mut formatted = String::new();
    let mut rest = series.format;

    while let Some((literal, tail)) = rest.split_once('{') {
        let Some((mark, after)) = tail.split_once('}') else {
            break;
        };

        formatted.push_str(literal);
        formatted.push_str(&match mark {
            "PREFIX" => series.prefix.to_owned(),
            "YEAR" => at.year().to_string(),
            "MONTH" => format!("{:02}", at.month()),
            "SCOPE" => scope.unwrap_or_default().to_owned(),
            "NUMBER" => number.to_string(),
            _ => match mark.strip_prefix("NUMBER:").and_then(|width| width.parse().ok()) {
                Some(width) => format!("{number:0>width$}", width = width),
                None => format!("{{{mark}}}"),
            },
        });
        rest = after;
    }

    formatted + rest
}
