/*
 * money_oracle.c — esegue una funzione interna di un binario originale a 32 bit
 * e stampa il risultato. È l'oracolo dei calcoli: la funzione "vera" gira nel
 * binario del 1999, non in una riscrittura.
 *
 * Evoluzione di `inv7_oracle.c`: quello copriva solo `int`, `char` e `double` di
 * `inv7.ocx`. I calcoli di Money vivono in `mploan.dll`, `taxutil.dll`,
 * `mnyob99.dll` e parlano in **CY** (intero a 1/10000) e in **VARIANT**, quindi
 * servono firme per quei tipi, più la possibilità di passare il percorso di un
 * archivio `.mny` come BSTR (è così che l'originale apre un archivio).
 *
 * Uso:
 *   money_oracle.exe <binario> <indirizzo> <firma> [argomenti...]
 *
 * Firme:
 *   i0            -> int
 *   i1 a          -> int
 *   i2 a b        -> int
 *   i3 a b c      -> int
 *   d1 x          -> double
 *   d2 x y        -> double
 *   cy1 a         -> CY in ingresso e in uscita (a è in unità, es. 1936.27)
 *   cy2 a b       -> CY, CY -> CY
 *   cy3 a b c     -> CY, CY, CY -> CY
 *   var4 a        -> VARIANT (VT_I4) per valore
 *   var8 x        -> VARIANT (VT_R8) per valore
 *   varcy a       -> VARIANT (VT_CY) per valore
 *   path <file>   -> BSTR con il percorso assoluto: l'archivio .mny
 *
 * L'indirizzo è quello di Ghidra (quello del corpus). L'RVA viene ricavato
 * dall'ImageBase scritto nell'header PE del binario caricato, quindi non serve
 * sapere a quale base è stato mappato: vale per inv7 (0x60000000), mploan
 * (0x20d00000), taxutil e mnyob99 senza costanti da ricordare.
 *
 * Non è un sostituto del runtime: è l'oracolo di riferimento per le funzioni
 * leaf, senza stato globale e senza chiamate. Quando una funzione richiede
 * stato (COM, oggetti, database aperto) la prova scende al valore visibile,
 * come prescrive la regola di prova del piano.
 */
#include <windows.h>
#include <oleauto.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>

typedef int(__cdecl *fn_i0)(void);
typedef int(__cdecl *fn_i1)(int);
typedef int(__cdecl *fn_i2)(int, int);
typedef int(__cdecl *fn_i3)(int, int, int);
typedef double(__cdecl *fn_d1)(double);
typedef double(__cdecl *fn_d2)(double, double);
typedef int64_t(__cdecl *fn_cy1)(int64_t);
typedef int64_t(__cdecl *fn_cy2)(int64_t, int64_t);
typedef int64_t(__cdecl *fn_cy3)(int64_t, int64_t, int64_t);
typedef VARIANT(__cdecl *fn_var1)(VARIANT);
typedef int(__cdecl *fn_path1)(BSTR);

/** ImageBase dichiarata nell'header PE del modulo caricato. */
static uintptr_t pe_image_base(HMODULE module) {
    const unsigned char *base = (const unsigned char *)module;
    if (!base) {
        return 0;
    }
    const IMAGE_DOS_HEADER *dos = (const IMAGE_DOS_HEADER *)base;
    if (dos->e_magic != IMAGE_DOS_SIGNATURE) {
        return 0;
    }
    const IMAGE_NT_HEADERS32 *nt = (const IMAGE_NT_HEADERS32 *)(base + dos->e_lfanew);
    if (nt->Signature != IMAGE_NT_SIGNATURE) {
        return 0;
    }
    return (uintptr_t)nt->OptionalHeader.ImageBase;
}

/** Punto d'ingresso reale: indirizzo Ghidra meno ImageBase più base effettiva. */
static void *entry_point(HMODULE module, unsigned long address) {
    uintptr_t image_base = pe_image_base(module);
    if (image_base == 0) {
        image_base = 0x60000000UL;
    }
    unsigned long rva = (unsigned long)(address - (unsigned long)image_base);
    return (void *)((uintptr_t)module + rva);
}

/** Decimale in CY: 1 unità = 10000. */
static int64_t parse_cy(const char *text) {
    if (!text) {
        return 0;
    }
    double value = strtod(text, NULL);
    return (int64_t)(value * 10000.0 + (value < 0 ? -0.5 : 0.5));
}

static void print_cy(int64_t value) {
    printf("%lld %lld.%04lld\n", (long long)value, (long long)(value / 10000),
           (long long)llabs(value % 10000));
}

