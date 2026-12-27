# Mx

Catálogo de códigos postales de SEPOMEX e importe en letra. El catálogo, su importación y el importe son de la librería `kore-mx-rust`; aquí están las rutas, su validación y el campo de formulario. Se enciende con `MX_ENABLED`; apagado no hay rutas ni comando, pero las tablas existen.

| Variable | Por defecto | Para qué |
| --- | --- | --- |
| `MX_ENABLED` | `false` | Toggle del módulo |
| `MX_CACHE_TTL` | `86400` | Segundos que una consulta de código postal pasa en caché |
| `MX_CACHE_STORE` | el de la aplicación | Store aparte, para vaciarlo sin tocar el resto |

| Ruta | Qué hace |
| --- | --- |
| `GET /api/v1/mx/postal-codes/{postalCode}` | Estado, municipio, ciudad y colonias. 404 si no existe, 422 si no son cinco dígitos |
| `GET /api/v1/mx/amount-in-words?amount=1234.56` | `UN MIL DOSCIENTOS TREINTA Y CUATRO PESOS 56/100 M.N.` De 0 a 999,999,999,999 |
| `GET /mx/postal-codes/{postalCode}` | La misma consulta para `PostalCodeField`, aunque `API_ENABLED` esté apagado. 60 por minuto |

Son públicas. Las respuestas correctas llevan `Cache-Control: private, max-age=3600` y `ETag`; con `If-None-Match` se contesta 304. Otra ruta obtiene lo mismo con `.middleware(cacheable(segundos))`, de `src/core/api.rs`.

## Importar el catálogo

El archivo no va en el repositorio. Se descarga en texto desde la página de Correos de México.

```bash
cargo run -- mx:sepomex:import storage/app/CPdescarga.txt
cargo run -- mx:sepomex:import --url=https://…/CPdescarga.txt --dry-run
```

- Acepta el oficial (`|`, ISO-8859-1) y las copias en coma y UTF-8.
- Repetirlo actualiza sin duplicar. No borra lo que SEPOMEX retira, para no romper direcciones guardadas.
- Rechaza un archivo con la última línea cortada o sin asentamientos.
- Escribe todo en una transacción: si falla, no queda a medias.
- Siembra los 32 estados. Para tenerlos sin el catálogo: `cargo run -- db:seed mx_states`.
- Al terminar olvida las consultas en caché. Con el store `memory`, sólo las de su propio proceso: el servidor conserva las suyas hasta `MX_CACHE_TTL`.

## Campo de código postal

```tsx
{toggles.mx && (
    <PostalCodeField
        onResolved={({ municipality, state }) => …}
        onSettlementSelected={(settlement) => …}
    />
)}
```

Consulta al completar cinco dígitos y, si sólo hay una colonia, la deja elegida.

## Diferencias con kore-laravel

- El campo consulta una ruta web propia, porque no hay Livewire que lo haga en el servidor.
- El importe se calcula con `Decimal`, no con `float`, y escribe «UN PESO» y «UN MILLÓN DE PESOS».
- La importación es una sola transacción; kore-laravel confirma por lotes.
