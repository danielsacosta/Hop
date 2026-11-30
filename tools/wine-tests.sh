#!/usr/bin/env bash
# L2 (F15): compila las pruebas de conformance de Wine 11.21 (d3d8, d3d9, d3d10core, d3d11, dxgi)
# para i386 y x86_64 con mingw-w64 y las instala en <HOP_HOME>/conformance/wine-11.21/, donde las
# busca `hop conformance`.
#
# Necesita: Xcode Command Line Tools, Rosetta, bison 3 (`brew install bison`) y mingw-w64.
# Uso: tools/wine-tests.sh <carpeta de trabajo> <HOP_HOME>
set -euo pipefail

raiz="$(cd "$(dirname "$0")/.." && pwd)"
trabajo="${1:?carpeta de trabajo}"
destino="${2:?HOP_HOME donde instalar}"
version="11.21"
fuente="https://dl.winehq.org/wine/source/11.x/wine-$version.tar.xz"
sha_fuente="$(cat "$raiz/tools/parches/wine-$version.sha256")"
bison="/opt/homebrew/opt/bison/bin"
[[ -x "$bison/bison" ]] || { echo "falta bison 3: brew install bison" >&2; exit 2; }

mkdir -p "$trabajo"
cd "$trabajo"
[[ -f "wine-$version.tar.xz" ]] || curl -sSfL -o "wine-$version.tar.xz" "$fuente"
echo "$sha_fuente  wine-$version.tar.xz" | shasum -a 256 -c - >/dev/null
if [[ ! -f "wine-$version/Makefile" ]]; then
  rm -rf "wine-$version"
  tar xf "wine-$version.tar.xz"
  (cd "wine-$version" && PATH="$bison:$PATH" arch -x86_64 ./configure --enable-archs=i386,x86_64 \
    --without-freetype --without-gnutls --without-gstreamer --without-sdl --without-cups \
    --without-sane --without-gphoto --without-krb5 --without-netapi --without-pcap --without-usb \
    --without-v4l2 --without-vulkan --without-opencl --without-pcsclite --without-inotify \
    --without-unwind --without-ffmpeg >/dev/null)
fi
cd "wine-$version"

objetivos=(dlls/d3d8/tests/i386-windows/d3d8_test.exe)
for s in d3d9 d3d10core d3d11 dxgi; do
  for a in i386 x86_64; do objetivos+=("dlls/$s/tests/$a-windows/${s}_test.exe"); done
done
PATH="$bison:$PATH" arch -x86_64 make -j"$(sysctl -n hw.ncpu)" "${objetivos[@]}" >/dev/null

for o in "${objetivos[@]}"; do
  arch_dir="$(basename "$(dirname "$o")")"
  mkdir -p "$destino/conformance/wine-$version/$arch_dir"
  cp "$o" "$destino/conformance/wine-$version/$arch_dir/"
done
echo "instaladas ${#objetivos[@]} pruebas en $destino/conformance/wine-$version"
