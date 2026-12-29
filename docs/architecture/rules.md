# Reglas de arquitectura

Vienen de las 62 reglas de kore-laravel y conservan su número. Quedan las que siguen teniendo sentido en Rust; [al final](#reglas-de-kore-laravel-que-ya-no-hacen-falta) están las que no y por qué.

Cada regla dice quién la verifica:

- **Compilador** o **clippy**: incumplirla no compila o no pasa el lint.
- **`arch:check`**: los tests de `tests/architecture.rs`. Se ejecutan con `cargo run -- arch:check [filtro]` o con `cargo test`.
- **Tests**: un test de comportamiento del archivo indicado.
- **Manual**: sólo la revisión.

## Módulos

### R1 · Un caso de uso es una función de `actions.rs`
> Verifica: manual

Recibe datos ya validados y al actor, y no sabe de HTTP. La página, la API y la consola llaman a la misma.

### R4 · Los handlers sólo traducen HTTP
> Verifica: manual · R20 y R22 cubren dos casos con `arch:check`

`pages.rs` y `api.rs` autorizan, llaman y dan forma a la respuesta.

### R5 · Un módulo no importa a otro, salvo sus eventos
> Verifica: compilador (`mod` privado) · `arch:check` (`modules_only_expose_their_events`)

Lo que un módulo ofrece a los demás es un contrato de `src/core/contracts` o un evento de `events.rs`.

### R6 · `core` y `models` no dependen de `modules`
> Verifica: `arch:check` (`core_and_models_do_not_depend_on_modules`)

### R7 · `core/contracts` contiene interfaces
> Verifica: `arch:check` (`contracts_declare_a_trait`)

Un trait y los datos que viajan por él. La implementación está en un módulo. Los contratos de una librería se importan de ella, sin copiarlos aquí.

### R9 · Un módulo se registra en `src/modules/mod.rs`
> Verifica: `arch:check` (`every_module_is_registered`)

Una carpeta sin declarar no se compila y una función `web_routes` que nadie llama no avisa.

### R10 · Un toggle apagado no expone nada
> Verifica: tests de cada módulo

Ni rutas, ni comandos programados, ni efectos de sus listeners. Las tablas y los permisos existen siempre (R60).

### R11 · Un toggle sólo existe si alguien lo lee
> Verifica: `arch:check` (`every_toggle_is_read`)

Un interruptor que no hace nada engaña a quien lo enciende. No cuenta como lectura enviarlo al navegador ni imprimirlo en `about`.

### R60 · Un toggle no cambia el catálogo de permisos
> Verifica: `arch:check` (`toggles_do_not_change_the_schema_or_the_permissions`)

Si lo cambiara, encender un módulo dejaría cuentas sin permisos que ya tenían asignados. Lo mismo vale para las migraciones.

## API

### R54 · Toda respuesta de la API usa el contrato de `core`
> Verifica: `arch:check` (`the_api_only_answers_with_the_contract`) · tests (`tests/platform.rs`)

Éxito, `{ data, meta? }` con `core::api`; error, `{ error: { code, message, details? } }`, que escribe `core::errors`.

### R63 · Toda ruta de `/api/v1` está en la especificación OpenAPI
> Verifica: tests (`tests/api_docs.rs`)

Nueva en Kore Rust. En kore-laravel la especificación se deducía del código; aquí se declara junto al handler.

## Código

### R17 · El entorno se lee en `src/config`
> Verifica: clippy (`disallowed-methods`) · `arch:check` (`the_environment_is_read_and_documented_in_one_place`)

Con `#[derive(Section)]`, y cada variable aparece en `.env.example`. Las de una librería las lee su propia sección y también van en `.env.example`: que no falte ninguna es manual.

### R18 · Sin restos de depuración
> Verifica: clippy (`dbg_macro`, `print_stdout`, `print_stderr`, `todo`)

### R20 · `abort` sólo en la capa HTTP
> Verifica: `arch:check` (`use_cases_do_not_know_about_http`)

Un caso de uso devuelve un error; el código de estado lo decide quien atiende la petición.

### R22 · Un handler no llama a servicios remotos
> Verifica: `arch:check` (`handlers_do_not_call_remote_services`)

Un tercero lento bloquearía la respuesta. Va en un trabajo, un comando o detrás de un contrato.

### R64 · Sin `unwrap`, `expect`, `panic!` ni `#[allow]` en `src`
> Verifica: clippy · `arch:check` (`lints_are_not_silenced`)

Sustituye al baseline de PHPStan (R45): no hay forma de aplazar un aviso.

## Seguridad

### R25 · La policy es el único punto de decisión
> Verifica: compilador (un `#[laravel::input]` sin `authorize`, `authenticated` o `anyone` no compila) · tests · que se use la policy: manual

`useCan()` en Vue sólo muestra u oculta.

### R26 · Nadie concede un rol ni un permiso que no tiene
> Verifica: tests (`tests/users.rs`)

Toda escritura de roles pasa por `User::can_grant`.

### R28 · Lo que envía correo tiene límite de peticiones
> Verifica: tests (`tests/auth.rs`) · el diseño: manual

Y responde lo mismo exista o no la cuenta.

### R46 · Las cabeceras de seguridad las emite la aplicación
> Verifica: tests (`tests/platform.rs`)

`src/core/security.rs`, no el proxy.

### R47 · `APP_DEBUG=true` no arranca en producción
> Verifica: tests (`tests/production.rs`)

### R48 · Producción hace copias cifradas y vigiladas
> Verifica: tests de `kore-backup-rust` y `tests/health.rs` · que se enciendan y tengan contraseña: manual, con `about`

El monitor y `/health` miran los mismos discos en los que se escribe (`BACKUP_DISKS`).

### R51 · El arnés E2E necesita toggle, entorno y base de pruebas
> Verifica: tests del módulo `e2e`

### R55 · La dirección de un archivo privado sale de `FileStore`
> Verifica: `arch:check` (`file_addresses_come_from_the_store`)

Sólo `kore-files-rust` firma direcciones: en `src/` no se firma ninguna.

### R56 · Desde la interfaz un archivo se archiva, no se borra
> Verifica: tests (`tests/files.rs`) · manual

## Datos

### R53 · Cambiar una columna repite todos sus atributos
> Verifica: manual

`.change()` sustituye la definición entera: si se omite `.nullable()`, la columna pasa a `NOT NULL`.

### R61 · Un catálogo de terceros no viaja en el repositorio
> Verifica: `arch:check` (`no_bulk_data_is_committed`)

Entra por un comando de importación. Ningún archivo de `database/` ni de `tests/` pasa de 256 KB.

## Interfaz

### R31 · La interfaz se hace con `@kore-ui/vue`
> Verifica: `arch:check` (`colors_come_from_the_theme`), los colores; el resto, manual

En `resources/js/components` sólo va lo que la librería no trae. Los colores son los tokens `kore-*`, nunca los de la paleta de Tailwind.

### R33 · El español es el idioma fuente
> Verifica: `arch:check` (`every_text_is_translated`)

Cada texto de `lang::get!`, `__()` y `t()` tiene su traducción en `lang/en.json`.

### R34 · Sin interpolar dentro de `t()`
> Verifica: `arch:check` (`texts_are_not_interpolated`)

La clave cambiaría con cada valor. Se usa `t('Hola, :name', { name })`; en Rust, `lang::get!` ya exige un literal.

### R37 · Sin `data-testid`
> Verifica: `arch:check` (`tests_use_accessible_locators`)

Si un test no encuentra un botón por su nombre, un lector de pantalla tampoco.

### R57 · Un PDF lleva dentro sus imágenes y su CSS
> Verifica: `arch:check` (`pdf_sheets_are_self_contained`)

Gotenberg no tiene por qué llegar a la aplicación.

## Tests

### R35 · Todo módulo tiene tests
> Verifica: `arch:check` (`every_module_has_tests_and_documentation`)

### R36 · Una pantalla se prueba con y sin permiso
> Verifica: manual

### R38 · Sin esperas fijas en los E2E
> Verifica: `arch:check` (`tests_use_accessible_locators`)

Se espera a un cambio visible, no a que pase el tiempo.

### R39 · Cada E2E crea sus datos
> Verifica: manual

### R52 · Toda pantalla está en el mapa de accesos de los E2E
> Verifica: manual

### R62 · Los recorridos del manual usan los page objects
> Verifica: manual

## Proyecto

### R40 · La documentación cambia con el código
> Verifica: `arch:check` (`documentation_is_linked_and_its_links_work`) · «en el mismo commit»: manual

Todo documento se alcanza desde `docs/README.md`, ningún enlace relativo está roto y las reglas que se citan existen.

### R41 · Una cifra escrita se puede comprobar
> Verifica: manual

### R42 · Toda versión tiene su sección en `CHANGELOG.md`
> Verifica: `scripts/changelog-section.sh`, desde `.github/workflows/release.yml`

Escrita a mano, con nota de migración para los proyectos derivados. Sin ella, la versión no se publica.

### R43 · Conventional Commits
> Verifica: `.githooks/commit-msg`

### R44 · Una excepción nunca la aprueba el agente
> Verifica: manual

No hay comentarios que silencien una regla. Una excepción es un cambio en `tests/architecture.rs` o en este documento, con su motivo, y lo aprueba una persona.

### R49 · Los skills están en `.agents/skills`
> Verifica: `arch:check` (`agents_share_skills_and_instructions`)

En `.claude/skills` va un enlace relativo por skill.

### R50 · `AGENTS.md` es la única guía para agentes
> Verifica: `arch:check` (`agents_share_skills_and_instructions`)

`CLAUDE.md` sólo la importa. En kore-laravel había que regenerar una desde la otra.

## Reglas de kore-laravel que ya no hacen falta

| Regla de kore-laravel | Motivo |
| --- | --- |
| R2 · Nombre de las Actions | Son funciones dentro de su módulo: el nombre no necesita prefijos |
| R3 · Lista cerrada de carpetas | Un módulo es una carpeta plana de archivos privados |
| R8 · DTOs en lugar de arrays | No hay arrays asociativos: todo es un struct |
| R12 · Un config no lee otro config | Cada sección es un struct; quien necesita dos, las pide |
| R13 · `strict_types` | Lo es el lenguaje |
| R14 · `final class` | No hay herencia |
| R15 · Type hints completos | Lo exige el compilador |
| R16 · Fechas inmutables | Lo son. Clippy prohíbe `SystemTime::now()`, que los tests no controlan |
| R19 · El actor se pasa por constructor | Es un parámetro de la función |
| R21 · `DB::table()` sólo en migraciones | Las consultas del constructor van tipadas; `db::query!` queda para lo que no expresa |
| R23 · Autorizar dentro del componente Livewire | No hay componentes de servidor; ver R25 |
| R24 · `#[Locked]` | Igual: el identificador viene de la ruta |
| R27 · Mass assignment explícito | `#[laravel::input]` sólo acepta los campos que declara |
| R29 · `down()` en las migraciones | Laravel Rust sólo migra hacia delante. Para volver atrás está la copia de seguridad |
| R30 · Sin Eloquent en Blade | Vue no tiene acceso a la base |
| R32 · Verificar las props | Las comprueba TypeScript |
| R45 · Baseline con caducidad | No hay baseline (R64) |
| R58 · Sin campo `data` en un recurso | Era un detalle de `JsonResource`; aquí el sobre es un tipo |
| R59 · El middleware en un solo array | Encadenar `.middleware()` acumula |
