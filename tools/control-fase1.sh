#!/usr/bin/env bash
# Punto de control de la Fase 1 (spec 13.6): el harness de punta a punta contra Wine real, en un
# HOP_HOME temporal que solo enlaza los stacks y descargas ya instalados en hop-home-dev/.
#
# Un rojo de una sonda por un límite del stack (corre, deja su resultado y un oráculo la marca) se
# informa como dato de compatibilidad. Falla el punto de control si Hop no logra evaluar una sonda,
# o si las sondas del criterio del canvas F1 (D3D9 en 32 bits y D3D11 en 64 bits) no dan verde.
#
# Uso: tools/control-fase1.sh [stack_id]   (por defecto el primero del catálogo)
set -uo pipefail

raiz="$(cd "$(dirname "$0")/.." && pwd)"
cd "$raiz"
stack="${1:-wine-11.21-hop2+dxvk-1.10.3}"
dev="$raiz/hop-home-dev"
ok=0; mal=0
paso() { printf '\n▶ %s\n' "$1"; }
bien() { ok=$((ok + 1)); printf '  ✓ %s\n' "$1"; }
falla() { mal=$((mal + 1)); printf '  ✗ %s\n' "$1"; }
json() { python3 -I -c "import json,sys; d=json.load(sys.stdin); print(eval(sys.argv[1]))" "$1"; }

home="$(mktemp -d -t hop-home-fase1)"
trap 'rm -rf "$home"' EXIT
ln -s "$dev/stacks" "$home/stacks"
ln -s "$dev/descargas" "$home/descargas"
export HOP_HOME="$home"

paso "compilar hop y las sondas"
cargo build -q -p hop-cli || { falla "cargo build"; exit 1; }
for t in x86_64 i686; do
  cargo build -q --release --manifest-path probes/Cargo.toml --target "$t-pc-windows-gnu" || falla "sondas $t"
done
hop="$raiz/target/debug/hop"

paso "descargas del catálogo"
if tools/verificar-catalogo.sh > /dev/null; then bien "cada URL del catálogo responde"; else tools/verificar-catalogo.sh | grep ✗; falla "hay URLs del catálogo rotas"; fi

paso "stack"
if "$hop" stack list | json "'$stack' in [s['id'] for s in d['stacks']]" | grep -q True; then bien "hop stack list muestra $stack"; else falla "$stack no está instalado"; fi

paso "bottle, exe de consola y reset"
b="$("$hop" bottle create --stack "$stack" --kind game --id control | json "d.get('bottle_id')")"
[[ "$b" == control ]] && bien "bottle creado" || falla "bottle create: $b"
c="$("$hop" run fixtures/exe/console/consola64.exe --bottle control -- 0 >/dev/null; echo $?)"
[[ "$c" == 0 ]] && bien "exe de consola sale con 0" || falla "exe de consola: código $c"
drive_c="$home/bottles/control/prefix/drive_c"
mkdir -p "$drive_c/users/Public/Saved Games/hop"
"$hop" run fixtures/exe/console/consola64.exe --bottle control -- 0 'C:\users\Public\Saved Games\hop\1.sav' >/dev/null
"$hop" bottle reset control >/dev/null
[[ "$(cat "$drive_c/users/Public/Saved Games/hop/1.sav" 2>/dev/null)" == partida ]] && bien "reset conserva la partida" || falla "reset perdió la partida"
"$hop" bottle delete control >/dev/null

paso "hop scan sobre el corpus"
diferentes=0
while IFS='|' read -r juego _; do
  [[ -z "$juego" || "$juego" == \#* ]] && continue
  real="$("$hop" scan "fixtures/exe/corpus/$juego/juego.exe" | json "sorted(d['features'])")"
  esperado="$(python3 -I - "$juego" <<'EOF'
import json,re,sys,pathlib
j=sys.argv[1]
src=pathlib.Path('crates/hop-scan/tests/corpus.rs').read_text()
nombre=re.search(r'caso!\((\w+), "%s"\)'%re.escape(j),src).group(1)
t=pathlib.Path('crates/hop-scan/tests/snapshots/corpus__%s.snap'%nombre).read_text().split('---',2)[2]
print(sorted(json.loads(t)['features']))
EOF
)"
  [[ "$real" == "$esperado" ]] || { diferentes=$((diferentes + 1)); echo "    $juego: $real ≠ $esperado"; }
done < fixtures/exe/corpus/juegos.txt
[[ $diferentes == 0 ]] && bien "los 7 juegos del corpus dan su vector esperado" || falla "$diferentes juegos con otro vector"

paso "las 9 sondas"
rojos_stack=""
python3 -I -c "
import tomllib
for s in tomllib.load(open('probes/catalogo.toml','rb'))['sonda']:
    for a in s['arquitecturas']: print(s['id'], s['binario'], a)
" > "$home/sondas.txt"
while read -r id bin arch; do
  t=$([[ $arch == i386 ]] && echo i686 || echo x86_64)
  r="$("$hop" run "probes/target/$t-pc-windows-gnu/release/$bin.exe" --stack "$stack" --timeout 120s)"
  estado="$(printf '%s' "$r" | json "(d.get('sonda') or {}).get('estado','sin_evaluar')")"
  detalle="$(printf '%s' "$r" | json "(d.get('sonda') or {}).get('detalle','')[:90]")"
  case "$estado" in
    verde|pendiente_runner|sin_stack) bien "$id@$arch: $estado" ;;
    rojo)
      if [[ "$detalle" == "la sonda no escribió"* ]]; then falla "$id@$arch: $detalle"
      else rojos_stack+="    $id@$arch: $detalle"$'\n'; printf '  · %s@%s: rojo (límite del stack)\n' "$id" "$arch"; fi ;;
    *) falla "$id@$arch: $estado" ;;
  esac
  if [[ "$id@$arch" == "gfx.d3d9.fixed_and_sm3@i386" || "$id@$arch" == "gfx.d3d11.basic_scene@x86_64" ]]; then
    [[ "$estado" == verde ]] && bien "criterio del canvas F1: $id@$arch en verde" || falla "criterio del canvas F1: $id@$arch en $estado"
  fi
done < "$home/sondas.txt"

paso "hop coverage"
mkdir -p target
if "$hop" coverage --stack "$stack" > target/control-fase1-cobertura.json; then
  bien "hop coverage sale con 0 (evidencia en target/control-fase1-cobertura.json)"
else
  falla "hop coverage"
fi
verdes="$(json "f\"{d['verdes']} de {d['total']} ({100*d['verdes']//d['total']} %)\"" < target/control-fase1-cobertura.json)"

paso "L1"
if HOP_L1_STACK="$stack" cargo nextest run --profile l1 -p hop-core > "$home/l1.log" 2>&1; then bien "L1 completo"; else falla "L1 (ver cargo nextest run --profile l1)"; fi

printf '\nResumen fase 1: %d en verde, %d en rojo · features en verde: %s\n' "$ok" "$mal" "$verdes"
[[ -n "$rojos_stack" ]] && printf 'Rojos por límites del stack %s (datos de compatibilidad):\n%s' "$stack" "$rojos_stack"
[[ $mal -eq 0 ]]
