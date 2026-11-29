#!/usr/bin/env bash
# Compila los exe de prueba de fixtures/exe/ (necesita mingw-w64, P9). Se corre a mano cuando
# cambia una fuente; los exe se versionan para que las pruebas no dependan de mingw.
set -euo pipefail
raiz="$(cd "$(dirname "$0")/.." && pwd)"

cd "$raiz/fixtures/exe/console"
x86_64-w64-mingw32-gcc -O2 -s -o consola64.exe consola.c
i686-w64-mingw32-gcc -O2 -s -o consola32.exe consola.c

# Corpus de hop-scan: libs de import falsas para las DLL que mingw no trae.
cd "$raiz/fixtures/exe/corpus"
libs="$(mktemp -d)"
for arch in x86_64 i686; do
  mkdir -p "$libs/$arch"
  # stdcall en 32 bits lleva @bytes; en 64 bits no hay decoración.
  suf=""; [[ $arch == i686 ]] && suf="@0"
  for d in "d3d12 D3D12CreateDevice" "xaudio2_9 XAudio2Create" "steam_api SteamAPI_Init" "vcruntime140 __std_terminate" "xinput1_3 XInputGetState" "xinput1_4 XInputGetState" "dinput8 DirectInput8Create" "dsound DirectSoundCreate8" "d3d9 Direct3DCreate9" "d3d11 D3D11CreateDevice" "mfplat MFStartup"; do
    set -- $d
    printf 'LIBRARY %s.dll\nEXPORTS\n%s%s\n' "$1" "$2" "$suf" > "$libs/$arch/$1.def"
    "$arch-w64-mingw32-dlltool" -k -d "$libs/$arch/$1.def" -l "$libs/$arch/lib$1.a"
  done
  printf 'LIBRARY dxgi.dll\nEXPORTS\nCreateDXGIFactory1%s\nCreateDXGIFactory2%s\n' "$suf" "$suf" > "$libs/$arch/dxgi.def"
  "$arch-w64-mingw32-dlltool" -k -d "$libs/$arch/dxgi.def" -l "$libs/$arch/libdxgi.a"
done

# juego | arch | defines | libs | archivos del juego (marcadores de motor y DRM)
while IFS='|' read -r juego arch defs libsj archivos; do
  [[ -z "$juego" || "$juego" == \#* ]] && continue
  dir="$raiz/fixtures/exe/corpus/$juego"
  rm -rf "$dir"; mkdir -p "$dir"
  flags=""; for d in $defs; do flags+=" -D$d"; done
  l=""; for x in $libsj; do l+=" -l$x"; done
  # shellcheck disable=SC2086
  "$arch-w64-mingw32-gcc" -O1 -s $flags -o "$dir/juego.exe" fuente.c -L"$libs/$arch" $l -luser32
  for a in $archivos; do mkdir -p "$dir/$(dirname "$a")"; : > "$dir/$a"; done
done < juegos.txt
rm -rf "$libs"
