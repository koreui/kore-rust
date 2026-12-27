use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reset {
    Never,
    /// Un contador por año natural, en UTC.
    Yearly,
}

#[derive(Clone, Debug)]
pub struct Series {
    /// Admite `{PREFIX}`, `{YEAR}`, `{MONTH}`, `{SCOPE}`, `{NUMBER}` y `{NUMBER:6}`.
    pub format: &'static str,
    pub prefix: &'static str,
    pub reset: Reset,
    /// Súbelo para continuar la numeración de otro sistema.
    pub start: u64,
}

impl Default for Series {
    fn default() -> Self {
        Self {
            format: "{PREFIX}-{YEAR}-{NUMBER:6}",
            prefix: "DOC",
            reset: Reset::Yearly,
            start: 1,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Numbering {
    pub series: BTreeMap<&'static str, Series>,
}

impl Numbering {
    /// Una serie sin declarar usa los valores por defecto.
    pub fn series(&self, name: &str) -> Series {
        self.series.get(name).cloned().unwrap_or_default()
    }
}

pub(super) fn numbering() -> Numbering {
    Numbering {
        series: BTreeMap::from([(
            "receipt",
            Series {
                prefix: "REC",
                ..Series::default()
            },
        )]),
    }
}
