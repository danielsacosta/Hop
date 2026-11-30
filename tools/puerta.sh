#!/usr/bin/env bash
# Puerta de calidad (spec 13.5). Sale con 0 solo si todo pasa; se detiene en el primer paso que falle.
#   tools/puerta.sh                  completa: cierra cada feature
#   tools/puerta.sh rapida <crate>   fmt, clippy y pruebas de un crate: cierra cada tarea
#   tools/puerta.sh rapida app       typecheck, lint y Vitest de la interfaz: cierra cada tarea
# Uso: tools/puerta.sh [...] > <temporal>/puerta.log 2>&1; echo $?
set -euo pipefail

raiz="$(cd "$(dirname "$0")/.." && pwd)"
cd "$raiz"

paso() { printf '\n▶ %s\n' "$1"; }

if [[ "${1:-}" == "rapida" ]]; then
  objetivo="${2:?uso: tools/puerta.sh rapida <crate|app>}"
  if [[ "$objetivo" == "app" ]]; then
    paso "typecheck"; npm --prefix app run --silent typecheck
    paso "lint";      npm --prefix app run --silent lint
    paso "vitest";    npm --prefix app test --silent -- --run
  else
    paso "cargo fmt";     cargo fmt -p "$objetivo" --check
    paso "cargo clippy";  cargo clippy -p "$objetivo" --all-targets --quiet -- -D warnings
    paso "cargo nextest"; cargo nextest run -p "$objetivo" --profile puerta --no-fail-fast --status-level fail --final-status-level fail
  fi
  printf '\n✓ Puerta rápida en verde (%s)\n' "$objetivo"
  exit 0
fi

paso "cargo fmt";      cargo fmt --all --check
paso "cargo clippy";   cargo clippy --workspace --all-targets --quiet -- -D warnings
paso "cargo nextest";  cargo nextest run --workspace --profile puerta --no-fail-fast --status-level fail --final-status-level fail
paso "typecheck";      npm --prefix app run --silent typecheck
paso "lint";           npm --prefix app run --silent lint
paso "vitest";         npm --prefix app test --silent -- --run
paso "playwright";     npm --prefix app run --silent e2e

printf '\n✓ Puerta en verde\n'
