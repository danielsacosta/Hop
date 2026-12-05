#!/usr/bin/env bash
# Compila el wow64cpu.dll de Wine 11.21 con tools/parches/wow64cpu-retf-11.21.patch: el paso de 32 a
# 64 bits con `retf` en vez de `ljmp *mem`, que bajo Rosetta 2 deja de cambiar de modo y cuelga todo
# programa .NET de 32 bits (bug 58197 de WineHQ; por ejemplo, el instalador de la EA app).
# Deja wow64cpu-retf-11.21-hop2.tar.gz (con x86_64-windows/wow64cpu.dll) y su sha256 para el catálogo.
#
# Necesita: Xcode Command Line Tools, Rosetta, bison 3 (`brew install bison`) y mingw-w64.
# Uso: tools/wow64cpu-retf.sh <carpeta de trabajo> [carpeta de salida]
set -euo pipefail

raiz="$(cd "$(dirname "$0")/.." && pwd)"
trabajo="${1:?carpeta de trabajo}"
salida="${2:-$trabajo}"
version="11.21"
fuente="https://dl.winehq.org/wine/source/11.x/wine-$version.tar.xz"
sha_fuente="$(cat "$raiz/tools/parches/wine-$version.sha256")"
bison="/opt/homebrew/opt/bison/bin"
[[ -x "$bison/bison" ]] || { echo "falta bison 3: brew install bison" >&2; exit 2; }
command -v x86_64-w64-mingw32-strip >/dev/null || { echo "falta mingw-w64: brew install mingw-w64" >&2; exit 2; }

mkdir -p "$trabajo" "$salida"
salida="$(cd "$salida" && pwd)"
cd "$trabajo"
[[ -f "wine-$version.tar.xz" ]] || curl -sSfL -o "wine-$version.tar.xz" "$fuente"
echo "$sha_fuente  wine-$version.tar.xz" | shasum -a 256 -c - >/dev/null
rm -rf "wine-$version" build
tar xf "wine-$version.tar.xz"
(cd "wine-$version" && patch -p1 < "$raiz/tools/parches/wow64cpu-retf-$version.patch" >/dev/null)

# wow64cpu.dll es PE de 64 bits; la compilación necesita las dos arquitecturas para el modo WoW64.
mkdir build
cd build
PATH="$bison:$PATH" arch -x86_64 "../wine-$version/configure" CC="clang -arch x86_64" \
  --enable-archs=i386,x86_64 --disable-tests \
  --without-freetype --without-gnutls --without-gstreamer --without-sdl --without-cups \
  --without-sane --without-gphoto --without-krb5 --without-netapi --without-pcap --without-usb \
  --without-v4l2 --without-vulkan --without-opencl --without-pcsclite --without-inotify \
  --without-ffmpeg >/dev/null
PATH="$bison:$PATH" arch -x86_64 make -j"$(sysctl -n hw.ncpu)" dlls/wow64cpu/x86_64-windows/wow64cpu.dll >/dev/null

empaque="$(mktemp -d)"
mkdir -p "$empaque/x86_64-windows"
cp dlls/wow64cpu/x86_64-windows/wow64cpu.dll "$empaque/x86_64-windows/"
x86_64-w64-mingw32-strip "$empaque/x86_64-windows/wow64cpu.dll"
tar -czf "$salida/wow64cpu-retf-$version-hop2.tar.gz" -C "$empaque" x86_64-windows
rm -rf "${empaque:?}"
shasum -a 256 "$salida/wow64cpu-retf-$version-hop2.tar.gz"
