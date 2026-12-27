#!/usr/bin/env bash
# La suite E2E completa: compila, siembra la base y corre Playwright con los argumentos recibidos.
#
#   npm run e2e
#   npm run e2e -- tests/e2e/specs/users --headed
#   E2E_SKIP_SEED=1 npm run e2e -- --last-failed
#
# Con E2E_CONFIG corre otra configuración de Playwright: así lo usa scripts/manual.sh.
set -euo pipefail

cd "$(dirname "$0")/.."
source scripts/e2e-env.sh

# Antes de sembrar: otra corrida con esta base se quedaría sin datos a la mitad.
if (exec 3<>"/dev/tcp/127.0.0.1/$SERVER_PORT") 2>/dev/null; then
    echo "El puerto $SERVER_PORT está ocupado. Cierra lo que lo use o elige otro con E2E_PORT." >&2
    exit 1
fi

bash scripts/e2e-build.sh

if [ "${E2E_SKIP_SEED:-0}" != "1" ]; then
    bash scripts/e2e-seed.sh
fi

exec npx playwright test --config "${E2E_CONFIG:-playwright.config.ts}" "$@"
