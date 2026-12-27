# Actualizar un proyecto derivado

Una sola vez, conecta Ferrum como remoto:

```bash
git remote add ferrum <url-del-repositorio>
```

Para traer una versión:

```bash
git fetch ferrum --tags
git switch -c actualiza-ferrum
git merge vX.Y.Z
```

Lee antes la nota de migración de cada versión intermedia en `CHANGELOG.md`.

## Conflictos habituales

| Archivo | Qué conservar |
| --- | --- |
| `src/core/access.rs` | Tus permisos y los nuevos |
| `src/modules/mod.rs`, `resources/js/lib/navigation.ts` | Las dos listas |
| `lang/en.json` | Las dos, en orden alfabético |
| `Cargo.lock` | El de Ferrum, y después `cargo build` |
| `package-lock.json` | El de Ferrum, y después `npm install` |
| `CHANGELOG.md`, `README.md` | Los tuyos |

## Migraciones

Sólo van hacia delante. No edites una que ya se ejecutó ni cambies su nombre: escribe otra. Una migración de Ferrum con fecha anterior a las tuyas también se ejecuta, porque se mira cuáles faltan y no la última.

Copia la base antes de desplegar (`backup:run`); es la única forma de volver atrás.

## De vuelta a Ferrum

Un arreglo que sirve a todos se lleva a Ferrum sin nombres de tu dominio, con su test y su entrada en el CHANGELOG, y vuelve en la siguiente versión.
