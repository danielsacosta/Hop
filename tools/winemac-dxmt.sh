#!/usr/bin/env bash
# Compila el winemac.so de Wine 11.21 con tools/parches/winemac-dxmt-11.21.patch, que exporta
# `macdrv_functions` para que DXMT cree su vista de Metal (stack wine-11.21-hop2+dxmt-0.80).
# Deja winemac-dxmt-11.21-hop1.tar.gz (con x86_64-unix/winemac.so) y su sha256 para el catálogo.
#
# Necesita: Xcode Command Line Tools, Rosetta, bison 3 (`brew install bison`) y mingw-w64.
# Uso: tools/winemac-dxmt.sh <carpeta de trabajo> [carpeta de salida]
set -euo pipefail

raiz="$(cd "$(dirname "$0")/.." && pwd)"
trabajo="${1:?carpeta de trabajo}"
salida="${2:-$trabajo}"
version="11.21"
fuente="https://dl.winehq.org/wine/source/11.x/wine-$version.tar.xz"
sha_fuente="$(cat "$raiz/tools/parches/wine-$version.sha256")"
bison="/opt/homebrew/opt/bison/bin"
[[ -x "$bison/bison" ]] || { echo "falta bison 3: brew install bison" >&2; exit 2; }

mkdir -p "$trabajo" "$salida"
cd "$trabajo"
[[ -f "wine-$version.tar.xz" ]] || curl -sSfL -o "wine-$version.tar.xz" "$fuente"
echo "$sha_fuente  wine-$version.tar.xz" | shasum -a 256 -c - >/dev/null
rm -rf "wine-$version"
tar xf "wine-$version.tar.xz"
cd "wine-$version"
patch -p1 < "$raiz/tools/parches/winemac-dxmt-$version.patch" >/dev/null

# El Wine del stack es x86_64 (corre bajo Rosetta): winemac.so también.
PATH="$bison:$PATH" arch -x86_64 ./configure --enable-archs=x86_64 \
  --without-freetype --without-gnutls --without-gstreamer --without-sdl --without-cups \
  --without-sane --without-gphoto --without-krb5 --without-netapi --without-pcap --without-usb \
  --without-v4l2 --without-vulkan --without-opencl --without-pcsclite --without-inotify \
  --without-unwind --without-ffmpeg >/dev/null
PATH="$bison:$PATH" arch -x86_64 make -j"$(sysctl -n hw.ncpu)" dlls/winemac.drv/winemac.so >/dev/null

nm -gU dlls/winemac.drv/winemac.so | grep -q " _macdrv_functions$" || { echo "winemac.so sin macdrv_functions" >&2; exit 1; }
empaque="$(mktemp -d)"
mkdir -p "$empaque/x86_64-unix"
cp dlls/winemac.drv/winemac.so "$empaque/x86_64-unix/"
tar -czf "$salida/winemac-dxmt-$version-hop1.tar.gz" -C "$empaque" x86_64-unix
rm -rf "${empaque:?}"
shasum -a 256 "$salida/winemac-dxmt-$version-hop1.tar.gz"
