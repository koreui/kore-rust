# Decisiones

Punto de partida: `kore-laravel` (Laravel 13, Livewire, 62 reglas de arquitectura). Se conservan sus ideas cuando siguen aportando y se descarta lo que el lenguaje o el framework ya resuelven.

## Qué cambia

| En kore-laravel | En Kore Rust | Motivo |
| --- | --- | --- |
| Livewire + kore-ui | Inertia + Vue 3 + `@kore-ui/vue` | No hay Livewire; Inertia es la vía oficial de Laravel Rust. La interfaz es la misma: `@kore-ui/vue` es kore-ui para Vue. El proyecto nuevo de Laravel Rust trae React: lo que venga de él hay que pasarlo a Vue |
| Roles y permisos en tablas (spatie) | Enums `Role` y `Permission` | Un permiso mal escrito no compila y TypeScript recibe los mismos tipos |
| Una clase Action por caso de uso | Funciones en `actions.rs` | Sin contenedor que resolver, la clase no aporta nada |
| DTO, Form Request y Form de Livewire | Un struct `#[laravel::input]` | Valida, autoriza y tipa a la vez |
| Test que vigila los imports entre módulos | `mod` privado | Lo impide el compilador |
| PHPStan, Rector y reglas de tipado | Compilador y clippy | Ya son parte del lenguaje |
| `config/kore-app.php` y un proveedor por toggle | Un struct `Toggles` | Uno mal escrito no compila y `arch:check` avisa si nadie lo lee |
| Octane, PHP-FPM y extensiones | Un binario | El mismo sirve la web, las colas y las migraciones |

De las 62 reglas quedan las que siguen teniendo sentido, con quién verifica cada una: [`architecture/rules.md`](architecture/rules.md).

## Librerías propias

Lo que no depende de `User`, de los permisos ni de la interfaz de Kore Rust se extrajo a `kore-rust-libs`, para usarlo en proyectos que no parten de este boilerplate y corregirlo una sola vez. A cambio, un proyecto derivado ya no puede retocar ese código en su copia: lo cambia en la librería o deja de usarla. La lista está en la [visión general](architecture/overview.md#librerías).

## Qué se conserva

- Módulos por dominio, con el núcleo sin depender de ellos.
- La policy como único punto de decisión.
- Nadie concede un rol ni un permiso que no tiene.
- El superadministrador no se lista ni se asigna desde la interfaz: `users:promote`.
- Contrato único de errores de la API.
- Cabeceras de seguridad emitidas por la aplicación y `APP_DEBUG` bloqueado en producción.
- Español como idioma de la interfaz.

## Qué se comporta distinto

- **Códigos por correo y login social** piden el 2FA de la cuenta. El social exige además que el proveedor haya verificado el correo y, al vincular una cuenta sin verificar, retira su contraseña, su 2FA y sus passkeys.
- **Dispositivos:** renovar el token conserva el dispositivo, y volver a entrar desde él revoca el token anterior.
- **Correo y push de los avisos** salen por la cola.
- **Categorías de avisos y features** son enums, no configuración.
- **HTML, SVG y XML** se descargan en vez de abrirse: podrían ejecutar scripts en el dominio.
- **Contraseñas:** 10 caracteres con letras y números en todas partes.
- **CSP** bloquea desde el principio; `CSP_REPORT_ONLY` la deja en sólo aviso.
- **Nadie edita ni borra** a quien tiene más permisos que él.
- **Inquilinos:** el filtro se escribe, `Modelo::scoped()`. No hay global scopes.
- **Rendimiento:** trazas de OpenTelemetry en lugar del panel de Pulse.
- **Sin nginx:** el binario sirve la web. Detrás de un proxy hay que rellenar `TRUSTED_PROXIES`.

## Coste asumido

- **Roles fijos en código.** Como en kore-laravel, no se crean roles desde la interfaz; para casos sueltos están los permisos directos por usuario. Si un proyecto necesita roles editables, harán falta tablas.
- **Framework en beta.** La guía válida es la de la versión instalada, no la del repositorio, que va por delante. El skill `writing-laravel-rust-apps` indica dónde está.
