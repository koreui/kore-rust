# Pdf

Convierte plantillas en PDF con [Gotenberg](https://gotenberg.dev). Los demás módulos usan `core::contracts::pdf::PdfRenderer`. No tiene tablas.

## Activación y variables

`PDF_ENABLED` (apagado por defecto) registra el contrato y las rutas. Gotenberg es un servicio aparte: si no responde, falla la petición del documento, no el arranque.

| Variable | Por defecto | Qué hace |
| --- | --- | --- |
| `GOTENBERG_URL` | `http://127.0.0.1:3000` | Dónde está Gotenberg |
| `GOTENBERG_USERNAME`, `GOTENBERG_PASSWORD` | | Autenticación básica, si la exige |
| `PDF_LOGO` | logotipo de la organización | Ruta relativa a `public/` |
| `PDF_SECONDARY_LOGO` | | Segundo logo |
| `PDF_FOOTER_LINES` | datos de la organización | Líneas del pie separadas por `\|` |
| `PDF_WATERMARK` | | Texto de la marca de agua. Sólo sale si el documento la pide |
| `PDF_FORMAT` | `a4` | `a4`, `letter` o `legal`; un valor desconocido equivale a `a4` |
| `PDF_MARGIN_TOP`, `_RIGHT`, `_BOTTOM`, `_LEFT` | `18`, `16`, `26`, `16` | Milímetros. En el inferior van el pie y la numeración |

La organización se lee del contrato `Settings`; si no está registrado, se usa la de fábrica.

## Uso

```rust
let document = renderer
    .render_view(
        "pdf.factura",
        json!({ "title": "Factura", "lines": lines }),
        PdfOptions {
            filename: format!("factura-{folio}"),
            document_code: Some("FA-001".to_owned()),
            watermark: true,
            ..PdfOptions::default()
        },
    )
    .await?;
```

Sin `format` o `margins`, el documento usa los configurados. La plantilla extiende `pdf/base.html`; copia la estructura de `resources/views/pdf/examples/sample.html`.

Gotenberg no alcanza los archivos de la aplicación: el CSS va en línea y las imágenes, como `data:` URI. Un logo que no existe se omite.

## Rutas

Requieren sesión y rol administrador o superadministrador:

- `GET /pdf/preview`: la hoja de ejemplo en el navegador. No necesita Gotenberg.
- `GET /pdf/preview/download`: la misma hoja convertida.

`?watermark=1` añade la marca de agua. La paginación de la vista previa es aproximada.

## Diferencias con kore-laravel

- Se llama a Gotenberg por HTTP, sin `spatie/laravel-pdf`.
- El código del documento y la marca de agua se piden en `PdfOptions`; la marca la añade el módulo.
- Las líneas del pie y los márgenes, que en kore-laravel se editaban en `config/kore-pdf.php`, son variables de entorno.
