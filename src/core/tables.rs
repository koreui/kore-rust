/// Las filas por página que se ofrecen en las tablas.
pub const PAGE_SIZES: [u64; 4] = [10, 25, 50, 100];
const DEFAULT: u64 = 25;

#[laravel::query]
pub struct PageSize {
    per_page: Option<u64>,
}

impl PageSize {
    /// Una cifra que no se ofrece se ignora: nadie pide un millón de filas por la URL.
    pub fn rows(&self) -> u64 {
        self.per_page
            .filter(|rows| PAGE_SIZES.contains(rows))
            .unwrap_or(DEFAULT)
    }
}
