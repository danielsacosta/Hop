#!/usr/bin/env bash
# Punto de control de la Fase 2 (spec 13.6): el recorrido completo de Playwright y la prueba de humo
# app/src-tauri/tests/humo.rs con los comandos Tauri reales sobre hop-core en un HOP_HOME temporal
# (solo enlaza los stacks y descargas ya bajados en hop-home-dev/).
#
# Uso: tools/control-fase2.sh [stack_id]   (por defecto el primero del catálogo)
set -uo pipefail

raiz="$(cd "$(dirname "$0")/.." && pwd)"
cd "$raiz"
stack="${1:-wine-11.21-hop2+dxvk-1.10.3}"
dev="$raiz/hop-home-dev"
ok=0; mal=0
paso() { printf '\n▶ %s\n' "$1"; }
bien() { ok=$((ok + 1)); printf '  ✓ %s\n' "$1"; }
falla() { mal=$((mal + 1)); printf '  ✗ %s\n' "$1"; }

paso "recorrido completo de Playwright (13.3)"
if npm --prefix app run e2e > "${TMPDIR:-/tmp}/hop-fase2-e2e.log" 2>&1; then
  bien "$(grep -Eo '[0-9]+ passed' "${TMPDIR:-/tmp}/hop-fase2-e2e.log" | tail -1): recorridos y capturas"
else
  tail -30 "${TMPDIR:-/tmp}/hop-fase2-e2e.log"; falla "Playwright"
fi

paso "prueba de humo de los comandos Tauri"
cargo build -q --release --manifest-path probes/Cargo.toml --target x86_64-pc-windows-gnu || falla "sonda x86_64"
sonda="$raiz/probes/target/x86_64-pc-windows-gnu/release/hop-probe-gfx-d3d11-basic_scene.exe"
home="$(mktemp -d -t hop-home-fase2)"
trap 'pkill -f "$home" 2>/dev/null; rm -rf "${home:?}"' EXIT
mkdir -p "$home"
ln -s "$dev/stacks" "$home/stacks"
ln -s "$dev/descargas" "$home/descargas"
log="$home/humo.log"
HOP_HOME="$home" HOP_HUMO_STACK="$stack" HOP_HUMO_SONDA="$sonda" \
  cargo nextest run -p hop-app --test humo --no-capture > "$log" 2>&1
codigo=$?
grep -E '✓|panicked|assert' "$log" | sed 's/^/    /'
if [[ $codigo == 0 ]]; then bien "humo.rs"; else tail -20 "$log"; falla "humo.rs"; fi

printf '\n%d bien, %d mal\n' "$ok" "$mal"
[[ $mal == 0 ]]