static void print_variant(const VARIANT *value) {
    switch (value->vt) {
    case VT_I4:
        printf("VT_I4 %ld\n", (long)value->lVal);
        break;
    case VT_R8:
        printf("VT_R8 %.17g\n", value->dblVal);
        break;
    case VT_CY:
        printf("VT_CY ");
        print_cy(value->cyVal.int64);
        break;
    case VT_BOOL:
        printf("VT_BOOL %d\n", value->boolVal ? 1 : 0);
        break;
    case VT_EMPTY:
        printf("VT_EMPTY\n");
        break;
    default:
        printf("VT_%u\n", (unsigned)value->vt);
        break;
    }
}

/*
 * `_RoundToInt` (inv7:6006a5c3) non restituisce il valore: lo scrive nella metà
 * alta dello slot dove gli è arrivato il `double`, cioè nello stack del
 * chiamante (dopo `fadd/fsub` di 0,5 e un troncamento). Per leggere il
 * risultato bisogna quindi tenere sotto controllo quel pezzo di stack: si
 * spinge il `double`, si chiama, poi si legge il dword alto dello slot.
 */
static int call_round_from_argslot(void *entry, double value) {
    int result = 0;
    __asm {
        mov ecx, entry
        sub esp, 8
        fld qword ptr [value]
        fstp qword ptr [esp]
        call ecx
        mov eax, dword ptr [esp + 4]
        add esp, 8
        mov result, eax
    }
    return result;
}

/*
 * `RoundingHelper` (inv7:60019ac7) arrotonda un intero a uno scaglione preso da
 * una tabella passata per puntatore: `(param_1 / passo) * passo`, con
 * `param_1 += passo - 1` quando l'ultimo argomento è diverso da zero (=per
 * eccesso). L'oracolo costruisce qui la tabella degli scaglioni del budget
 * (nessuno, 100, 1000, 10000) e la passa all'originale: è l'unico modo di
 * interrogare una funzione che vuole un array.
 */
static int call_rounding_helper(void *entry, int value, int level, int ceiling) {
    int table[4] = {1, 100, 1000, 10000};
    int result = 0;
    __asm {
        mov ecx, entry
        push ceiling
        lea eax, table
        push eax
        push level
        push value
        call ecx
        add esp, 16
        mov result, eax
    }
    return result;
}

/*
 * Telemetria delle eccezioni: quando una funzione dell'originale tocca memoria
 * che non ha preparato, il processo muore e la shell riporta un `127` nudo.
 * Con questa guardia l'oracolo stampa l'ultima chiamata tentata, il codice di
 * eccezione e l'indirizzo che ha fatto fault, che è quello che serve per
 * decidere se una via è morta e dove.
 */
static DWORD g_fault_code = 0;
static void *g_fault_addr = NULL;
static const char *g_step = "avvio";

static int seh_filter(unsigned int code, struct _EXCEPTION_POINTERS *info) {
    g_fault_code = code;
    g_fault_addr = info->ExceptionRecord->ExceptionAddress;
    return EXCEPTION_EXECUTE_HANDLER;
}

/* GUID per il motore OFD: due CLSID accettati da `DllGetClassObject`. */
typedef struct { unsigned long a; unsigned short b; unsigned short c; unsigned char d[8]; } ora_guid;

/* Apre `mny` col motore COM e restituisce il `COfdFile` in un buffer nuovo
   (da liberare con `free`), piu` i moduli in `*od_out`/`*ou_out`. NULL se
   l'apertura non riesce. Convenzione letta nel decompilato:
   `DllGetClassObject`, `CreateInstance`, slot 0x24 del motore con
   `(BSTR percorso, BSTR vuoto, BSTR GUID paese, 0, &IOfdFile)`, poi
   `COfdFile(IOfdFile*, 1)` (mscofd 0x29e01740). */
