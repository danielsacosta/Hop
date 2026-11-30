#!/usr/bin/env bash
# F19 (spec 11.2 paso 2): qué pruebas corren según lo que cambió desde <base> (por defecto HEAD,
# más lo que no está commiteado). JSON con cada comando y por qué.
# Uso: tools/impacto.sh [base]
set -euo pipefail
cd "$(dirname "$0")/.."
exec cargo xtask impacto "$@"
