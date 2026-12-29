use serde::de::value::{Error, StrDeserializer};
use serde::de::{DeserializeOwned, IntoDeserializer};

/// Las filas por página que se ofrecen en las tablas.
pub const PAGE_SIZES: [u64; 4] = [10, 25, 50, 100];
const DEFAULT: u64 = 25;

/// Lo que escribe `useTableVisit` en la dirección: `?q=ana&sort=-created_at,name&per_page=50`.
#[laravel::query]
pub struct TableQuery {
    pub q: Option<String>,
    sort: Option<String>,
    per_page: Option<u64>,
}

impl TableQuery {
    /// Una cifra que no se ofrece se ignora: nadie pide un millón de filas por la URL.
    pub fn rows(&self) -> u64 {
        self.per_page
            .filter(|rows| PAGE_SIZES.contains(rows))
            .unwrap_or(DEFAULT)
    }

    /// Los campos por los que se ordena y si van de menor a mayor. `S` es la lista cerrada: lo demás se ignora.
    fn sorts<S: DeserializeOwned>(&self) -> Vec<(S, bool)> {
        self.sort
            .iter()
            .flat_map(|sort| sort.split(','))
            .filter_map(|field| {
                let name = field.strip_prefix('-').unwrap_or(field);
                let name: StrDeserializer<'_, Error> = name.into_deserializer();

                Some((S::deserialize(name).ok()?, !field.starts_with('-')))
            })
            .collect()
    }

    /// Sin orden en la dirección, `default` de mayor a menor.
    pub fn sorts_or<S: DeserializeOwned>(&self, default: S) -> Vec<(S, bool)> {
        let sorts = self.sorts();

        if sorts.is_empty() {
            vec![(default, false)]
        } else {
            sorts
        }
    }
}
