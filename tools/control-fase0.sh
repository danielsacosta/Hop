#!/usr/bin/env bash
# Punto de control de la Fase 0 (spec 13.6): puerta completa, build de la app y arranque real.
set -euo pipefail

raiz="$(cd "$(dirname "$0")/.." && pwd)"
cd "$raiz"
ok=0; mal=0
paso() { printf '\n▶ %s\n' "$1"; }
bien() { ok=$((ok + 1)); printf '  ✓ %s\n' "$1"; }
falla() { mal=$((mal + 1)); printf '  ✗ %s\n' "$1"; }

paso "puerta completa"
if tools/puerta.sh > /dev/null 2>&1; then bien "puerta en verde"; else falla "puerta en rojo (corre tools/puerta.sh)"; fi

paso "build de la app"
if npm --prefix app run --silent tauri -- build --debug --no-bundle > /dev/null 2>&1; then bien "tauri build --debug"; else falla "tauri build --debug"; fi

paso "arranque con HOP_HOME temporal"
home="$(mktemp -d -t hop-home-fase0)"
HOP_HOME="$home" target/debug/hop-app > /dev/null 2>&1 &
pid=$!
vivo=1
for _ in 1 2 3 4 5; do sleep 1; kill -0 "$pid" 2>/dev/null || { vivo=0; break; }; done
if [[ $vivo -eq 1 ]]; then bien "la app sigue viva a los 5 s"; else falla "la app se cerró antes de 5 s"; fi
kill "$pid" 2>/dev/null || true
wait "$pid" 2>/dev/null || true
rm -rf "$home"

printf '\nResumen fase 0: %d en verde, %d en rojo\n' "$ok" "$mal"
[[ $mal -eq 0 ]]