static void *ora_apri_file(HMODULE msofd, int which, const char *country,
                           const char *mny, const char *od_path,
                           const char *ou_path, HMODULE *od_out, HMODULE *ou_out)
{
    static const ora_guid clsids[2] = {
        {0x7C529E79UL, 0x7834, 0x11D2, {0xB1, 0xEB, 0x00, 0x00, 0xF8, 0x7A, 0x53, 0xFF}},
        {0x7C529E7AUL, 0x7834, 0x11D2, {0xB1, 0xEB, 0x00, 0x00, 0xF8, 0x7A, 0x53, 0xFF}},
    };
    static const ora_guid iid_unknown = {0, 0, 0, {0xC0, 0, 0, 0, 0, 0, 0, 0x46}};
    static const ora_guid iid_classfactory = {1, 0, 0, {0xC0, 0, 0, 0, 0, 0, 0, 0x46}};
    typedef HRESULT(__stdcall * pfn_dgco)(const ora_guid *, const ora_guid *, void **);
    typedef HRESULT(__stdcall * pfn_create)(void *, void *, const ora_guid *, void **);
    typedef HRESULT(__stdcall * pfn_slot)(void *, BSTR, BSTR, BSTR, long, void **);
    wchar_t wbuf[MAX_PATH];
    char full[MAX_PATH], p_od[MAX_PATH], p_ou[MAX_PATH];
    BSTR bpath, bempty, bcountry;
    void *pcf = NULL, *punk = NULL, *pifile = NULL, *file = NULL;
    HMODULE od, ou;

    *od_out = NULL;
    *ou_out = NULL;
    if (!mny || !country || !od_path || !ou_path) return NULL;
    if (!GetFullPathNameA(mny, sizeof(full), full, NULL)) strcpy(full, mny);
    MultiByteToWideChar(CP_ACP, 0, full, -1, wbuf, MAX_PATH);
    bpath = SysAllocString(wbuf);
    MultiByteToWideChar(CP_ACP, 0, country, -1, wbuf, MAX_PATH);
    bcountry = SysAllocString(wbuf);
    bempty = SysAllocString(L"");
    GetFullPathNameA(od_path, sizeof(p_od), p_od, NULL);
    GetFullPathNameA(ou_path, sizeof(p_ou), p_ou, NULL);
    /* Le dipendenze vanno cercate nella cartella del DLL. */
    od = LoadLibraryExA(p_od, NULL, LOAD_WITH_ALTERED_SEARCH_PATH);
    ou = LoadLibraryExA(p_ou, NULL, LOAD_WITH_ALTERED_SEARCH_PATH);
    if (od && ou) {
        pfn_dgco dgco = (pfn_dgco)GetProcAddress(msofd, "DllGetClassObject");
        g_step = "motore";
        __try {
            HRESULT hr = dgco(&clsids[which], &iid_classfactory, &pcf);
            if (hr >= 0 && pcf) {
                hr = ((pfn_create)(*(void ***)pcf)[3])(pcf, NULL, &iid_unknown, &punk);
                if (hr >= 0 && punk) {
                    g_step = "apertura (slot 0x24)";
                    hr = ((pfn_slot)(*(void ***)punk)[9])(punk, bpath, bempty, bcountry, 0,
                                                          &pifile);
                    if (hr >= 0 && pifile) {
                        uintptr_t ib_od = pe_image_base(od);
                        void *fn_cofd = (void *)((char *)od + (0x29e01740UL - ib_od));
                        file = (void *)calloc(1, 0x100);
                        g_step = "costruttore COfdFile";
                        __asm {
                            mov ecx, file
                            push 1
                            push pifile
                            call fn_cofd
                        }
                    }
                }
            }
        } __except (seh_filter(GetExceptionCode(), GetExceptionInformation())) {
            printf("fault: passo=%s codice=%08x indirizzo=%08x\n", g_step, g_fault_code,
                   (unsigned int)(unsigned long long)g_fault_addr);
            if (file) { free(file); file = NULL; }
        }
    }
    SysFreeString(bpath);
    SysFreeString(bempty);
    SysFreeString(bcountry);
    if (!file) {
        if (od) FreeLibrary(od);
        if (ou) FreeLibrary(ou);
        return NULL;
    }
    *od_out = od;
    *ou_out = ou;
    return file;
}

