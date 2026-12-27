#!/usr/bin/env bash
# Genera el manual de usuario en docs/manual: recorre la aplicación, la fotografía e imprime el PDF.
#
#   npm run manual
#   npm run manual -- 01-usuarios
set -euo pipefail

cd "$(dirname "$0")/.."

E2E_CONFIG=playwright.manual.config.ts bash scripts/e2e.sh "$@"
node scripts/manual-pdf.mjs
