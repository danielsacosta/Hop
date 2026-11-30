# Funciones de los puntos de control de las fases 3 a 7 (13.6). Se carga con `source`.
raiz="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$raiz"
dev="$raiz/hop-home-dev"
hop="$raiz/target/debug/hop"
ok=0; mal=0
paso() { printf '\n▶ %s\n' "$1"; }
bien() { ok=$((ok + 1)); printf '  ✓ %s\n' "$1"; }
falla() { mal=$((mal + 1)); printf '  ✗ %s\n' "$1"; }
json() { python3 -I -c "import json,sys; d=json.load(sys.stdin); print(eval(sys.argv[1]))" "$1"; }
fin() { printf '\n%d bien, %d mal\n' "$ok" "$mal"; [[ $mal == 0 ]]; }

# HOP_HOME temporal que enlaza lo ya bajado en hop-home-dev/ (stacks, descargas, suites, apitrace).
home_temporal() {
  home="$(mktemp -d -t "hop-home-$1")"
  trap 'pkill -f "$home" 2>/dev/null; rm -rf "${home:?}"' EXIT
  for d in stacks descargas conformance herramientas; do
    [[ -e "$dev/$d" ]] && ln -s "$dev/$d" "$home/$d"
  done
  export HOP_HOME="$home"
}

# Steam «instalado» sin el cliente real: el bottle `steam` del stack, un Steam.exe de marca y la
# biblioteca de fixtures/steam.
steam_de_prueba() {
  "$hop" bottle create --stack "$1" --kind steam --id steam >/dev/null
  steam="$HOP_HOME/Steam/prefix/drive_c/Program Files (x86)/Steam"
  mkdir -p "$steam"
  cp -R "$raiz/fixtures/steam/." "$steam/"
  printf 'MZ' > "$steam/Steam.exe"
}

compilar() { cargo build -q -p hop-cli; }
