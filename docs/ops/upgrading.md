# Actualizar un proyecto derivado

Una sola vez, conecta Kore Rust como remoto:

```bash
git remote add kore-rust https://github.com/koreui/kore-rust.git
```

Para traer una versión:

```bash
git fetch kore-rust --tags
git switch -c actualiza-kore-rust
git merge vX.Y.Z
```

Lee antes la nota de migración de cada versión intermedia en `CHANGELOG.md`.

## Conflictos habituales

| Archivo | Qué conservar |
| --- | --- |
| `src/core/access.rs` | Tus permisos y los nuevos |
| `src/modules/mod.rs`, `resources/js/lib/navigation.ts` | Las dos listas |
| `lang/en.json` | Las dos, en orden alfabético |
| `Cargo.lock` | El de Kore Rust, y después `cargo build` |
| `package-lock.json` | El de Kore Rust, y después `npm install` |
| `CHANGELOG.md`, `README.md` | Los tuyos |

## Migraciones

Sólo van hacia delante. No edites una que ya se ejecutó ni cambies su nombre: escribe otra. Una migración de Kore Rust con fecha anterior a las tuyas también se ejecuta, porque se mira cuáles faltan y no la última.

Copia la base antes de desplegar (`backup:run`); es la única forma de volver atrás.

## Librerías

Un arreglo de una [librería](../architecture/overview.md#librerías) llega sin fusionar nada. `Cargo.lock` fija su versión, así que sólo cambia al pedirlo:

```bash
cargo update -p kore-files-rust   # las siete salen del mismo commit
cargo test
```

Para probar un cambio de `kore-rust-libs` antes de publicarlo, crea `.cargo/config.local.toml`, que git ignora, con una línea por librería. Al terminar, bórralo y restaura `Cargo.lock`:

```toml
[patch."https://github.com/koreui/kore-rust-libs"]
kore-files-rust = { path = "../kore-rust-libs/crates/kore-files-rust" }
```

### La primera versión con librerías

Sus migraciones se llaman igual que las que había en `database/migrations/`, así que una base ya migrada sólo ejecuta las nuevas. Si un proyecto derivado cambió el código que ahora está en una librería, ese cambio no se conserva al fusionar: llévalo a la librería.

Antes de desplegar la versión que las estrena, deja que los workers vacíen la cola. Los trabajos han cambiado de nombre, y uno encolado con el anterior acabaría en `failed_jobs`:

| Trabajo antiguo | Si se quedó en la cola |
| --- | --- |
| `app::modules::webhooks::…` | Nada: `webhooks:dispatch` envía la entrega |
| `app::modules::files::…` | Con `FILES_ENABLED`, nada: `files:retry` retoma el archivo |
| `app::modules::health::…` | Nada: es el latido de la cola, que se repite cada minuto |

Con `BACKUP_ENABLED`, crea las carpetas que se copian: un volumen de Docker que ya existía no las recibe de la imagen, y si falta una la copia falla.

```bash
docker compose -f compose.prod.yaml exec app mkdir -p storage/app/public storage/app/private
```

Después de desplegar, con `FILES_ENABLED`, ejecuta `files:thumbnails` para generar las miniaturas de los avatares que ya había. Hasta entonces se muestra el original.

## De vuelta a Kore Rust

Un arreglo que sirve a todos se lleva a Kore Rust sin nombres de tu dominio, con su test y su entrada en el CHANGELOG, y vuelve en la siguiente versión.
