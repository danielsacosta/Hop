#!/usr/bin/env bash
# F19 (spec 11.2 paso 5): primer commit malo entre <bueno> y <malo> con una prueba como criterio.
# Corre en un worktree aparte, así el checkout de trabajo no cambia; al terminar lo borra.
# La prueba sale con 0 si el commit es bueno, 125 para saltarlo y cualquier otro código si es malo.
#
# Uso: tools/bisect.sh <bueno> <malo> -- <comando de prueba…>   (HOP_BISECT_REPO: otro repo)
# Ejemplo: tools/bisect.sh fase-1-ok HEAD -- cargo nextest run -p hop-core -E 'test(coverage)'
set -euo pipefail

raiz="${HOP_BISECT_REPO:-$(cd "$(dirname "$0")/.." && pwd)}"
bueno="${1:?commit bueno}"; malo="${2:?commit malo}"; shift 2
[[ "${1:-}" == "--" ]] && shift
[[ $# -gt 0 ]] || { echo "falta el comando de prueba después de --" >&2; exit 2; }

arbol="$(mktemp -d -t hop-bisect)"
limpiar() { git -C "$raiz" worktree remove --force "$arbol" >/dev/null 2>&1 || true; rm -rf "${arbol:?}"; }
trap limpiar EXIT
git -C "$raiz" worktree add --detach "$arbol" "$malo" >/dev/null 2>&1
cd "$arbol"
# Comparte la caché de compilación del repo para no recompilar todo en cada paso.
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$raiz/target/bisect}"
git bisect start "$malo" "$bueno" >/dev/null
# La salida de git se lee en inglés aunque el sistema esté en otro idioma.
salida="$(LC_ALL=C git bisect run "$@" 2>&1 || true)"
primero="$(printf '%s\n' "$salida" | sed -n 's/^\([0-9a-f]\{7,\}\) is the first bad commit$/\1/p' | head -1)"
pasos="$(printf '%s\n' "$salida" | grep -c '^running' || true)"
git bisect reset >/dev/null 2>&1 || true
if [[ -z "$primero" ]]; then
  printf '{"primer_commit_malo": null, "pasos": %s}\n' "$pasos"
  printf '%s\n' "$salida" | tail -5 >&2
  exit 1
fi
mensaje="$(git -C "$raiz" log -1 --format=%s "$primero")"
python3 -I -c 'import json,sys; print(json.dumps({"primer_commit_malo": sys.argv[1], "mensaje": sys.argv[2], "pasos": int(sys.argv[3])}, ensure_ascii=False))' "$primero" "$mensaje" "$pasos"
