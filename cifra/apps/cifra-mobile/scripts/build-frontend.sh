#!/usr/bin/env bash
# Compila il bundle del front-end desktop in cifra-mobile/dist.
# Legge solo i sorgenti di cifra-desktop (già verificati sul desktop) e non
# li modifica; scrive esclusivamente dentro cifra-mobile/dist.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DESKTOP="$ROOT/../cifra-desktop"
OUT="$ROOT/dist"

if [ ! -d "$DESKTOP/node_modules" ]; then
  echo "manca $DESKTOP/node_modules: eseguire 'bun install' in cifra-desktop" >&2
  exit 1
fi

cd "$DESKTOP"
bun x vite build --outDir "$OUT" --emptyOutDir
echo "bundle front-end pronto in $OUT"
