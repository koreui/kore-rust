# Auth

Registro, sesión, recuperación de contraseña, verificación de correo, 2FA, códigos por correo, perfil, dashboard, passkeys, login social, invitaciones y tokens de la API.

## Variables

| Variable | Por defecto | Efecto |
| --- | --- | --- |
| `AUTH_2FA_ENABLED` | `true` | Gestión del 2FA y reto al entrar. Apagado, se entra sólo con la contraseña aunque la cuenta tenga 2FA guardado |
| `AUTH_MAGIC_LINKS` | `true` | `/magic-link` y su botón en el login |
| `AUTH_PASSKEYS` | `true` | Entrar con passkey y `/user/passkeys` |
| `PASSKEYS_USER_HANDLE_SECRET` | `APP_KEY` | Identifica a cada usuario ante el autenticador. Si cambia, las passkeys registradas dejan de servir: fíjalo antes de rotar `APP_KEY` |
| `AUTH_SOCIAL_LOGIN` | `false` | Login social; además hay que encender cada proveedor |
| `SOCIAL_GOOGLE`, `SOCIAL_GITHUB` | `false` | Cada proveedor, con sus `*_CLIENT_ID` y `*_CLIENT_SECRET` |
| `AUTH_INVITATIONS` | `false` | Registro sólo con código, y el estado de la cuenta decide quién entra |
| `API_ENABLED` | `true` | Todas las rutas de la API |
| `API_TOKEN_EXPIRES_MINUTES` | `43200` | Caducidad de los tokens; `0` los emite sin caducidad |
| `API_AUTH_RATE_LIMIT` | `5` | Peticiones por minuto a `login` y `refresh` |

## Rutas web

| Ruta | Uso |
| --- | --- |
| `GET/POST /login`, `POST /logout` | Sesión. 5 intentos por minuto por correo e IP |
| `GET/POST /register` | Alta con rol `Usuario` (o el del código de invitación) y correo sin verificar |
| `GET/POST /forgot-password`, `GET /reset-password/{token}`, `POST /reset-password` | Recuperar contraseña |
| `GET /email/verify`, `GET /email/verify/{id}/{hash}`, `POST /email/verification-notification` | Verificar correo |
| `GET/POST /user/confirm-password` | Confirmar contraseña (vale 3 horas) |
| `GET /user/profile`, `PUT /user/profile-information`, `PUT /user/password` | Perfil y contraseña |
| `GET/POST/DELETE /user/two-factor-authentication`, `POST /user/confirmed-two-factor-authentication`, `POST /user/two-factor-recovery-codes` | Gestión del 2FA; exige confirmar la contraseña |
| `GET/POST /two-factor-challenge` | Reto; acepta el código de la aplicación o uno de recuperación |
| `GET/POST /magic-link`, `POST /magic-link/verify` | Código por correo |
| `GET /passkeys/login/options`, `POST /passkeys/login` | Entrar con passkey |
| `GET /passkeys/confirm/options`, `POST /passkeys/confirm` | Confirmar la identidad con passkey en lugar de la contraseña |
| `GET/POST /user/passkeys`, `GET /user/passkeys/options`, `DELETE /user/passkeys/{passkey}` | Gestión de passkeys; exige correo verificado y contraseña confirmada |
| `GET /auth/{provider}/redirect`, `GET /auth/{provider}/callback` | Login social |
| `GET /invitations`, `GET /invitations/create`, `POST /invitations`, `DELETE /invitations/{id}` | Códigos de invitación; exige `invitations.manage` |
| `GET /account/pending` | Pantalla de espera de una cuenta sin activar |
| `GET /dashboard` | Exige `dashboard.view` |
| `GET /dev/switch-account`, `POST /dev/switch-account/{user}` | Selector de cuentas; 404 si no es `APP_ENV=local` |

## API

Bajo `/api/v1`: `POST /auth/login`, `POST /auth/refresh`, `POST /auth/logout`, `POST /auth/logout-all`, `GET /auth/me` y su gemela `GET /user`.

`login` recibe `email`, `password`, `device_name` y, opcionales, `device_id`, `platform` (`ios`, `android`, `web`, `cli`) y `app_version`. `login` y `refresh` responden 201 con `{ token, token_type, expires_at, user }`.

- Los scopes son los permisos efectivos al emitir. Sin `.scopes()`, el framework concede todos: los tokens se emiten sólo con `tokens::issue`.
- Una cuenta con 2FA recibe 403 `two_factor_required`: no hay reto por API.
- Cambiar el rol, los permisos o la contraseña retira todos los tokens de la cuenta (`listeners.rs`), venga el cambio de donde venga. También al rehacer el hash tras subir `BCRYPT_ROUNDS`.
- Se publican `ApiTokenIssued` y `ApiTokenRevoked` (`logout`, `logout_all`, `refresh`, `permissions_changed`, `password_changed`).

## Código por correo

