# Verificación

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test                      # o cargo nextest run, más rápido
npm run check                   # lint y formato
npm run types:check             # el único que ve los tipos dentro de los `.vue`
npm run build
npm run e2e                     # Playwright, contra una base que borra
```

Los tests necesitan PostgreSQL (`docker compose up -d`). Cada uno usa su propia base.

| Capa | Qué caza |
| --- | --- |
| Compilador | Tipos, módulos privados, entradas sin autorización |
| clippy (`Cargo.toml` y `clippy.toml`) | `unwrap`, `panic!`, restos de depuración, leer el entorno fuera de `src/config` |
| `cargo run -- arch:check` | Las [reglas](../architecture/rules.md) que los anteriores no ven |
| `cargo test` | Comportamiento |
| [Playwright](../modules/e2e.md) | Recorridos completos y qué ve cada rol en cada pantalla |
| TypeScript y Vite Plus | Props, lint y formato del frontend |

`cargo test` regenera los tipos de `resources/js/types/generated`. Si cambian, van en el commit; CI lo comprueba.

## Git hooks

Están en `.githooks/` y se instalan una vez por clon:

```bash
git config core.hooksPath .githooks
```

| Hook | Qué hace |
| --- | --- |
| `pre-commit` | Formato de Rust, `npm run check` y tipos, según lo que entra en el commit |
| `commit-msg` | Conventional Commits: `feat(users): añade el filtro por rol` |
| `pre-push` | clippy, tests, tipos y que el lockfile de npm esté completo |

Son una ayuda local; lo que decide es CI. Se quitan con `git config --unset core.hooksPath`.

## CI

`.github/workflows/ci.yml` ejecuta lo mismo en cada pull request, y además busca avisos de seguridad en las dependencias de Rust y npm. El manual de usuario se genera a mano desde Actions (`manual.yml`).

## Publicar una versión

1. Cambia «Sin publicar» por `## [X.Y.Z] - AAAA-MM-DD` en `CHANGELOG.md` y sube la versión de `Cargo.toml`.
2. Comprueba lo que se publicará: `scripts/changelog-section.sh vX.Y.Z`.
3. Empuja el tag `vX.Y.Z`. `release.yml` crea la release con esa sección, y falla si no existe (R42).
