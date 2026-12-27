# E2e

La suite de Playwright y las rutas que le preparan el estado: crear una cuenta, abrir sesión, mandar un aviso o leer el correo sin pasar por la interfaz.

```bash
npm run e2e                                    # compila, recrea la base y corre todo
npm run e2e -- tests/e2e/specs/users           # una parte
npm run e2e -- --headed                        # viendo el navegador
E2E_SKIP_SEED=1 npm run e2e -- --last-failed   # sin recrear la base
npm run e2e:ui                                 # el modo interactivo
npm run e2e:report                             # el último informe
```

Hace falta PostgreSQL (`docker compose up -d`). La primera vez, instala el navegador: `npx playwright install chromium`.

## Salvaguardas

Estas rutas abren sesión sin contraseña, así que sólo existen si se cumplen las tres condiciones (R51):

1. `E2E_HARNESS=true`.
2. `APP_ENV` es `e2e`, `testing` o `local`. La lista es una constante: un `.env` no la amplía.
3. El nombre de la base contiene `e2e` o `test`. Cuentan también `DB_WRITE_URL` y `DB_READ_URL`, y un `?dbname=` en la URL.

Si falta una, `src/config/e2e.rs` apaga el toggle al arrancar, las rutas no se registran y el log dice cuál falta. El mailer `e2e` tampoco existe, así que con `MAIL_MAILER=e2e` la aplicación no arranca. El seeder y `scripts/e2e-seed.sh` hacen su propia comprobación antes de borrar nada.

## Rutas

| Ruta | Qué hace |
| --- | --- |
| `GET /__e2e__/ping` | Entorno, base y número de cuentas |
| `POST /__e2e__/login-as` | Abre sesión con `email` |
| `POST /__e2e__/logout` | La cierra |
| `POST /__e2e__/users` | Crea o actualiza una cuenta: `role`, y opcionales `email`, `name`, `password`, `permissions` |
| `DELETE /__e2e__/users` | Borra la de `email` |
| `POST /__e2e__/notify` | Manda un aviso a `email`, respetando sus preferencias |
| `GET /__e2e__/mail/last?to=` | Último correo, con su código (`otp`) y sus enlaces (`links`) |
| `DELETE /__e2e__/mail` | Vacía el buzón |
| `POST /__e2e__/throttle/clear` | Vacía la caché, donde viven los límites de peticiones |
| `POST /__e2e__/command` | Corre `command`, con `arguments`, y devuelve `exit_code` y `output`. Sólo `cache:clear` y `webhooks:dispatch`: la lista es una constante de `harness.rs` |

No llevan CSRF: las llama Node, no una página.

## Entorno

`.env.e2e` se versiona y no tiene secretos; su `APP_KEY` sólo sirve aquí. `scripts/e2e-env.sh` lo carga por encima del `.env`.

| Variable | Por defecto | Qué controla |
| --- | --- | --- |
| `E2E_PORT` | 8030 | Puerto de la suite y del manual |
| `E2E_DATABASE_URL` | `kore_rust_e2e` en local | Otra base; **se borra entera** |
| `E2E_SKIP_SEED` | | Con `1`, no recrea la base |
| `E2E_MAILBOX` | `storage/logs/e2e-mail.jsonl` | Dónde escribe el mailer `e2e` |

El puerto hace de cerrojo: si está ocupado, el script se detiene antes de borrar la base.

## La suite

| Carpeta de `tests/e2e/` | Contenido |
| --- | --- |
| `specs/` | Los tests, por módulo |
| `pages/` | Page objects, que comparte el [manual](../manual/README.md) |
| `fixtures/access-map.ts` | Qué responde cada pantalla a cada perfil; genera `specs/access` |
| `fixtures/error-guard.ts` | Hace fallar el test si hubo una excepción de JavaScript, un error de consola o un 5xx |
| `support/` | Datos únicos, TOTP y autenticador WebAuthn virtual |

`test` y `expect` se importan de `fixtures`, no de Playwright:

```ts
test.describe('Usuarios', () => {
    test.use({ role: 'superadmin' }); // `page` llega con esa sesión abierta

    test('…', async ({ page, harness, asGuest }) => {
        const { email } = await harness.createUser({ role: 'Usuario' });
    });
});
```

`role` admite las cuentas de `database/seeders/e2e.rs`: `superadmin`, `editor`, `viewer` y `member`, con la contraseña `password`. `asSuperadmin`, `asViewer` y `asGuest` son otros navegadores a la vez que `page`.

Los tests corren en paralelo contra un solo servidor y una sola base. Es seguro porque cada uno abre su propia sesión, crea sus datos con nombres únicos (R39) y sale de una IP propia (`X-Forwarded-For`), así que no comparten límites de peticiones.

Qué está cubierto y qué no: [`FLUJOS.md`](../../tests/e2e/FLUJOS.md).

## Diferencias con kore-laravel

- PostgreSQL en vez de SQLite, y un servidor compilado en vez de `artisan serve`.
- El correo se lee de un buzón con un mensaje por línea, no analizando el log.
- `throttle/clear` vacía la caché entera, sin elegir claves.
- `command` es la ruta `artisan` de kore-laravel. Lanza el binario en otro proceso, porque el framework no deja llamar a un comando desde una petición.
- No hay proyecto `setup` ni sesiones guardadas en disco: abrir sesión es una petición. Compartir sesión entre tests paralelos mezclaría los avisos flash.
- El PDF del manual lo imprime Chromium, no Gotenberg.
