# Kore Rust

Boilerplate de [Laravel Rust](https://laravel.com/rust/docs) con cuentas, permisos, API REST y módulos que se encienden por proyecto. Monolito modular con Inertia, Vue, TypeScript, Tailwind, [kore-ui](https://github.com/koreui/kore-ui-vue) y PostgreSQL.

> Laravel Rust está en beta (0.7). Cada versión menor puede traer cambios incompatibles.

## Arrancar

Requiere Rust 1.99, Node 24, Docker y el [CLI de Laravel](https://laravel.com/rust/docs/installation).

```bash
cp .env.example .env
docker compose up -d
npm install
cargo run -- key:generate
cargo run -- migrate --seed
npm run dev
```

Abre <http://localhost:8000>. El seeder crea `superadmin@`, `admin@` y `user@example.com`, con la contraseña `password`; en local, `/dev/switch-account` cambia entre ellas.

## Qué incluye

Las mismas funciones que kore-laravel, resueltas a la manera de Rust. En qué se aparta: [`docs/decisiones.md`](docs/decisiones.md).

- **Cuentas:** registro, contraseñas, verificación de correo, 2FA, passkeys, códigos por correo, Google y GitHub, invitaciones y estado de la cuenta.
- **Usuarios:** roles y permisos como enums exportados a TypeScript, en web y API, con registro de actividad.
- **API `/api/v1`:** tokens por dispositivo, errores con un `code` estable y OpenAPI en `/api/docs`.
- **Módulos con toggle:** archivos, PDF, notificaciones, dispositivos, webhooks, catálogos de México, visor de documentación e inquilinos.
- **Plataforma:** ajustes editables, folios consecutivos y features por instalación.
- **Operación:** salud, copias de seguridad cifradas, Sentry, OpenTelemetry, CI e imagen de producción.

Los toggles y sus valores de fábrica están en [`docs/architecture/toggles.md`](docs/architecture/toggles.md). Los avisos por correo, los webhooks y la sincronización de archivos van por la cola: fuera de `npm run dev` hace falta `cargo run -- queue:work`.

## Verificar

```bash
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
npm run check && npm run types:check && npm run build
npm run e2e
```

## Añadir un módulo

1. Crea el modelo, su policy y su factory en `src/models/`, y su migración en `database/migrations/`.
2. Añade sus permisos a `Permission` en `src/core/access.rs`. El compilador pide la etiqueta; añádelos también a `Permission::ALL`.
3. Copia la estructura de `src/modules/users/` y regístralo en `src/modules/mod.rs`.
4. Crea sus páginas en `resources/js/pages/`, sus tests en `tests/` y su documento en `docs/modules/`.
5. Comprueba las fronteras con `cargo run -- arch:check`.

## Documentación

El índice está en [`docs/README.md`](docs/README.md). Para producción, empieza por [`docs/ops/deployment.md`](docs/ops/deployment.md).
