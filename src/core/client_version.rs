//! El corte por versión del cliente. Se pone ruta a ruta: el login y el listado de dispositivos
//! tienen que seguir respondiendo para que la app pueda pedir que se actualice.

use std::cmp::Ordering;

use laravel::http::{Next, Request, Response, middleware};
use laravel::lang;

use crate::config::devices::Devices;
use crate::config::toggles::toggles;
use crate::core::errors::UpgradeRequired;

/// Equivale al alias `devices.version` de kore-laravel. Quien no manda `X-App-Version` pasa: un cliente web
/// no se actualiza por una tienda. Con `DEVICES_ENABLED=false` pasan todos.
#[middleware]
pub async fn minimum_client_version(request: Request, next: Next) -> laravel::Result<Response> {
    let minimum = laravel::config().section::<Devices>().min_app_version.clone();
    let version = request.header("x-app-version").map(str::trim).unwrap_or_default();

    if toggles().devices && !version.is_empty() && !minimum.is_empty() && compare(version, &minimum).is_lt() {
        return Err(UpgradeRequired(lang::get!(
            "Tu versión :version ya no está soportada. Actualiza la aplicación a la :minimum o superior para continuar.",
            version = version,
            minimum = minimum,
        ))
        .into());
    }

    Ok(next.run(request).await)
}

/// El mismo orden que `version_compare()` de PHP, que no es semver: `1.0` es menor que `1.0.0` y
/// admite `1.0rc1` o `2.0-beta`.
fn compare(left: &str, right: &str) -> Ordering {
    let (left, right) = (parts(left), parts(right));

    for index in 0..left.len().max(right.len()) {
        let order = match (left.get(index), right.get(index)) {
            (Some(left), Some(right)) => left.cmp(right),
            // Un número de más hace mayor a la versión; una palabra, sólo si es `pl`...
            (Some(Part::Number(_)), None) => Ordering::Greater,
            (None, Some(Part::Number(_))) => Ordering::Less,
            (Some(word), None) => word.cmp(&Part::Number(0)),
            (None, Some(word)) => Part::Number(0).cmp(word),
            (None, None) => Ordering::Equal,
        };

        if order.is_ne() {
            return order;
        }
    }

    Ordering::Equal
}

/// En orden: `1.0foo` < `1.0dev` < `1.0alpha` < `1.0beta` < `1.0rc` < `1.0.0` < `1.0pl`.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    Unknown,
    Dev,
    Alpha,
    Beta,
    Candidate,
    Number(u64),
    Patch,
}

fn parts(version: &str) -> Vec<Part> {
    let mut chunks: Vec<String> = Vec::new();
    let mut previous = None;

    for character in version.chars() {
        // Se separa por signos y también al pasar de dígito a letra: `1.0rc1` es 1, 0, rc, 1...
        let kind = character.is_ascii_alphanumeric().then_some(character.is_ascii_digit());

        match chunks.last_mut() {
            Some(chunk) if kind.is_some() && kind == previous => chunk.push(character),
            _ if kind.is_some() => chunks.push(character.into()),
            _ => {}
        }

        previous = kind;
    }

    chunks.iter().map(|chunk| part(chunk)).collect()
}

fn part(chunk: &str) -> Part {
    if chunk.starts_with(|first: char| first.is_ascii_digit()) {
        return Part::Number(chunk.parse().unwrap_or(u64::MAX));
    }

    match chunk {
        _ if chunk.starts_with("dev") => Part::Dev,
        _ if chunk.starts_with('a') => Part::Alpha,
        _ if chunk.starts_with('b') => Part::Beta,
        _ if chunk.starts_with("RC") || chunk.starts_with("rc") => Part::Candidate,
        _ if chunk.starts_with('p') => Part::Patch,
        _ => Part::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_ordered_like_version_compare_does() {
        // El signo es el que devuelve PHP 8.4...
        for (left, right, expected) in [
            ("2.0.0", "2.0.0", 0),
            ("1.9.9", "2.0.0", -1),
            ("2.10.0", "2.9.0", 1),
            ("2.0", "2.0.0", -1),
            ("2.0.0.1", "2.0.0", 1),
            ("0.0.1", "0.0.0", 1),
            ("2.0.0-beta", "2.0.0", -1),
            ("2.0.0-beta.2", "2.0.0-beta.10", -1),
            ("2.0.0rc1", "2.0.0", -1),
            ("2.0.0RC1", "2.0.0beta3", 1),
            ("2.0.0-alpha", "2.0.0-dev", 1),
            ("2.0.0pl1", "2.0.0", 1),
            ("2.0.0+45", "2.0.0", 1),
            ("2.0.0-foo", "2.0.0-dev", -1),
            ("v2.0.0", "2.0.0", -1),
            ("1.0a", "1.0alpha", 0),
            ("1.0-rc.1", "1.0_rc_1", 0),
            ("2.0.0-patch", "2.0.0-1", 1),
            ("", "1.0", -1),
            ("1..2", "1.2", 0),
        ] {
            assert_eq!(compare(left, right) as i8, expected, "{left} <=> {right}");
        }
    }
}
