---
name: kore-migration-change
description: Crea una tabla o cambia una existente. Úsalo cuando pidan añadir, renombrar, borrar o cambiar el tipo de una columna, o crear un índice.
---

# Migraciones

`cargo run -- make:migration add_status_to_orders`. La guía es `schema.md`, en la documentación instalada (skill `writing-laravel-rust-apps`).

- **Sólo hacia delante.** No hay `down`. Una migración que ya se ejecutó fuera de tu máquina no se edita ni se renombra.
- **`.change()` sustituye la definición entera** (R53). Lee la migración original y repite todo lo que se conserva:

```rust
table.string("name").length(100).nullable().change();
```

- **Convive con la versión anterior** mientras se despliega. Una columna obligatoria nace con valor por defecto o nula; borrar o renombrar una en uso se hace en dos versiones.
- **Tablas grandes**: un índice se crea con `.online()`, que exige una migración sin transacción (`&Connection`) y repetible.
- **Las tablas de una librería** se cambian en `kore-rust-libs`, no aquí.
- **No depende de un toggle** (R60) ni lleva catálogos de terceros dentro (R61).

Después, actualiza el modelo y su factory, y ejecuta `cargo run -- migrate` y los tests. `migrate:fresh` borra la base: sólo en local y con permiso.
