#!/usr/bin/env bash
# Comprueba que cada descarga de los catálogos (stacks y herramientas) siga existiendo: un release
# renombrado da 404 en una instalación nueva aunque en la Mac de desarrollo ya esté descargado.
# Solo pide los encabezados (HEAD), no baja nada.
# Uso: tools/verificar-catalogo.sh
set -uo pipefail
cd "$(dirname "$0")/.."
mal=0
for u in $(grep -ho 'https://[^"]*' crates/hop-core/catalogo/stacks.toml crates/hop-core/catalogo/herramientas.toml | sort -u); do
  c="$(curl -sIL -o /dev/null -w '%{http_code}' --max-time 30 "$u")"
  if [[ "$c" == 200 ]]; then printf '  ✓ %s\n' "$u"; else printf '  ✗ %s → %s\n' "$u" "$c"; mal=$((mal + 1)); fi
done
[[ $mal == 0 ]]
