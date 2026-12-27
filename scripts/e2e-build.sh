#!/usr/bin/env bash
# Compila la aplicación y, si hace falta, el frontend. Lo comparten la suite y el manual.
set -euo pipefail

cd "$(dirname "$0")/.."

if [ -e public/hot ]; then
    echo "Hay un «npm run dev» en marcha (public/hot): páralo, o las páginas pedirán los assets a Vite." >&2
    exit 1
fi

manifest=public/build/manifest.json

if [ ! -f "$manifest" ] || [ -n "$(find resources/js resources/css lang vite.config.ts package-lock.json -newer "$manifest" -type f 2>/dev/null | head -1)" ]; then
    npm run build
fi

cargo build
