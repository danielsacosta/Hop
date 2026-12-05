#!/usr/bin/env bash
# L4 (F17): graba la traza propia `hop-probe-d3d11` (traces/catalogo.toml) corriendo la sonda D3D11
# con los wrappers de apitrace bajo Wine, y la deja en <HOP_HOME>/trazas/hop-probe-d3d11.trace.
# TRACE_FILE fija la salida: sin él, apitrace escribe en el Escritorio de Wine, que es el del Mac.
#
# Uso: HOP_HOME=<home> tools/traza-sonda.sh [stack_id]
set -euo pipefail

raiz="$(cd "$(dirname "$0")/.." && pwd)"
stack="${1:-wine-11.21-hop2+dxvk-1.10.3}"
: "${HOP_HOME:?definí HOP_HOME}"
hop="$raiz/target/debug/hop"
cargo build -q -p hop-cli
cargo build -q --release --manifest-path "$raiz/probes/Cargo.toml" --target x86_64-pc-windows-gnu
bin="$("$hop" trace setup | python3 -I -c 'import json,sys; print(json.load(sys.stdin)["apitrace"][0])')"
wrappers="$bin/../lib/wrappers"

trabajo="$(mktemp -d)"
trap 'rm -rf "${trabajo:?}"' EXIT
cp "$raiz/probes/target/x86_64-pc-windows-gnu/release/hop-probe-gfx-d3d11-basic_scene.exe" "$trabajo/"
cp "$wrappers/d3d11.dll" "$wrappers/dxgi.dll" "$wrappers/dxgitrace.dll" "$trabajo/"
mkdir -p "$HOP_HOME/trazas"
salida="$HOP_HOME/trazas/hop-probe-d3d11.trace"
rm -f "$salida"
WINEDLLOVERRIDES="d3d11,dxgi=n,b" TRACE_FILE="Z:$salida" \
  "$hop" run "$trabajo/hop-probe-gfx-d3d11-basic_scene.exe" --stack "$stack" --timeout 180s >/dev/null
[[ -s "$salida" ]] || { echo "apitrace no dejó la traza" >&2; exit 1; }
echo "$salida ($(wc -c < "$salida") bytes)"
