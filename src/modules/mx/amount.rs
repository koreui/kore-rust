//! El importe en letra de un documento mexicano: «UN MIL DOSCIENTOS PESOS 56/100 M.N.».
//!
//! Los millares llevan siempre su «UN»: un hueco delante de «MIL» permitiría alterar el importe.

use laravel::numeric::Decimal;

const MAX_UNITS: usize = 999_999_999_999;

const UP_TO_TWENTY_NINE: [&str; 30] = [
    "CERO",
    "UN",
    "DOS",
    "TRES",
    "CUATRO",
    "CINCO",
    "SEIS",
    "SIETE",
    "OCHO",
    "NUEVE",
    "DIEZ",
    "ONCE",
    "DOCE",
    "TRECE",
    "CATORCE",
    "QUINCE",
    "DIECISÉIS",
    "DIECISIETE",
    "DIECIOCHO",
    "DIECINUEVE",
    "VEINTE",
    "VEINTIÚN",
    "VEINTIDÓS",
    "VEINTITRÉS",
    "VEINTICUATRO",
    "VEINTICINCO",
    "VEINTISÉIS",
    "VEINTISIETE",
    "VEINTIOCHO",
    "VEINTINUEVE",
];

const TENS: [&str; 10] = [
    "",
    "DIEZ",
    "VEINTE",
    "TREINTA",
    "CUARENTA",
    "CINCUENTA",
    "SESENTA",
    "SETENTA",
    "OCHENTA",
    "NOVENTA",
];

const HUNDREDS: [&str; 10] = [
    "",
    "CIENTO",
    "DOSCIENTOS",
    "TRESCIENTOS",
    "CUATROCIENTOS",
    "QUINIENTOS",
    "SEISCIENTOS",
    "SETECIENTOS",
    "OCHOCIENTOS",
    "NOVECIENTOS",
];

#[derive(Debug, thiserror::Error)]
#[error("El importe en letra va de 0 a {MAX_UNITS} y recibió {0}")]
pub struct OutOfRange(Decimal);

/// La moneda sale tal cual: para el singular, pasa `"PESO"`.
pub fn in_words(amount: &Decimal, currency: &str, suffix: &str) -> Result<String, OutOfRange> {
    let cents = (amount.round(2) * Decimal::from(100))
        .to_i64()
        .and_then(|cents| usize::try_from(cents).ok())
        .filter(|cents| cents / 100 <= MAX_UNITS)
        .ok_or_else(|| OutOfRange(amount.clone()))?;

    let words = format!("{} {currency} {:02}/100 {suffix}", spell(cents / 100), cents % 100);

    Ok(words.trim_end().to_owned())
}

fn spell(number: usize) -> String {
    match number {
        0..30 => UP_TO_TWENTY_NINE[number].to_owned(),
        30..100 => match number % 10 {
            0 => TENS[number / 10].to_owned(),
            unit => format!("{} Y {}", TENS[number / 10], UP_TO_TWENTY_NINE[unit]),
        },
        100 => "CIEN".to_owned(),
        101..1_000 => followed_by(HUNDREDS[number / 100].to_owned(), number % 100),
        1_000..1_000_000 => followed_by(format!("{} MIL", spell(number / 1_000)), number % 1_000),
        1_000_000..2_000_000 => followed_by("UN MILLÓN".to_owned(), number % 1_000_000),
        _ => followed_by(format!("{} MILLONES", spell(number / 1_000_000)), number % 1_000_000),
    }
}

fn followed_by(words: String, rest: usize) -> String {
    match rest {
        0 => words,
        rest => format!("{words} {}", spell(rest)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pesos(amount: &str) -> String {
        in_words(&amount.parse().expect("a decimal"), "PESOS", "M.N.").expect("in range")
    }

    #[test]
    fn spells_every_scale() {
        for (amount, words) in [
            ("0", "CERO PESOS 00/100"),
            ("0.5", "CERO PESOS 50/100"),
            ("0.99", "CERO PESOS 99/100"),
            ("1", "UN PESOS 00/100"),
            ("2", "DOS PESOS 00/100"),
            ("15", "QUINCE PESOS 00/100"),
            ("16", "DIECISÉIS PESOS 00/100"),
            ("20", "VEINTE PESOS 00/100"),
            ("21", "VEINTIÚN PESOS 00/100"),
            ("22", "VEINTIDÓS PESOS 00/100"),
            ("29", "VEINTINUEVE PESOS 00/100"),
            ("30", "TREINTA PESOS 00/100"),
            ("31", "TREINTA Y UN PESOS 00/100"),
            ("99", "NOVENTA Y NUEVE PESOS 00/100"),
            ("100", "CIEN PESOS 00/100"),
            ("101", "CIENTO UN PESOS 00/100"),
            ("115", "CIENTO QUINCE PESOS 00/100"),
            ("200", "DOSCIENTOS PESOS 00/100"),
            ("500", "QUINIENTOS PESOS 00/100"),
            ("999", "NOVECIENTOS NOVENTA Y NUEVE PESOS 00/100"),
            ("1000", "UN MIL PESOS 00/100"),
            ("1001", "UN MIL UN PESOS 00/100"),
            ("1234.56", "UN MIL DOSCIENTOS TREINTA Y CUATRO PESOS 56/100"),
            ("15000", "QUINCE MIL PESOS 00/100"),
            ("21000", "VEINTIÚN MIL PESOS 00/100"),
            ("100000", "CIEN MIL PESOS 00/100"),
            (
                "999999",
                "NOVECIENTOS NOVENTA Y NUEVE MIL NOVECIENTOS NOVENTA Y NUEVE PESOS 00/100",
            ),
            ("1000000", "UN MILLÓN PESOS 00/100"),
            ("1000001", "UN MILLÓN UN PESOS 00/100"),
            ("2000000", "DOS MILLONES PESOS 00/100"),
            ("21000000", "VEINTIÚN MILLONES PESOS 00/100"),
            ("1000000000", "UN MIL MILLONES PESOS 00/100"),
            (
                "999999999.99",
                "NOVECIENTOS NOVENTA Y NUEVE MILLONES NOVECIENTOS NOVENTA Y NUEVE MIL \
                 NOVECIENTOS NOVENTA Y NUEVE PESOS 99/100",
            ),
        ] {
            assert_eq!(pesos(amount), format!("{words} M.N."), "{amount}");
        }
    }

    #[test]
    fn rounds_half_a_cent_up() {
        assert!(pesos("1234.567").ends_with("57/100 M.N."));
        assert!(pesos("1.005").ends_with("01/100 M.N."));
        assert_eq!(pesos("0.999"), "UN PESOS 00/100 M.N.");
    }

    #[test]
    fn the_caller_chooses_currency_and_suffix() -> Result<(), OutOfRange> {
        let hundred = Decimal::from(100);

        assert_eq!(in_words(&Decimal::from(1), "PESO", "M.N.")?, "UN PESO 00/100 M.N.");
        assert_eq!(in_words(&hundred, "DÓLARES", "USD")?, "CIEN DÓLARES 00/100 USD");
        assert_eq!(in_words(&hundred, "PESOS", "")?, "CIEN PESOS 00/100");

        Ok(())
    }

    #[test]
    fn rejects_what_it_cannot_name() {
        for amount in ["-1", "1000000000000", "99999999999999999999999"] {
            let amount = amount.parse().expect("a decimal");

            assert!(in_words(&amount, "PESOS", "M.N.").is_err());
        }
    }
}
