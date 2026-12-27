---
name: ferrum-e2e-test
description: Crea o amplía un test E2E de Playwright. Úsalo cuando pidan probar un recorrido en el navegador o comprobar qué ve cada rol.
---

# Tests E2E

Sólo para lo que necesita un navegador: un recorrido completo, un diálogo, una subida. Validaciones, policies y respuestas se prueban en `tests/*.rs`, que son más rápidos.

Lee antes `docs/modules/e2e.md` y apunta el flujo en `tests/e2e/FLUJOS.md`.

1. Una pantalla nueva entra en `tests/e2e/fixtures/access-map.ts`, con lo que responde a cada perfil (R52). Eso ya prueba su acceso y su carga.
2. El spec va en `tests/e2e/specs/<módulo>/` y los localizadores en su page object de `tests/e2e/pages/`, que amplía `App`.
3. Importa `test` y `expect` de `../../fixtures`. `test.use({ role: 'viewer' })` abre `page` con esa cuenta; `asGuest`, `asViewer` y `asSuperadmin` son otros navegadores a la vez.
4. Lo que el test da por hecho se monta con `harness` (`createUser`, `loginAs`, `notify`, `mailTo`). Lo que prueba se hace por la interfaz.
5. Localiza por rol, etiqueta o texto, leyendo antes el componente. Si no se encuentra así, el arreglo es darle nombre accesible, no un `data-testid` (R37).
6. Espera a un cambio visible: `await expect(...).toBeVisible()`. Nunca `waitForTimeout` (R38). Si el texto ya estaba en pantalla, espera a la respuesta.
7. Crea los datos con `uniqueName()` y `uniqueEmail()` (R39). No modifiques las cuentas sembradas: los tests corren en paralelo.
8. Si el test provoca un error a propósito, decláralo con `errors.allow(/patrón/)`; cualquier otro lo hace fallar.
9. Repítelo antes de darlo por bueno: `npm run e2e -- tests/e2e/specs/<archivo> --repeat-each=3`.

Si falla por un error de la aplicación, corrige la aplicación, no el test.

El harness sólo existe con `E2E_HARNESS`, en un entorno de pruebas y sobre una base de pruebas (R51). No lo enciendas en otro sitio.
