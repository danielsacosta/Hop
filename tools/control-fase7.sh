#!/usr/bin/env bash
# Punto de control de la Fase 7 (13.6, F20–F21): L5 juega un «juego» (la sonda D3D11 instalada como
# juego de Steam) con los oráculos de juego y deja su resultado; la partida se reporta a un
# hop-telemetry local y su mapa vuelve como L6. Sin el cliente real de Steam (un suplente con su
# nombre). Los 15 juegos reales con script los graba el usuario.
# Uso: tools/control-fase7.sh [stack_id]
set -uo pipefail
source "$(dirname "$0")/control-comun.sh"
stack="${1:-wine-11.21-hop2+dxvk-1.10.3}"
compilar && cargo build -q -p hop-telemetry || { falla "cargo build"; fin; exit 1; }
cargo build -q --release --manifest-path probes/Cargo.toml --target x86_64-pc-windows-gnu || falla "sonda"
home_temporal fase7
steam_de_prueba "$stack"
juego="$steam/steamapps/common/HopHumo"
mkdir -p "$juego"
cp probes/target/x86_64-pc-windows-gnu/release/hop-probe-gfx-d3d11-basic_scene.exe "$juego/"
printf '"AppState"\n{\n\t"appid"\t\t"4000001"\n\t"name"\t\t"Hop humo"\n\t"StateFlags"\t\t"4"\n\t"installdir"\t\t"HopHumo"\n}\n' > "$steam/steamapps/appmanifest_4000001.acf"
/bin/sh -c 'sleep 900' "$steam/Steam.exe" & suplente=$!
puerto=$((20000 + RANDOM % 20000))
"$raiz/target/debug/hop-telemetry" --direccion "127.0.0.1:$puerto" --db "$HOP_HOME/telemetria.db" 2>/dev/null & servidor=$!
trap 'kill $suplente $servidor 2>/dev/null; pkill -f "$home" 2>/dev/null; rm -rf "${home:?}"' EXIT

paso "L5"
r="$("$hop" l5 4000001 --duration 20s)"
run="$(printf '%s' "$r" | json "d['run_id']")"
printf '%s' "$r" | json "'    '+d['estado']+' · '+d['detalle']"
[[ "$(printf '%s' "$r" | json "d['nivel']+' '+d['id']")" == "L5 juego:4000001" ]] && bien "L5 deja su resultado con los oráculos de juego" || falla "L5: $r"
[[ -f "$HOP_HOME/runs/$run/oraculos.json" && -f "$HOP_HOME/runs/$run/diagnostico.json" ]] && bien "oráculos y diagnóstico de la partida" || falla "faltan oraculos.json o diagnostico.json"
"$hop" session log | grep -q "Carpeta:" && bien "hop session log muestra la última partida" || falla "session log"

paso "telemetría"
export HOP_TELEMETRY_URL="http://127.0.0.1:$puerto/"
"$hop" report "$run" --send >/dev/null 2>&1 && falla "envió sin la telemetría aceptada" || bien "sin aceptar no envía"
"$hop" settings set telemetria true >/dev/null
e="$("$hop" report "$run" --send | json "d['enviado']")"
[[ "$e" == True ]] && bien "reporte enviado a hop-telemetry" || falla "report: $e"
n="$("$hop" telemetry pull | json "sum(f['reportes'] for f in d['filas'] if f['appid']==4000001)")"
[[ "$n" == 1 ]] && bien "hop telemetry pull trae el mapa con la partida" || falla "pull: $n"
fin