int main(int argc, char **argv) {
    if (argc < 4) {
        fprintf(stderr,
                "uso: %s <binario> <indirizzo Ghidra> <firma> [argomenti]\n"
                "firme: i0 i1 i2 i3 i4 ctor ptr gptr vtdump crtlcr open docopen cydiv d1 d2 dr rh dii ii2 cy1 cy2 cy3 var4 var8 varcy path\n"
                "       (dr: double in ingresso, intero letto dallo slot argomento)\n",
                argv[0]);
        return 2;
    }
    /* Le DLL di Money dipendono da MFC42 e da altre DLL nella stessa cartella:
       senza `LOAD_WITH_ALTERED_SEARCH_PATH` Windows non cerca accanto al file e
       la LoadLibrary fallisce con 126 (modulo non trovato). */
    /* `LOAD_WITH_ALTERED_SEARCH_PATH` cerca le dipendenze accanto al modulo
       **solo se il percorso è assoluto**: con un percorso relativo Windows torna
       alla ricerca standard, non trova mfc42/mnyutil/mscofd accanto alla DLL e
       fallisce con 126 (modulo non trovato). Qui il percorso viene reso
       assoluto prima della LoadLibrary. */
    char module_path[MAX_PATH];
    if (!GetFullPathNameA(argv[1], MAX_PATH, module_path, NULL)) {
        fprintf(stderr, "percorso non risolvibile: %s\n", argv[1]);
        return 3;
    }
    HMODULE module = LoadLibraryExA(module_path, NULL, LOAD_WITH_ALTERED_SEARCH_PATH);
    if (!module) {
        DWORD error = GetLastError();
        fprintf(stderr, "LoadLibrary fallita su %s (assoluto %s): %lu\n", argv[1], module_path,
                error);
        return 3;
    }
    unsigned long address = strtoul(argv[2], NULL, 16);
    void *entry = entry_point(module, address);
    const char *signature = argv[3];

    /* Diagnostica: carica soltanto il modulo e dichiara la base effettiva.
       Serve a distinguere «non carica» da «carica ma la funzione non è quella»
       quando una DLL dipende da altre DLL della stessa cartella. */
    if (strcmp(signature, "load") == 0) {
        printf("ok base=%p image_base=%p entry=%p\n", (void *)module,
               (void *)pe_image_base(module), entry);
        fflush(stdout);
        return 0;
    }
    const char *arg1 = argc > 4 ? argv[4] : NULL;
    const char *arg2 = argc > 5 ? argv[5] : NULL;
    const char *arg3 = argc > 6 ? argv[6] : NULL;

    if (strcmp(signature, "i0") == 0) {
        printf("%d\n", ((fn_i0)entry)());
    } else if (strcmp(signature, "i1") == 0) {
        printf("%d\n", ((fn_i1)entry)(arg1 ? atoi(arg1) : 0));
    } else if (strcmp(signature, "i2") == 0) {
        printf("%d\n", ((fn_i2)entry)(arg1 ? atoi(arg1) : 0, arg2 ? atoi(arg2) : 0));
    } else if (strcmp(signature, "i3") == 0) {
        printf("%d\n", ((fn_i3)entry)(arg1 ? atoi(arg1) : 0, arg2 ? atoi(arg2) : 0,
                                      arg3 ? atoi(arg3) : 0));
    } else if (strcmp(signature, "d1") == 0) {
        double result = ((fn_d1)entry)(arg1 ? strtod(arg1, NULL) : 0.0);
        printf("%.17g\n", result);
    } else if (strcmp(signature, "d2") == 0) {
        double result = ((fn_d2)entry)(arg1 ? strtod(arg1, NULL) : 0.0,
                                       arg2 ? strtod(arg2, NULL) : 0.0);
        printf("%.17g\n", result);
    } else if (strcmp(signature, "dr") == 0) {
        printf("%d\n", call_round_from_argslot(entry, arg1 ? strtod(arg1, NULL) : 0.0));
    } else if (strcmp(signature, "rh") == 0) {
        printf("%d\n", call_rounding_helper(
                          entry, arg1 ? atoi(arg1) : 0, arg2 ? atoi(arg2) : 0,
                          arg3 ? atoi(arg3) : 0));
    } else if (strcmp(signature, "ptr") == 0) {
        /* Legge un puntatore globale all'indirizzo assoluto passato come primo
           argomento: serve a misurare se un modulo ha popolato i suoi dati
           (per esempio `?g_pMnyCore` a 0x10882578) subito dopo la LoadLibrary. */
        unsigned int address = arg1 ? (unsigned int)strtoul(arg1, NULL, 16) : 0;
        unsigned int value = *(unsigned int *)address;
        printf("%08x\n", value);
    } else if (strcmp(signature, "crtlcr") == 0) {
        /* Costruisce un oggetto con il costruttore in `entry` e chiama un metodo
           thiscall con tre argomenti (`unsigned`, `void *`, `int`), stampando il
           codice restituito: serve a misurare se la catena dell'originale vive
           fuori dall'applicazione. */
        void *ctor = entry;
        void *calc = (void *)strtoul(arg1, NULL, 16);
        int a1 = arg2 ? atoi(arg2) : 0;
        int a2 = arg3 ? atoi(arg3) : 0;
        unsigned char *obj = (unsigned char *)calloc(1, 4096);
        int result = -1;
        g_step = "costruttore";
        __try {
            __asm {
                mov ecx, obj
                call ctor
            }
            g_step = "metodo";
            __asm {
                mov ecx, obj
                push a2
                push 0
                push a1
                call calc
                mov result, eax
            }
            printf("codice=%d vtable=%08x\n", result, *(unsigned int *)obj);
        } __except (seh_filter(GetExceptionCode(), GetExceptionInformation())) {
            printf("fault: passo=%s codice=%08x indirizzo=%08x\n", g_step, g_fault_code,
                   (unsigned int)(unsigned long long)g_fault_addr);
        }
        free(obj);
    } else if (strcmp(signature, "open") == 0) {
        /* Prova ad aprire una fixture con una funzione dell'originale che prende
           un percorso: `void *f(char *percorso, unsigned, unsigned)`. Se il
           processo morisse senza guardia non si saprebbe né dove né perché. */
        g_step = "open";
        __try {
            void *handle = ((void *(__cdecl *)(char *, unsigned int, unsigned int))entry)(
                (char *)arg1, 0, 0);
            printf("open ok handle=%08x\n", (unsigned int)(unsigned long long)handle);
        } __except (seh_filter(GetExceptionCode(), GetExceptionInformation())) {
            printf("fault: passo=%s codice=%08x indirizzo=%08x\n", g_step, g_fault_code,
                   (unsigned int)(unsigned long long)g_fault_addr);
        }
    } else if (strcmp(signature, "docopen") == 0) {
        /* Apre una fixture con `entry` (per esempio `?HOpen`, mnyob99:1058ea79)
           e poi interroga una sonda senza argomenti (`int f(void)`,
           per esempio `?FIsDocOpen`, mnyob99:10590566). */
        void *fn_open = entry;
        void *probe = (void *)strtoul(arg2, NULL, 16);
        g_step = "HOpen";
        __try {
            void *handle = ((void *(__cdecl *)(char *, unsigned int, unsigned int))fn_open)(
                (char *)arg1, 0, 0);
            printf("HOpen handle=%08x\n", (unsigned int)(unsigned long long)handle);
            g_step = "sonda";
            printf("sonda=%d\n", ((int(__cdecl *)(void))probe)());
        } __except (seh_filter(GetExceptionCode(), GetExceptionInformation())) {
            printf("fault: passo=%s codice=%08x indirizzo=%08x\n", g_step, g_fault_code,
                   (unsigned int)(unsigned long long)g_fault_addr);
        }
    } else if (strcmp(signature, "vtdump") == 0) {
        /* Stampa i primi `arg2` puntatori della vtable dell'oggetto che sta
           all'indirizzo assoluto `arg1`: serve a identificare per indice i
           metodi di un oggetto statico come `?mnyfileCur` (0x10885940). */
        unsigned int object = arg1 ? (unsigned int)strtoul(arg1, NULL, 16) : 0;
        int count = arg2 ? atoi(arg2) : 16;
        unsigned int *vtable = *(unsigned int **)object;
        printf("oggetto=%08x vtable=%08x\n", object, (unsigned int)(unsigned long long)vtable);
        for (int i = 0; i < count; i++) {
            printf("  [%2d] %08x\n", i, vtable[i]);
        }
    } else if (strcmp(signature, "cydiv") == 0) {
        /* `CAmt` di ofdutil: costruisce l'importo con `CAmt(double, _Dnmid *)`
           (indirizzo in `entry`), poi lo divide con `CAmt::operator/(double)`
           (indirizzo in arg1) e stampa i byte del risultato in due letture:
           come intero a 64 bit e come doppio. Serve a misurare la divisione
           dell'originale senza costruire il motore oggetti. */
        void *fn_ctor = entry;
        void *fn_div = (void *)strtoul(arg1, NULL, 16);
        double value = arg2 ? strtod(arg2, NULL) : 0.0;
        double divisor = arg3 ? strtod(arg3, NULL) : 1.0;
        void *fn_dnmid = argc > 7 ? (void *)strtoul(argv[7], NULL, 16) : NULL;
        void *s_di = argc > 8 ? (void *)strtoul(argv[8], NULL, 16) : NULL;
        void *fn_init = argc > 9 ? (void *)strtoul(argv[9], NULL, 16) : NULL;
        void *dnmid = NULL;
        unsigned char *self = (unsigned char *)calloc(1, 32);
        unsigned char *ret = (unsigned char *)calloc(1, 32);
        g_step = "InitNumeric";
        __try {
            if (fn_init && s_di) {
                /* `CDenomInfo::InitInternational(unsigned lcid)` vuole una
                   locale: 0x0410 e' l'italiano. */
                __asm {
                    mov ecx, s_di
                    push 410h
                    call fn_init
                }
                printf("InitInternational (0x410) eseguita\n");
            }
            g_step = "DnmidEuro";
            if (fn_dnmid && s_di) {
                __asm {
                    mov ecx, s_di
                    call fn_dnmid
                    mov dnmid, eax
                }
                printf("dnmid=%08x\n", (unsigned int)(unsigned long long)dnmid);
            }
            g_step = "costruttore CAmt";
            __asm {
                mov ecx, self
                push dnmid
                fld qword ptr [value]
                sub esp, 8
                fstp qword ptr [esp]
                call fn_ctor
            }
            printf("CAmt da %.6f: %08x %08x %08x\n", value, *(unsigned int *)self,
                   *(unsigned int *)(self + 4), *(unsigned int *)(self + 8));
            g_step = "CAmt::operator/";
            __asm {
                mov ecx, self
                fld qword ptr [divisor]
                sub esp, 8
                fstp qword ptr [esp]
                push ret
                call fn_div
            }
            printf("diviso %.6f: %08x %08x %08x\n", divisor, *(unsigned int *)ret,
                   *(unsigned int *)(ret + 4), *(unsigned int *)(ret + 8));
        } __except (seh_filter(GetExceptionCode(), GetExceptionInformation())) {
            printf("fault: passo=%s codice=%08x indirizzo=%08x\n", g_step, g_fault_code,
                   (unsigned int)(unsigned long long)g_fault_addr);
        }
        free(self);
        free(ret);
    } else if (strcmp(signature, "gptr") == 0) {
        /* Risolve un export dati per nome e ne legge il primo dword: serve a
           misurare se un modulo ha popolato i propri globals (per esempio
           `?g_pMnyCore@@3PAUIMnyCore@@A`) subito dopo la LoadLibrary. */
        void *symbol = (void *)GetProcAddress((HMODULE)module, arg1);
        if (!symbol) {
            fprintf(stderr, "export assente: %s\n", arg1 ? arg1 : "(vuoto)");
            return 4;
        }
        printf("addr=%08x valore=%08x\n", (unsigned int)(unsigned long long)symbol,
               *(unsigned int *)symbol);
    } else if (strcmp(signature, "ctor") == 0) {
        /* Costruisce un oggetto su memoria zero e riporta se il costruttore
           (`void __thiscall(void *this)`) e' sopravvissuto. 4096 byte bastano
           per le classi di servizio di Money. */
        unsigned char *obj = (unsigned char *)calloc(1, 4096);
        void *fn = entry;
        __asm {
            mov ecx, obj
            call fn
        }
        printf("ok vtable0=%08x vtable1=%08x\n", *(unsigned int *)obj,
               *(unsigned int *)(obj + 4));
        free(obj);
    } else if (strcmp(signature, "i4") == 0) {
        int arg4 = argc > 5 ? atoi(argv[5]) : 0;
        printf("%d\n", ((int(__cdecl *)(int, int, int, int))entry)(
                          arg1 ? atoi(arg1) : 0, arg2 ? atoi(arg2) : 0,
                          arg3 ? atoi(arg3) : 0, arg4));
    } else if (strcmp(signature, "dii") == 0) {
        /* double f(double, int *, int *): le due date arrivano per indirizzo. */
        int a = arg2 ? atoi(arg2) : 0;
        int b = arg3 ? atoi(arg3) : 0;
        printf("%.10g\n", ((double(__cdecl *)(double, int *, int *))entry)(
                              arg1 ? strtod(arg1, NULL) : 0.0, &a, &b));
    } else if (strcmp(signature, "openmny") == 0) {
        /* Percorso di misura: apre l'archivio e legge dall'originale il cambio
           della valuta di base. argv[4]=clsid, argv[5]=GUID paese, argv[6]=.mny,
           argv[7]=mscofd.dll, argv[8]=ofdutil.dll. */
        int which = arg1 ? atoi(arg1) : 0;
        HMODULE od = NULL, ou = NULL;
        void *file = ora_apri_file((HMODULE)module, which, arg2, arg3,
                                   argc > 7 ? argv[7] : NULL,
                                   argc > 8 ? argv[8] : NULL, &od, &ou);
        if (!file) {
            printf("apertura: fallita\n");
        } else {
            uintptr_t ib_ou = pe_image_base(ou);
            void *fn_init = (void *)((char *)ou + (0x294a927fUL - ib_ou));
            void *fn_dnmid = (void *)((char *)ou + (0x294a92e2UL - ib_ou));
            void *fn_valid = (void *)((char *)ou + (0x294a921cUL - ib_ou));
            void *fn_base = (void *)((char *)ou + (0x294a92deUL - ib_ou));
            void *fn_rate = (void *)((char *)ou + (0x294a5687UL - ib_ou));
            void *s_di = (void *)((char *)ou + (0x294c5b38UL - ib_ou));
            void *pdnmid = NULL, *pbase = NULL;
            int valid = -1;
            __try {
                g_step = "InitFromOFD";
                __asm {
                    mov ecx, s_di
                    push file
                    call fn_init
                }
                g_step = "DnmidEuro";
                __asm {
                    mov ecx, s_di
                    call fn_dnmid
                    mov pdnmid, eax
                }
                g_step = "FIsValidDnmid";
                __asm {
                    mov ecx, s_di
                    push pdnmid
                    call fn_valid
                    mov valid, eax
                }
                g_step = "DnmidBase";
                __asm {
                    mov ecx, s_di
                    call fn_base
                    mov pbase, eax
                }
                g_step = "DExchangeCrncRate";
                printf("dnmid=%08x valido=%d dnmidBase=%08x\n",
                       (unsigned int)(unsigned long long)pdnmid, valid,
                       (unsigned int)(unsigned long long)pbase);
                printf("cambio EUR->base=%.10g  base->EUR=%.10g  EUR->EUR=%.10g\n",
                       ((double(__cdecl *)(void *, void *))fn_rate)(pdnmid, pbase),
                       ((double(__cdecl *)(void *, void *))fn_rate)(pbase, pdnmid),
                       ((double(__cdecl *)(void *, void *))fn_rate)(pdnmid, pdnmid));
            } __except (seh_filter(GetExceptionCode(), GetExceptionInformation())) {
                printf("fault: passo=%s codice=%08x indirizzo=%08x\n", g_step, g_fault_code,
                       (unsigned int)(unsigned long long)g_fault_addr);
            }
            free(file);
        }
    } else if (strcmp(signature, "conti") == 0) {
        /* Sonda separata: elenca i conti dell'archivio aperto (hcrnc e saldo).
           Stessi argomenti di `openmny`. */
        int which = arg1 ? atoi(arg1) : 0;
        HMODULE od = NULL, ou = NULL;
        void *file = ora_apri_file((HMODULE)module, which, arg2, arg3,
                                   argc > 7 ? argv[7] : NULL,
                                   argc > 8 ? argv[8] : NULL, &od, &ou);
        if (!file) {
            printf("apertura: fallita\n");
        } else {
            uintptr_t ib_od = pe_image_base(od);
            void *fn_pool = (void *)((char *)od + (0x29e01c3dUL - ib_od));
            void *fn_list = (void *)((char *)od + (0x29e10ad4UL - ib_od));
            void *fn_cur = (void *)((char *)od + (0x29e10dd3UL - ib_od));
            void *fn_cy = (void *)((char *)od + (0x29e111feUL - ib_od));
            void *fn_first = (void *)((char *)od + (0x29e04062UL - ib_od));
            void *fn_next = (void *)((char *)od + (0x29e040c2UL - ib_od));
            unsigned int pool[16] = {0}, list[16] = {0};
            int k;
            __try {
                g_step = "PoolAcctOpen";
                __asm {
                    mov ecx, file
                    lea eax, pool
                    push eax
                    call fn_pool
                }
                if (pool[0]) {
                    g_step = "ListAcctCreate";
                    __asm {
                        lea ecx, pool
                        lea eax, list
                        push eax
                        call fn_list
                    }
                }
                if (list[0]) {
                    g_step = "MoveFirst";
                    __asm {
                        lea ecx, list
                        call fn_first
                    }
                    for (k = 0; k < 24; k++) {
                        unsigned int acct[16] = {0};
                        unsigned int cy[16] = {0};
                        long long v;
                        int hcrnc, stop = 0;
                        /* Oltre l'ultimo conto `ObjCurGet` solleva un'eccezione
                           C++: la scansione si chiude invece di andare in fault. */
                        __try {
                            g_step = "AcctCurGet";
                            __asm {
                                lea ecx, list
                                lea eax, acct
                                push eax
                                call fn_cur
                            }
                            if (!acct[0] || !acct[1]) {
                                stop = 1;
                            } else {
                                g_step = "CyCurGet";
                                __asm {
                                    lea ecx, acct
                                    lea eax, cy
                                    push eax
                                    call fn_cy
                                }
                                /* `COfdCurrency` = {0, CY.Lo, CY.Hi, hcrnc}. */
                                v = ((long long)(int)cy[2] << 32) | (unsigned int)cy[1];
                                hcrnc = (int)cy[3];
                                printf("conto %2d: hcrnc=%d saldo=%lld (%.4f)\n", k, hcrnc, v,
                                       (double)v / 10000.0);
                                g_step = "MoveNext";
                                __asm {
                                    lea ecx, list
                                    call fn_next
                                }
                            }
                        } __except (EXCEPTION_EXECUTE_HANDLER) {
                            stop = 1;
                        }
                        if (stop) break;
                    }
                }
            } __except (seh_filter(GetExceptionCode(), GetExceptionInformation())) {
                printf("fault: passo=%s codice=%08x indirizzo=%08x\n", g_step, g_fault_code,
                       (unsigned int)(unsigned long long)g_fault_addr);
            }
            free(file);
        }
    } else if (strcmp(signature, "dll") == 0) {
        /* double f(long, long): due interi a 32 bit in ingresso (es. i due
           handle di valuta di `DExchangeCrncRate`), doppio in uscita. */
        long a = arg1 ? strtol(arg1, NULL, 10) : 0;
        long b = arg2 ? strtol(arg2, NULL, 10) : 0;
        printf("%.10g\n", ((double(__cdecl *)(long, long))entry)(a, b));
    } else if (strcmp(signature, "ii2") == 0) {
        /* void f(int, int, int *, int *): due ingressi, due uscite per indirizzo. */
        int o1 = 0;
        int o2 = 0;
        ((void(__cdecl *)(int, int, int *, int *))entry)(arg1 ? atoi(arg1) : 0,
                                                        arg2 ? atoi(arg2) : 0, &o1, &o2);
        printf("%d %d\n", o1, o2);
    } else if (strcmp(signature, "cy1") == 0) {
        print_cy(((fn_cy1)entry)(parse_cy(arg1)));
    } else if (strcmp(signature, "cy2") == 0) {
        print_cy(((fn_cy2)entry)(parse_cy(arg1), parse_cy(arg2)));
    } else if (strcmp(signature, "cy3") == 0) {
        print_cy(((fn_cy3)entry)(parse_cy(arg1), parse_cy(arg2), parse_cy(arg3)));
    } else if (strcmp(signature, "var4") == 0) {
        VARIANT argument;
        VariantInit(&argument);
        argument.vt = VT_I4;
        argument.lVal = arg1 ? atoi(arg1) : 0;
        VARIANT result = ((fn_var1)entry)(argument);
        print_variant(&result);
        VariantClear(&result);
    } else if (strcmp(signature, "var8") == 0) {
        VARIANT argument;
        VariantInit(&argument);
        argument.vt = VT_R8;
        argument.dblVal = arg1 ? strtod(arg1, NULL) : 0.0;
        VARIANT result = ((fn_var1)entry)(argument);
        print_variant(&result);
        VariantClear(&result);
    } else if (strcmp(signature, "varcy") == 0) {
        VARIANT argument;
        VariantInit(&argument);
        argument.vt = VT_CY;
        argument.cyVal.int64 = parse_cy(arg1);
        VARIANT result = ((fn_var1)entry)(argument);
        print_variant(&result);
        VariantClear(&result);
    } else if (strcmp(signature, "path") == 0) {
        if (!arg1) {
            fprintf(stderr, "path richiede il file dell'archivio\n");
            return 4;
        }
        DWORD attributes = GetFileAttributesA(arg1);
        if (attributes == INVALID_FILE_ATTRIBUTES) {
            fprintf(stderr, "archivio assente: %s\n", arg1);
            return 5;
        }
        char full[MAX_PATH];
        if (!GetFullPathNameA(arg1, MAX_PATH, full, NULL)) {
            fprintf(stderr, "percorso non risolvibile: %s\n", arg1);
            return 6;
        }
        wchar_t wide[MAX_PATH];
        if (MultiByteToWideChar(CP_ACP, 0, full, -1, wide, MAX_PATH) <= 0) {
            fprintf(stderr, "conversione del percorso fallita\n");
            return 7;
        }
        BSTR path = SysAllocString(wide);
        printf("%d\n", ((fn_path1)entry)(path));
        SysFreeString(path);
    } else {
        fprintf(stderr, "firma sconosciuta: %s\n", signature);
        return 4;
    }
    fflush(stdout);
    return 0;
}
