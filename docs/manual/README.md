# Manual de usuario

Las guías se generan recorriendo la aplicación con el navegador: cada paso lleva su captura. Si una pantalla cambia y el recorrido ya no la encuentra, la generación falla en vez de publicar una captura vieja.

```bash
npm run manual                  # guías, capturas y PDF
npm run manual -- 01-usuarios   # una sola guía
npm run manual:pdf              # sólo el PDF, con las guías que ya hay
```

En esta carpeta quedan `NN-tema.md`, `images/`, `manual.html` y `manual.pdf`. Sólo se versiona este archivo. En GitHub, el workflow **Manual** los genera a petición y los deja como artefacto.

Usa el entorno, la base y el puerto de la suite E2E ([`../modules/e2e.md`](../modules/e2e.md)): borra `kore_rust_e2e` y no puede correr a la vez que ella. El PDF lo imprime el Chromium de Playwright, así que no hace falta Gotenberg.

## Guías

| Archivo | Para quién |
| --- | --- |
| `01-usuarios` | Quien administra las cuentas |

## Escribir una guía

Copia `tests/e2e/manual/01-usuarios.guide.ts` y añádela a la tabla de arriba.

- `guide.chapter(título, entradilla)` abre un apartado.
- `guide.step(título, texto, acción, opciones)` hace algo y fotografía el resultado.
- `guide.press(título, texto, elemento, opciones)` fotografía con el elemento recuadrado y después lo pulsa.
- Opciones: `fullPage`, `crop` (sólo un elemento) y `note` (aclaración bajo la captura).

Usa los page objects de `tests/e2e/pages` (R62), nombres ficticios y correos `.test`. Lo lee quien usa la aplicación: sin términos técnicos.
