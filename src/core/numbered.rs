use async_trait::async_trait;
use laravel::{db, lang};

use crate::core::contracts::numbering::{IssuedNumber, NumberSeries};
use crate::core::errors::Conflict;

/// Un documento con folio: se emite una vez y no se reemite. Si hay que anularlo, se cancela y se
/// emite otro documento.
#[async_trait]
pub trait HasIssuedNumber: Send {
    fn number(&self) -> Option<&str>;

    /// Guarda en la fila del documento el folio (`issued.formatted`) y su fecha.
    async fn save_number(&mut self, issued: &IssuedNumber) -> laravel::Result<()>;

    fn has_issued_number(&self) -> bool {
        self.number().is_some_and(|number| !number.is_empty())
    }

    /// Llámalo dentro de la transacción que crea el documento: si se revierte, el folio también.
    async fn issue_number(&mut self, series: &str, scope: Option<&str>) -> laravel::Result<IssuedNumber> {
        if self.has_issued_number() {
            return Err(Conflict(lang::get!("Este documento ya tiene folio y un folio no se reemite.")).into());
        }

        let numbers = laravel::resolve::<dyn NumberSeries>().await?;

        db::transaction(async |_| {
            let issued = numbers.next(series, scope).await?;
            self.save_number(&issued).await?;

            Ok(issued)
        })
        .await
    }
}
