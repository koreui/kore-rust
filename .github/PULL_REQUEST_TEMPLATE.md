## Qué cambia

## Por qué

## Reglas que toca

<!-- Por número (docs/architecture/rules.md), o «ninguna». Si relaja una, di quién lo aprueba (R44). -->

## Cómo lo has probado

<!-- Comandos y resultado. Si hay interfaz, qué pantallas has recorrido. -->

## Antes de pedir revisión

- [ ] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` y `cargo test`.
- [ ] `npm run check`, `npm run types:check` y `npm run build`, si toca el frontend.
- [ ] Documentación al día en este mismo PR (R40).
- [ ] Entrada en «Sin publicar» de `CHANGELOG.md`, con nota de migración si un proyecto derivado tiene que hacer algo (R42).
