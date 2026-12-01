/*
 * inv7_oracle.c — esegue una funzione interna di inv7.ocx sul binario
 * originale a 32 bit e stampa il risultato.
 *
 * Uso:
 *   inv7_oracle.exe <percorso inv7.ocx> <indirizzo> <firma> [argomenti...]
 *
 * Firme: i1 (int -> int), i3 (int,int,int -> int), ch (char -> int).
 * L'indirizzo è quello Ghidra, con image base 0x60000000; l'RVA viene
 * calcolato rispetto alla base effettiva restituita da LoadLibrary.
 *
 * Non è un sostituto del runtime: è l'oracolo di riferimento per le prove
 * delle funzioni leaf pure, senza stato globale e senza chiamate.
 */
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>

typedef int(__cdecl *fn_i1)(int);
typedef int(__cdecl *fn_i3)(int, int, int);
typedef int(__cdecl *fn_ch)(char);
typedef double(__cdecl *fn_d2)(double, double);

int main(int argc, char **argv) {
    if (argc < 4) {
        fprintf(stderr, "uso: %s <inv7.ocx> <indirizzo> <i1|i3|ch> [argomenti]\n", argv[0]);
        return 2;
    }
    HMODULE module = LoadLibraryA(argv[1]);
    if (!module) {
        fprintf(stderr, "LoadLibrary fallita: %lu\n", GetLastError());
        return 3;
    }
    unsigned long address = strtoul(argv[2], NULL, 16);
    unsigned long base = (unsigned long)(uintptr_t)module;
    unsigned long rva = address - 0x60000000UL;
    void *entry = (void *)(uintptr_t)(base + rva);
    const char *signature = argv[3];
    if (strcmp(signature, "i1") == 0) {
        int value = argc > 4 ? atoi(argv[4]) : 0;
        printf("%d\n", ((fn_i1)entry)(value));
    } else if (strcmp(signature, "i3") == 0) {
        int a = argc > 4 ? atoi(argv[4]) : 0;
        int b = argc > 5 ? atoi(argv[5]) : 0;
        int c = argc > 6 ? atoi(argv[6]) : 0;
        printf("%d\n", ((fn_i3)entry)(a, b, c));
    } else if (strcmp(signature, "ch") == 0) {
        int value = argc > 4 ? atoi(argv[4]) : 0;
        printf("%d\n", ((fn_ch)entry)((char)value));
    } else if (strcmp(signature, "d2") == 0) {
        double first = argc > 4 ? strtod(argv[4], NULL) : 0.0;
        double second = argc > 5 ? strtod(argv[5], NULL) : 0.0;
        double result = ((fn_d2)entry)(first, second);
        uint64_t bits = 0;
        memcpy(&bits, &result, sizeof(bits));
        printf("%016llx\n", (unsigned long long)bits);
    } else {
        fprintf(stderr, "firma sconosciuta: %s\n", signature);
        return 4;
    }
    fflush(stdout);
    return 0;
}
