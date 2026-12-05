#!/usr/bin/env bash
# Punto de control de la Fase 5 (13.6, F18): cada juego instalado tiene su vector de features
# guardado y la biblioteca devuelve el veredicto calculado (9.4), con el binario real.
# Uso: tools/control-fase5.sh [stack_id]
set -uo pipefail
source "$(dirname "$0")/control-comun.sh"
stack="${1:-wine-11.21-hop2+dxvk-1.10.3}"
compilar || { falla "cargo build"; fin; exit 1; }
home_temporal fase5
steam_de_prueba "$stack"
comun="$steam/steamapps/common"
# Carpetas completas del corpus: EAC se reconoce también por sus archivos junto al exe.
mkdir -p "$comun/Hades" "$comun/Hollow Knight"
cp -R fixtures/exe/corpus/eac-d3d12/. "$comun/Hades/"
cp -R fixtures/exe/corpus/unity-d3d11/. "$comun/Hollow Knight/"
# En el fixture Hollow Knight se está descargando; aquí, instalado.
sed -i '' 's/"StateFlags"\t\t"1026"/"StateFlags"\t\t"4"/' "$steam/steamapps/appmanifest_367520.acf"

paso "veredictos de la biblioteca"
b="$("$hop" library list --installed)"
v="$(printf '%s' "$b" | json "[(j['veredicto'], j['por_anticheat']) for j in d['juegos'] if j['appid']==1145360][0]")"
[[ "$v" == "('no_compatible', True)" ]] && bien "Hades (EAC): No compatible por anti-cheat" || falla "Hades: $v"
v="$(printf '%s' "$b" | json "[j['veredicto'] for j in d['juegos'] if j['appid']==367520][0]")"
[[ "$v" == "None" ]] && bien "Hollow Knight sin pruebas corridas: sin veredicto (P5)" || falla "Hollow Knight: $v"

paso "vector guardado y mapa"
[[ -f "$HOP_HOME/scan/1145360.json" && -f "$HOP_HOME/scan/367520.json" ]] && bien "vectores en HOP_HOME/scan" || falla "faltan vectores"
n="$("$hop" coverage --stack "$stack" --dir fixtures/exe/corpus | json "d['juegos']")"
[[ "$n" -ge 7 ]] && bien "hop coverage --dir cuenta los $n juegos del corpus" || falla "coverage --dir: $n"
fin
