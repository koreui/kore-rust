#!/usr/bin/env bash
# Deja la base y el buzón de la suite como recién instalados. Borra la base entera.
set -euo pipefail

cd "$(dirname "$0")/.."
source scripts/e2e-env.sh

# `migrate:fresh` borra antes de que la aplicación pueda opinar: se comprueba aquí también.
database="${DATABASE_URL%%\?*}"
database="${database##*/}"

case "$database" in
    *e2e* | *test*) ;;
    *)
        echo "La base «${database}» no parece de pruebas: su nombre debe contener «e2e» o «test»." >&2
        exit 1
        ;;
esac

case "$DATABASE_URL" in
    *dbname=*)
        echo "DATABASE_URL no puede llevar «dbname=»: esconde a qué base se conecta." >&2
        exit 1
        ;;
esac

echo "Recreando «${database}»..."
cargo run --quiet -- migrate:fresh --seed --seeder=e2e --force

mkdir -p "$(dirname "$E2E_MAILBOX")"
: >"$E2E_MAILBOX"
