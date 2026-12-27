# Flujos

Qué se puede hacer en Kore Rust y qué spec de `specs/` lo prueba. Apunta aquí un flujo antes de escribir su spec. Una pantalla nueva se añade a `fixtures/access-map.ts`, que prueba su acceso y su carga con cada perfil.

Lo marcado con «—» no tiene E2E; se dice dónde se prueba, si es en otro sitio.

## Entrar y salir

| Flujo | Spec |
| --- | --- |
| Entrar con contraseña, credenciales incorrectas, demasiados intentos | `auth/login` |
| Cerrar sesión, volver a la pantalla que se pedía, mantener la sesión | `auth/login` |
| Registrarse y verificar el correo con el enlace; pedir otro | `auth/register` |
| Rechazos del registro: contraseña corta, confirmación distinta, correo repetido | `auth/register` |
| Recuperar la contraseña con el enlace del correo | `auth/forgot-password` |
| Entrar con un código por correo; código incorrecto; correo sin cuenta | `auth/magic-link` |
| Crear, repartir, agotar y revocar un código de invitación | `auth/invitations` |
| Confirmar la contraseña antes de una pantalla protegida | `auth/passkeys` |
| Entrar con Google o GitHub | — Depende de un servicio externo: `tests/social.rs` |

## Cuenta propia

| Flujo | Spec |
| --- | --- |
| Registrar una passkey, entrar con ella y eliminarla; rechazo del autenticador | `auth/passkeys` |
| Activar 2FA, entrar con código y con código de recuperación, renovarlos, desactivar | `auth/two-factor` |
| Cambiar nombre, correo y contraseña; cierre de las otras sesiones | `account/profile` |
| Cambiar de tema, buscar con ⌘K, contraer el menú, menú en teléfono | `layout/layout` |

## Usuarios

| Flujo | Spec |
| --- | --- |
| Listar, buscar, filtrar por rol y ordenar; los superadministradores no salen | `users/index` |
| Paginar, elegir filas por página y ocultar columnas | `layout/tables` |
| Crear, con validación, rol y permisos directos que surten efecto | `users/create` |
| No conceder un rol ni un permiso que no se tiene | `users/create` |
| Editar sin tocar la contraseña | `users/edit` |
| Eliminar con confirmación; acciones según el permiso | `users/delete` |
| Suspender y activar una cuenta | `users/account-status` |
| Subir, ver y quitar la foto; rechazo de lo que no es una imagen | `users/avatar` |
| Dashboard según los permisos | `users/dashboard` |

## Notificaciones

| Flujo | Spec |
| --- | --- |
| Leer un aviso, marcar todos, filtrar, abrirlo desde la campana | `notifications/inbox` |
| Ver sólo la bandeja propia | `notifications/inbox` |
| Apagar un canal por categoría y que deje de llegar | `notifications/preferences` |
| Aviso por correo | — `tests/notifications.rs` |

## Instalación e integraciones

| Flujo | Spec |
| --- | --- |
| Cambiar y restablecer el nombre de la organización | `platform/settings` |
| Subir el logo de la organización | — |
| Comprobaciones de salud, referencia de la API, sesión del navegador en la API | `platform/operations` |
| Crear un webhook, ver su secreto una vez, rotarlo, apagarlo y eliminarlo | `webhooks/webhooks` |
| Rechazo de destinos de la red interna | `webhooks/webhooks` |
| Reencolar una entrega agotada | — `tests/webhooks.rs` |

## Público

| Flujo | Spec |
| --- | --- |
| Portada, con y sin sesión; `/up`; página de error | `smoke/landing` |
| Leer la documentación y moverse por ella; rutas que intentan salir de `docs/` | `docs/docs` |

## Transversal

| Flujo | Spec |
| --- | --- |
| Qué responde cada pantalla a cada perfil | `access/rbac` |
| Cada pantalla permitida carga con su título y sin textos a medio traducir | `access/smoke` |
| Ninguna pantalla lanza errores de JavaScript ni 5xx | `fixtures/error-guard.ts`, en todos |
| El harness apunta a una base de pruebas, prepara cuentas y corre comandos | `harness/harness` |
