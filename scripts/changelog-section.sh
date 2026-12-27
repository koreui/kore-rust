#!/bin/sh
# Imprime la sección de una versión del CHANGELOG, o falla si no existe o está vacía (R42).
#   scripts/changelog-section.sh v0.2.0 [archivo]
version=${1#[vV]}
file=${2:-$(dirname "$0")/../CHANGELOG.md}

if [ -z "$version" ]; then
    echo "Uso: $0 <versión> [archivo]" >&2
    exit 2
fi

section=$(awk -v version="$version" '
    /^##[ \t]/ { collecting = ($2 == version || $2 == "[" version "]"); next }
    collecting { print }
' "$file" | sed -e '/./,$!d') || exit 1

if [ -z "$section" ]; then
    echo "CHANGELOG.md no tiene una sección «## [$version]» con contenido." >&2
    exit 1
fi

printf '%s\n' "$section"
