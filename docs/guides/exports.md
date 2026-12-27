# Exportar datos

La exportación reutiliza los filtros del listado, así que descarga lo que se ve en pantalla. Kore Rust no trae ninguna hecha.

| Formato | Con qué |
| --- | --- |
| CSV | `Download::try_stream`, sin dependencias |
| PDF | [El módulo PDF](../modules/pdf.md) |
| Excel con formato | Un crate como `rust_xlsxwriter`. Si basta con abrirlo en Excel, usa CSV |

## CSV

En `src/modules/users/export.rs`:

```rust
use laravel::http::Download;
use laravel::prelude::*;
use laravel::stream::{self, StreamExt};

use super::listing::{UserFilters, listed};
use crate::models::{User, UserPolicy};

pub async fn show(actor: Authenticated<User>, Query(filters): Query<UserFilters>) -> laravel::Result<Download> {
    actor.authorize(UserPolicy::view_any, ()).await?;

    // Sin el BOM, Excel lee mal los acentos...
    let header = stream::iter([Ok("\u{feff}Nombre,Correo\n".to_owned())]);
    let rows = listed(&filters)
        .cursor()
        .map(|row| row.map(|user| format!("{},{}\n", cell(&user.name), cell(&user.email))));

    Ok(Download::try_stream("usuarios.csv", header.chain(rows)))
}

/// Entre comillas, y sin que Excel ejecute como fórmula lo que escribió un usuario.
fn cell(value: &str) -> String {
    let formula = value.starts_with(['=', '+', '-', '@', '\t', '\r']);

    format!("\"{}{}\"", if formula { "'" } else { "" }, value.replace('"', "\"\""))
}
```

Y su ruta, antes de `/users/{user}`: `route.get("/users/export", export::show)`.

Las filas salen según se leen, sin cargar la tabla en memoria, y la conexión queda ocupada hasta el final. Si la exportación tarda minutos, hazla en un trabajo que guarde el archivo y avise.

## Qué revisar

- Autoriza: exportar es leer todo el listado.
- Elige las columnas a mano. Nunca serialices el modelo entero.
- Si depende de la licencia, comprueba `FEATURE_EXPORTS` (`src/config/features.rs`).
