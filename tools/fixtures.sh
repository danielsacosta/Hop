#!/usr/bin/env bash
# Compila los exe de prueba de fixtures/exe/ (necesita mingw-w64, P9).
set -euo pipefail
cd "$(dirname "$0")/../fixtures/exe/console"
x86_64-w64-mingw32-gcc -O2 -s -o consola64.exe consola.c
i686-w64-mingw32-gcc -O2 -s -o consola32.exe consola.c
