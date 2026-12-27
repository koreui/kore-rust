use std::collections::{BTreeMap, HashMap};

/// El catálogo de SEPOMEX, ya sin repetidos.
#[derive(Default)]
pub struct Catalog {
    pub settlements: BTreeMap<Key, Location>,
    pub repeated: usize,
    pub skipped: usize,
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub struct Key {
    pub postal_code: String,
    pub settlement: String,
    pub settlement_type: String,
}

pub struct Location {
    pub municipality: String,
    pub city: Option<String>,
    pub state_code: String,
}

#[derive(Debug, thiserror::Error)]
pub enum InvalidCatalog {
    #[error("No se encontró la cabecera de SEPOMEX: falta d_codigo.")]
    MissingHeader,
    #[error("Al CSV le faltan columnas de SEPOMEX: {0}.")]
    MissingColumns(String),
}

const REQUIRED_COLUMNS: [&str; 5] = ["d_codigo", "d_asenta", "d_tipo_asenta", "d_mnpio", "c_estado"];

/// Admite el archivo oficial (`|`, ISO-8859-1) y las copias convertidas a coma y UTF-8.
pub fn parse(contents: Vec<u8>) -> Result<Catalog, InvalidCatalog> {
    let text = decode(contents);
    // El oficial trae una línea de aviso antes de la cabecera.
    let mut lines = text
        .lines()
        .skip_while(|line| !line.to_lowercase().contains("d_codigo"));
    let header = lines.next().ok_or(InvalidCatalog::MissingHeader)?;
    let delimiter = if header.matches('|').count() > header.matches(',').count() {
        b'|'
    } else {
        b','
    };
    let columns: HashMap<String, usize> = split(header, delimiter)
        .iter()
        .enumerate()
        .map(|(index, name)| (name.trim().to_lowercase(), index))
        .collect();
    let missing: Vec<_> = REQUIRED_COLUMNS
        .into_iter()
        .filter(|&column| !columns.contains_key(column))
        .collect();

    if !missing.is_empty() {
        return Err(InvalidCatalog::MissingColumns(missing.join(", ")));
    }

    let mut catalog = Catalog::default();

    for line in lines {
        match settlement(&split(line, delimiter), &columns) {
            Some((key, location)) => {
                if catalog.settlements.insert(key, location).is_some() {
                    catalog.repeated += 1;
                }
            }
            None => catalog.skipped += 1,
        }
    }

    Ok(catalog)
}

/// Cada byte de ISO-8859-1 es el carácter Unicode con ese número.
fn decode(contents: Vec<u8>) -> String {
    match String::from_utf8(contents) {
        Ok(text) => text.trim_start_matches('\u{feff}').to_owned(),
        Err(error) => error.into_bytes().into_iter().map(char::from).collect(),
    }
}

/// Línea a línea, para que unas comillas sin cerrar no se traguen el resto del archivo.
fn split(line: &str, delimiter: u8) -> csv::StringRecord {
    csv::ReaderBuilder::new()
        .has_headers(false)
        .delimiter(delimiter)
        .buffer_capacity(512)
        .from_reader(line.as_bytes())
        .into_records()
        .next()
        .and_then(Result::ok)
        .unwrap_or_default()
}

fn settlement(record: &csv::StringRecord, columns: &HashMap<String, usize>) -> Option<(Key, Location)> {
    let get = |column: &str| {
        columns
            .get(column)
            .and_then(|&index| record.get(index))
            .map(str::trim)
            .filter(|value| !value.is_empty())
    };

    // Una hoja de cálculo convierte 01000 en 1000: aquí sí se reponen los ceros.
    let postal_code = format!("{:0>5}", get("d_codigo")?);
    let state_code = format!("{:0>2}", get("c_estado")?);
    let is_code = |code: &str, length| code.len() == length && code.bytes().all(|byte| byte.is_ascii_digit());

    if !is_code(&postal_code, 5) || !is_code(&state_code, 2) || !("01"..="32").contains(&state_code.as_str()) {
        return None;
    }

    Some((
        Key {
            postal_code,
            settlement: get("d_asenta")?.to_owned(),
            settlement_type: get("d_tipo_asenta").unwrap_or("Colonia").to_owned(),
        },
        Location {
            municipality: get("d_mnpio")?.to_owned(),
            city: get("d_ciudad").map(str::to_owned),
            state_code,
        },
    ))
}
