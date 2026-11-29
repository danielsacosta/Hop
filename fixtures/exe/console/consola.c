/* Exe de consola para L1 (spec 10.2): imprime una línea, escribe un archivo si se le pide y sale
 * con el código que reciba; con «colgar» no termina nunca (para el timeout). Se compila con tools/fixtures.sh. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>

int main(int argc, char **argv) {
    printf("hola desde hop\n");
    fflush(stdout);
    if (argc > 1 && strcmp(argv[1], "colgar") == 0) for (;;) Sleep(1000);
    if (argc > 2) {
        FILE *f = fopen(argv[2], "w");
        if (!f) return 3;
        fputs("partida", f);
        fclose(f);
    }
    return argc > 1 ? atoi(argv[1]) : 0;
}
