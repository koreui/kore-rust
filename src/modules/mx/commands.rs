use std::path::PathBuf;

use laravel::console::{Console, clap};
use laravel::db;
use laravel::http::client;
use laravel::model::row;
use laravel::time::ToSpan;

use super::sepomex::{self, Catalog};
use crate::models::{MxPostalCode, MxState};

const CHUNK_SIZE: usize = 1000;

/// Importa el catálogo de códigos postales de SEPOMEX desde su CSV oficial.
#[derive(clap::Parser)]
#[command(name = "mx:sepomex:import")]
pub struct ImportSepomex {
    /// Ruta al CSV de SEPOMEX.
    path: Option<PathBuf>,
    /// Descárgalo de esta URL en vez de leer un archivo.
    #[arg(long)]
    url: Option<String>,
    /// Cuenta los asentamientos sin escribir nada.
    #[arg(long)]
    dry_run: bool,
}

#[laravel::console::command]
impl ImportSepomex {
    async fn handle(self, console: &mut Console) -> laravel::Result<u8> {
        let contents = match (&self.path, &self.url) {
            (Some(path), None) => tokio::fs::read(path)
                .await
                .map_err(|error| format!("No se puede leer {}: {error}.", path.display())),
            (None, Some(url)) => {
                console.info(format!("Descargando el catálogo de {url}..."));
                download(url).await?
            }
            (Some(_), Some(_)) => Err("Pasa una ruta o --url, no las dos.".to_owned()),
            (None, None) => Err("Falta la ruta al CSV de SEPOMEX (o --url). Ver docs/modules/mx.md.".to_owned()),
        };

        let catalog = match contents.and_then(|contents| sepomex::parse(contents).map_err(|error| error.to_string())) {
            Ok(catalog) => catalog,
            Err(message) => {
                console.error(message);

                return Ok(1);
            }
        };

        let summary = format!(
            "{} asentamiento(s), {} repetido(s), {} línea(s) saltada(s)",
            catalog.settlements.len(),
            catalog.repeated,
            catalog.skipped,
        );

        if self.dry_run {
            console.info(format!("Ensayo, no se escribió nada: {summary}."));

            return Ok(0);
        }

        db::transaction(async |_| save(catalog, console).await).await?;

        let total = MxPostalCode::query().count().await?;
        console.success(format!("Importado: {summary}. La tabla tiene ahora {total} fila(s)."));

        Ok(0)
    }
}

async fn download(url: &str) -> laravel::Result<Result<Vec<u8>, String>> {
    let response = client::get(url).timeout(5.minutes()).await?;

    Ok(if response.successful() {
        Ok(response.bytes().to_vec())
    } else {
        Err(format!("La descarga devolvió {}.", response.status()))
    })
}

/// No borra lo que SEPOMEX retira: una dirección guardada hace años tiene que seguir mostrándose.
async fn save(catalog: Catalog, console: &mut Console) -> laravel::Result<()> {
    MxState::seed().await?;

    let mut rows: Vec<_> = catalog
        .settlements
        .into_iter()
        .map(|(key, location)| {
            row!(MxPostalCode {
                postal_code: key.postal_code,
                settlement: key.settlement,
                settlement_type: key.settlement_type,
                municipality: location.municipality,
                city: location.city,
                state_code: location.state_code,
            })
        })
        .collect();
    let mut saved = 0;

    while !rows.is_empty() {
        let chunk: Vec<_> = rows.drain(..rows.len().min(CHUNK_SIZE)).collect();
        saved += chunk.len();

        MxPostalCode::upsert(
            chunk,
            (
                MxPostalCode::postal_code,
                MxPostalCode::settlement,
                MxPostalCode::settlement_type,
            ),
            (MxPostalCode::municipality, MxPostalCode::city, MxPostalCode::state_code),
        )
        .await?;

        if saved % (CHUNK_SIZE * 10) == 0 {
            console.info(format!("Procesados: {saved}"));
        }
    }

    Ok(())
}
