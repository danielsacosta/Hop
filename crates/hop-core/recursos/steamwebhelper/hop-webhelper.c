/*
 * Envoltorio de steamwebhelper.exe (pedido del usuario: la interfaz de Steam se veía negra).
 *
 * El Chromium de Steam (CEF) multiproceso pinta su ventana en negro bajo Wine en macOS. Hop pone
 * este programa en lugar de steamwebhelper.exe, renombra el de Valve a steamwebhelper_real.exe y
 * le agrega --single-process al proceso principal (el que no lleva --type=). Steam se lanza con
 * -noverifyfiles para que no lo reemplace al verificar sus archivos.
 *
 * Se compila con tools/steamwebhelper.sh (mingw-w64), que deja hop-webhelper64.exe y
 * hop-webhelper32.exe junto a este archivo; hop-core los embebe.
 */
#include <windows.h>
#include <stdlib.h>
#include <wchar.h>

#define REAL L"steamwebhelper_real.exe"
#define EXTRA L"--single-process"

/* Lo que sigue al nombre del programa en la línea de comandos. */
static const wchar_t *cola(void)
{
    const wchar_t *c = GetCommandLineW();
    int comillas = 0;
    while (*c) {
        if (*c == L'"')
            comillas = !comillas;
        else if (*c == L' ' && !comillas)
            break;
        c++;
    }
    while (*c == L' ')
        c++;
    return c;
}

int wmain(void)
{
    wchar_t real[MAX_PATH];
    DWORD n = GetModuleFileNameW(NULL, real, MAX_PATH);
    if (n == 0 || n >= MAX_PATH)
        return 1;
    wchar_t *barra = wcsrchr(real, L'\\');
    if (!barra || (size_t)(barra + 1 - real) + wcslen(REAL) >= MAX_PATH)
        return 1;
    wcscpy(barra + 1, REAL);

    const wchar_t *args = cola();
    const wchar_t *extra = wcsstr(args, L"--type=") ? L"" : EXTRA;
    size_t cap = wcslen(real) + wcslen(args) + wcslen(extra) + 8;
    wchar_t *linea = calloc(cap, sizeof(wchar_t));
    if (!linea)
        return 1;
    _snwprintf(linea, cap, L"\"%ls\" %ls %ls", real, args, extra);

    STARTUPINFOW si = {sizeof si};
    PROCESS_INFORMATION pi;
    if (!CreateProcessW(real, linea, NULL, NULL, TRUE, 0, NULL, NULL, &si, &pi))
        return 1;
    WaitForSingleObject(pi.hProcess, INFINITE);
    DWORD codigo = 1;
    GetExitCodeProcess(pi.hProcess, &codigo);
    return (int)codigo;
}
