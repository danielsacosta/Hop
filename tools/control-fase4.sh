#!/usr/bin/env bash
# Punto de control de la Fase 4 (13.6, F17): L4 graba la traza de la sonda D3D11 bajo Wine, guarda
# su referencia con DXVK y la repite con cada stack del catálogo comparando imagen y rendimiento.
# Las 5 trazas de juegos con referencia de Windows las graba el usuario (traces/catalogo.toml).
# Uso: tools/control-fase4.sh
set -uo pipefail
source "$(dirname "$0")/control-comun.sh"
compilar || { falla "cargo build"; fin; exit 1; }
home_temporal fase4

paso "grabar la traza de la sonda"
if tools/traza-sonda.sh wine-11.21-hop2+dxvk-1.10.3 >/dev/null 2>&1; then bien "traza grabada con apitrace bajo Wine"; else falla "no se grabó la traza"; fi
[[ -z "$(ls "$HOME/Desktop/"*.trace 2>/dev/null)" ]] && bien "nada en el Escritorio del Mac" || falla "apitrace escribió en el Escritorio"

paso "referencia y replay"
e="$("$hop" trace run hop-probe-d3d11 --stack wine-11.21-hop2+dxvk-1.10.3 --referencia | json "d['estado']")"
[[ "$e" == verde ]] && bien "referencia guardada" || falla "referencia: $e"
for st in wine-11.21-hop2+dxvk-1.10.3 wine-11.21-hop2+dxmt-0.80; do
  r="$("$hop" trace run hop-probe-d3d11 --stack "$st")"
  e="$(printf '%s' "$r" | json "d['estado']")"; det="$(printf '%s' "$r" | json "d['detalle']")"
  [[ "$e" == verde ]] && bien "$st: $det" || falla "$st: $e · $det"
done
fin
