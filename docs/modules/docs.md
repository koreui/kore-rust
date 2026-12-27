# Docs

Sirve los Markdown de `docs/` en la propia aplicación.

`DOCS_ENABLED=true` lo enciende; apagado, `/docs` es un 404. Las páginas son públicas: enciéndelo sólo donde cualquiera pueda leer esos documentos.

| Ruta | Qué muestra |
|---|---|
| `/docs` | `docs/README.md` y la lista de todos los documentos |
| `/docs/{ruta}` | `docs/{ruta}.md`, por ejemplo `/docs/modules/webhooks` |

`DOCS_REPOSITORY_URL` es la dirección del repositorio en GitHub. Con ella, cada página enlaza a su fuente y los enlaces a archivos de fuera de `docs/` llevan a la rama `main`; sin ella, esos enlaces quedan como texto.

## Escribir documentos

- El primer `#` es el título de la página. Los `##` forman el índice lateral.
- Enlaza con rutas relativas (`../README.md#ancla`), como en GitHub. El visor las traduce y usa las mismas anclas.
- El HTML crudo se descarta, igual que los enlaces cuyo esquema no sea `http`, `https` o `mailto`.

## Seguridad

La ruta sólo admite letras, números, `_`, `-` y `/`, y el archivo ya resuelto tiene que seguir dentro de `docs/`, de modo que un enlace simbólico tampoco saca nada de la carpeta. La imagen de Docker copia `docs/`.

## Diferencias con kore-laravel

- Los enlaces se reescriben sobre el documento ya analizado, no con expresiones regulares: los que están escritos dentro de código no se tocan.
- La dirección del repositorio es una variable y no una constante.
