#!/usr/bin/env bash
# Punto de control de la Fase 3 (13.6, F15–F16): L2 corre las pruebas de conformance de Wine con
# resultado por prueba, hop-results las guarda por commit y el tablero se genera con ellas.
# Uso: tools/control-fase3.sh [stack_id]
set -uo pipefail
source "$(dirname "$0")/control-comun.sh"
stack="${1:-wine-11.21-hop2+dxvk-1.10.3}"
compilar || { falla "cargo build"; fin; exit 1; }
home_temporal fase3

paso "L2: suite dxgi en $stack"
if [[ ! -d "$dev/conformance" ]]; then falla "faltan las suites: tools/wine-tests.sh"; fi
r="$("$hop" conformance --stack "$stack" --suite dxgi)"
corridas="$(printf '%s' "$r" | json "sum(1 for x in d['resultados'] if x['run_id'] and x['estado'] in ('verde','rojo'))")"
[[ "$corridas" == 2 ]] && bien "dxgi corrió en i386 y x86_64 con resultado por prueba" || falla "dxgi: $corridas de 2 corridas"
printf '%s' "$r" | json "'\n'.join('    '+x['id']+'@'+x['arch']+': '+x['estado']+' · '+x['detalle'] for x in d['resultados'])"

paso "hop-results"
filas="$("$hop" results --stack "$stack" | json "sum(1 for f in d['filas'] if f['nivel']=='L2')")"
[[ "$filas" -ge 2 ]] && bien "hop results tiene las $filas pruebas L2 con su commit" || falla "hop results: $filas filas L2"

paso "tablero"
if cargo xtask tablero >/dev/null 2>&1 && grep -q "dxgi:dxgi" target/tablero/index.html; then
  bien "cargo xtask tablero muestra L2 por commit (target/tablero/index.html)"
else
  falla "el tablero no muestra L2"
fi
fin
