#!/usr/bin/env bash
# Puerta de calidad (spec 13.5). Sale con 0 solo si todo pasa; se detiene en el primer paso que falle.
# Uso: tools/puerta.sh > <temporal>/puerta.log 2>&1; echo $?
set -euo pipefail

raiz="$(cd "$(dirname "$0")/.." && pwd)"
cd "$raiz"

paso() { printf '\n▶ %s\n' "$1"; }

paso "cargo fmt";      cargo fmt --all --check
paso "cargo clippy";   cargo clippy --workspace --all-targets --quiet -- -D warnings
paso "cargo nextest";  cargo nextest run --workspace --profile ci --no-fail-fast --status-level fail --final-status-level fail
paso "typecheck";      npm --prefix app run --silent typecheck
paso "lint";           npm --prefix app run --silent lint
paso "vitest";         npm --prefix app test --silent -- --run
paso "playwright";     npm --prefix app run --silent e2e

printf '\n✓ Puerta en verde\n'
