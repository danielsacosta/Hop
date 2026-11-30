#!/usr/bin/env bash
# Compila el envoltorio de steamwebhelper.exe (crates/hop-core/recursos/steamwebhelper/) para
# 64 y 32 bits. hop-core embebe los .exe; se vuelve a correr solo si cambia hop-webhelper.c.
#
# Necesita: mingw-w64.
set -euo pipefail
d="$(cd "$(dirname "$0")/.." && pwd)/crates/hop-core/recursos/steamwebhelper"
x86_64-w64-mingw32-gcc -municode -mwindows -O2 -s -Wall -o "$d/hop-webhelper64.exe" "$d/hop-webhelper.c"
i686-w64-mingw32-gcc -municode -mwindows -O2 -s -Wall -o "$d/hop-webhelper32.exe" "$d/hop-webhelper.c"
ls -l "$d"/*.exe
