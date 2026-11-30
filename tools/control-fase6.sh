#!/usr/bin/env bash
# Punto de control de la Fase 6 (13.6, F19): el agente elige pruebas por impacto y, ante una
# regresión, encuentra su primer commit malo con bisect en un worktree aparte.
# Uso: tools/control-fase6.sh
set -uo pipefail
source "$(dirname "$0")/control-comun.sh"
home_temporal fase6

paso "pruebas por impacto"
n="$(tools/impacto.sh HEAD~1 2>/dev/null | json "len(d['pruebas'])")"
[[ "$n" -ge 1 ]] && bien "tools/impacto.sh HEAD~1 propone $n pruebas" || falla "impacto: $n"

paso "bisect"
antes="$(git status --porcelain)"
repo="$HOP_HOME/juguete"
mkdir -p "$repo" && git -C "$repo" init -q
for i in 1 2 3 4 5 6; do
  echo "$i" > "$repo/n"; if [[ $i -ge 4 ]]; then echo malo > "$repo/estado"; else echo bueno > "$repo/estado"; fi
  git -C "$repo" add -A && git -C "$repo" -c user.email=t@t -c user.name=t commit -qm "paso $i"
done
r="$(HOP_BISECT_REPO="$repo" tools/bisect.sh "$(git -C "$repo" rev-list --max-parents=0 HEAD)" HEAD -- sh -c 'grep -q bueno estado')"
m="$(printf '%s' "$r" | json "d['mensaje']")"
[[ "$m" == "paso 4" ]] && bien "bisect encuentra el primer commit malo (paso 4)" || falla "bisect: $r"
[[ "$(git -C "$repo" worktree list | wc -l | tr -d ' ')" == 1 ]] && bien "no deja worktrees" || falla "quedó un worktree"
[[ "$(git status --porcelain)" == "$antes" ]] && bien "el checkout de Hop no cambió" || falla "el checkout cambió"
fin
