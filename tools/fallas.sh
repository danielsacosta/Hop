#!/usr/bin/env bash
# Resume las pruebas fallidas desde los reportes JUnit: origen, suite, prueba y las primeras líneas útiles
# del error. Evita leer logs completos (implement-skill, sección 6).
# Lee target/nextest/*/junit.xml (perfil puerta de nextest) y app/test-results/**/*.xml (Vitest y Playwright
# con reporter junit). Uso: tools/fallas.sh [rust|ui]   (LINEAS=6 por defecto)
set -euo pipefail

raiz="$(cd "$(dirname "$0")/.." && pwd)"
filtro="${1:-}"

{
  [[ "$filtro" != "ui" ]] && find "$raiz/target/nextest" -name 'junit.xml' -print 2>/dev/null
  [[ "$filtro" != "rust" ]] && find "$raiz/app/test-results" -name '*.xml' -print 2>/dev/null
  true
} | python3 -I -c '
import sys, xml.etree.ElementTree as ET
raiz, lineas = sys.argv[1], int(sys.argv[2])
archivos = [l.strip() for l in sys.stdin if l.strip()]
if not archivos:
    sys.exit("Sin reportes de pruebas. ¿Corrió la puerta (tools/puerta.sh)?")
total = 0
for archivo in archivos:
    origen = "rust" if "/target/nextest/" in archivo else "ui"
    for caso in ET.parse(archivo).getroot().iter("testcase"):
        for falla in caso.findall("failure") + caso.findall("error"):
            total += 1
            suite = caso.get("classname") or ""
            nombre = caso.get("name")
            print(f"✗ {origen} · {suite} · {nombre}")
            texto = (falla.get("message") or falla.text or "").strip().splitlines()
            for l in [l for l in texto if l.strip()][:lineas]:
                print(f"    {l.strip()}")
print(f"{total} prueba(s) fallida(s)." if total else "Todas las pruebas pasaron.")
' "$raiz" "${LINEAS:-6}"