Seis dígitos, un solo uso, 2 minutos, y sólo en el navegador (IP y `User-Agent`) que lo pidió. Cinco envíos cada 5 minutos por correo e IP; cinco intentos por minuto por correo. La respuesta es la misma exista o no la cuenta. Se guarda cifrado en `one_time_passwords`.

## Cuentas de demostración

`laravel db:seed` crea `superadmin@`, `admin@` y `user@example.com` con la contraseña `password`. Se puede repetir y se niega a correr en producción. El selector sólo entra en cuentas de dominios reservados (`.test`, `example.com`…).

## Passkeys

Las firmas las comprueba `webauthn-rs` (MPL-2.0, sin OpenSSL); en el navegador se usa `@laravel/passkeys`, el cliente oficial, y por eso las URL y las respuestas son las de kore-laravel. `webauthn.rs` decide el dominio y el identificador del usuario; `passkeys.rs`, el resto.

- El dominio y el origen salen de `APP_URL`. Tiene que ser un dominio (`localhost` vale, `127.0.0.1` no) y coincidir con el que se abre en el navegador; cambiarlo inutiliza las passkeys.
- Cada reto vive en la sesión y se borra al responderlo.
- Entrar con passkey no pide el 2FA: ya exige el dispositivo y desbloquearlo.
- Se guarda la clave pública y el contador de firmas. El nombre del autenticador (iCloud, 1Password…) sale de una tabla copiada de `laravel/passkeys` y es sólo informativo.
- La passkey de otro es un 404, también para un superadministrador.

## Login social

Sólo se acepta un correo que el proveedor da por verificado; sin él se vuelve al login con un aviso. Se busca la cuenta por proveedor e identificador y, si no la hay, por correo, y se vincula. Vincular una cuenta con el correo sin verificar anula su contraseña: pudo ponerla otro. Una cuenta con 2FA pasa por el reto. Con `AUTH_INVITATIONS`, una cuenta nueva nace `pending`.

## Invitaciones y estado de la cuenta

Con `AUTH_INVITATIONS=true`, el registro pide un código, que decide el rol y deja la cuenta activa. El canje bloquea la fila del código dentro de la transacción que crea la cuenta, así que dos registros simultáneos no pasan del límite. Revocar es adelantar la caducidad; quien ya se registró conserva su cuenta. Nadie reparte un rol con permisos que no tiene.

| Estado | Web | API |
| --- | --- | --- |
| `active` | Entra | Entra |
| `pending` | A `/account/pending` | 403 `account_not_active` |
| `suspended` | Se cierra la sesión y vuelve al login con el motivo | 403 `account_not_active` |

La comprobación va en los grupos `web` y `api`, y una ruta nueva nace cerrada: `FREE_PATHS`, en `account.rs`, lista lo que una cuenta no activa puede usar (sesión, perfil propio, 2FA). El estado se cambia al editar el usuario ([`users.md`](users.md)). Cada activación publica `AccountActivated`.

`invitations:prune [--days=90] [--dry-run]` borra los códigos caducados hace más de 90 días, cada noche a las 04:45. Los que no caducan se conservan.

## Diferencias con kore-laravel

| kore-laravel | Kore Rust | Motivo |
| --- | --- | --- |
| El código por correo entra sin pedir el 2FA | Lleva al reto | El correo es un solo factor |
| El código se guarda en claro | Cifrado con `APP_KEY` | Una copia de la base no debe servir para entrar |
| `/magic-link` se abre con sesión iniciada | Lleva al dashboard | Como el resto de pantallas de acceso |
| `/forgot-password` usa la respuesta por defecto de Fortify, que da error si el correo no existe | Responde lo mismo | Lo hace el framework |
| El dashboard no comprueba permisos | Exige `dashboard.view` | Todos los roles lo tienen |
| 419 al fallar el CSRF | 403 con `X-CSRF-Error` para JSON | Es el código de Laravel Rust. En el navegador se vuelve igual al login con un aviso |
| Con el 2FA apagado no existe la ruta del reto | `GET /two-factor-challenge` responde 404 | El framework no arranca sin esa página |
| El selector no se registra fuera de local | Se registra y responde 404 | Al componer las rutas aún no hay `laravel::config()` |
| `kore:regenerate-permissions` | No existe | Los permisos salen de los enums `Role` y `Permission`: no hay tablas que sincronizar |
| Sin pantallas de perfil ni de 2FA | Las tiene | kore-laravel sólo publicaba los endpoints |
| El login social vincula por correo sin mirar si está verificado, y no pide el 2FA | Exige correo verificado y pide el 2FA | Con un correo sin verificar se podría entrar en la cuenta de otro |
| El login social no guarda el proveedor | `users.provider` y `provider_id` | Quien cambia de correo en Google sigue entrando en su cuenta |
| Con las invitaciones apagadas no existe `invitations:prune` | Existe y falla con un aviso | Los comandos se registran al compilar |
| Las rutas libres de una cuenta no activa van por nombre | Por ruta | Las rutas no tienen nombre |
