# Apertura di un archivio `.mny` dall'oracolo: com'è stata ottenuta

> **Esito finale: l'apertura RIESCE** (sezione 0-bis). Le sezioni 2–4 documentano i
> tentativi che non bastavano e restano come traccia del percorso, ma la conclusione
> "impossibile" è superata: servono tre cose, tutte riprodotte più sotto.

## 0-bis. La ricetta che funziona

```
tools/money_oracle.exe ../Money2000_Portable/msofd.dll 1 openmny \
    0 "{9F3B4F91-C71E-11D0-BA6A-00C04FD700C0}" \
    ../Money2000_Portable/sample.mny \
    ../Money2000_Portable/mscofd.dll ../Money2000_Portable/ofdutil.dll
```

Uscita:

```
apertura hr=00000000 IOfdFile=01d99dec
COfdFile=29e28aa0 vtable=01d99dec
oftutil mod=29490000 image_base=29490000 init=294a927f dnmid=294a92e2 s_di=294c5b38
InitFromOFD eseguita
dnmid=0000002b
valido=1
```

I tre pezzi che mancavano:

1. **Il paese è un GUID, non un nome.** `CDenomInfo`/motore lo cerca con
   `FUN_298184d0`, che confronta l'argomento con `StringFromGUID2` di quattro GUID in
   `PTR_DAT_29999330` (RVA `0x199330` in `msofd`, base `0x29800000`):
   `{9F3B4F91-C71E-11D0-BA6A-00C04FD700C0}`, `…4F94…`, `…4F93…`, `…4F95…` (tutti e quattro
   accettati). Con un nome come `"Italy"` la ricerca fallisce e torna `0x800A140B`.
2. **Il registro di Money deve esistere.** L'init del motore legge
   `Software\\Microsoft\\Money\\8.0\\Jet\\4.0` (lo si vede in `FUN_298183a2`). Sulla macchina
   mancava del tutto; si crea con il file fornito da Microsoft:
   `reg import "…\\Microsoft Money 2000\\Setup\\money-registry.reg"` (189 chiavi, elevazione
   richiesta).
3. **Le DLL vanno caricate con `LOAD_WITH_ALTERED_SEARCH_PATH`**: `ofdutil.dll` non si carica
   con un `LoadLibrary` semplice (dipendenze risolte nella sua cartella), e senza di lui
   `InitFromOFD` non esiste.

Catena completa: `DllGetClassObject` (`msofd`, CLSID `{7C529E79-…}`) → `IClassFactory::
CreateInstance` → slot `0x24` della vtable del motore con `(BSTR percorso, BSTR vuoto, BSTR GUID
paese, 0, &IOfdFile)` → `COfdFile(IOfdFile*, 1)` (`mscofd 0x29e01740`) →
`CDenomInfo::InitFromOFD` (`ofdutil 0x294a927f`) su `s_di` = `0x294c5b38` → `DnmidEuro`
(`0x294a92e2`) = `0x2b`, `FIsValidDnmid` = 1.

---

# Perché (prima di questo) l'oracolo non poteva aprire un archivio `.mny`

Misurato il 16 novembre 2026 con `tools/money_oracle.exe` sui DLL di `Money2000_Portable`.
Nessuna delle affermazioni qui sotto è dedotta: ogni riga ha il comando e l'uscita che la
producono, oppure il punto esatto del decompilato (`corpus/functions/*.jsonl`) che la impone.

## 0. Comandi di base

```
cmd //c "tools\\build_money_oracle.bat"
tools/money_oracle.exe <dll> <indirizzoGhidra> <firma> [argomenti...]
```

L'oracolo rilocalizza da solo: prende `ImageBase` dall'header PE e calcola
`baseEffettiva + (indirizzo - ImageBase)`. Le basi misurate sono `ofdutil` = `0x29490000`,
`mscofd` = `0x29e00000`, `mnyob99` = `0x10500000`.

**Attenzione agli indirizzi.** Una mappa costruita a mano dalla tabella di esportazione PE
(per ordinale) risultava sfalsata di un delta arbitrario e ha prodotto, in un passaggio
precedente, misure su funzioni sbagliate (`0x29493d45` invece di `CAmt::Di`, `0x294a97f2`
invece di `DnmidEuro`). L'autorità è il commento `/* 0x… */` che il decompilatore lascia nel
corpo di ogni funzione: quello è già un indirizzo Ghidra (base + RVA) e va passato così com'è.

## 1. Mappa corretta dei simboli usati

`ofdutil.dll` (base `0x29490000`):

| simbolo | indirizzo |
| --- | --- |
| `?Di@CAmt@@SAAAVCDenomInfo@@XZ` | `0x294a94c0` |
| `?DnmidEuro@CDenomInfo@@QBEPAU_Dnmid@@XZ` | `0x294a92e2` |
| `?DnmidBase@…` | `0x294a92de` |
| `?DnmidUS@…` | `0x294a92e6` |
| `?FIsValidDnmid@CDenomInfo@@QBEHPAU_Dnmid@@@Z` | `0x294a921c` |
| `??0CDenomInfo@@QAE@XZ` | `0x29495d73` |
| `?InitNumeric@CDenomInfo@@QAEXXZ` | `0x29495f6d` |
| `?InitInternational@CDenomInfo@@QAEXK@Z` | `0x294940f3` |
| `?InitFromOFD@CDenomInfo@@QAEXPAVCOfdFile@@@Z` | `0x294a927f` |
| `?CreateCrncList@CDenomInfo@@AAE?AVCOfdListCrnc@@XZ` | `0x29495eb5` |
| `?InitDenomTable@CDenomInfo@@AAEXPAVCOfdListCrnc@@@Z` | `0x29493c5c` |
| `?RefreshDenomInfo@CDenomInfo@@AAEXH@Z` | `0x29493a59` |
| `??0CAmt@@QAE@NPAU_Dnmid@@@Z` | `0x294937bd` |

`mscofd.dll` (base `0x29e00000`):

| simbolo | indirizzo |
| --- | --- |
| `??0COfdEngine@@QAE@XZ` | `0x29e01047` |
| `?FileOpen@COfdEngine@@QAE?AVCOfdFile@@PBD00H@Z` | `0x29e0120c` |
| `??0COfdFile@@QAE@ABV0@@Z` / `??0COfdFile@@QAE@PAUIOfdFile@@H@Z` | `0x29e01728` / `0x29e01740` |

## 2. Un `CAmt` non esiste senza `_Dnmid`, e il `_Dnmid` non esiste senza archivio

`CDenomInfo::InitDenomTable` (decompilato, `0x29493c5c`) comincia con

```c
lVar1 = COfdList::CItemGet((COfdList *)param_1,0);
FUN_294957f0(this + 0x20,1,lVar1 + 1);
COfdFile::CrncDefGet(*(COfdFile **)(this + 0x864));   /* <-- archivio */
```

e `CreateCrncList` (`0x29495eb5`) con

```c
pCVar1 = (COfdPoolCrnc *)COfdFile::PoolCrncOpen(*(COfdFile **)(this + 0x864));
```

Cioè **entrambe** le funzioni che riempiono la tabella delle denominazioni dereferenziano il
campo `COfdFile *` a offset `+0x864`. L'unico punto che scrive quel campo è
`CDenomInfo::InitFromOFD(COfdFile *)` (`0x294a927f`), che infatti è
`CreateCrncList(this)` seguito da `InitDenomTable(this, lista)`.

Il legame con gli importi è diretto: `CAmt` è `{ i64 cy; _Dnmid *pdnmid; }` (offset 0/4 e 8,
si vede in `CAmt::CAmt(COfdCurrency const&)`, `0x29493664`) e il costruttore utile
`CAmt(double, _Dnmid *)` (`0x294937bd`) riceve il `_Dnmid` dall'esterno, quindi va preso dalla
tabella.

### Misure

Una `CDenomInfo` costruita *correttamente* dal costruttore pubblico non ha tabella:

```
$ tools/money_oracle.exe ofdutil.dll 29495d73 mkdenom 29495d73 294a92e2 294a921c 29495f6d
oggetto=00e532d0 vtable=294afde4        <- costruttore vero, vtable valida
dnmid=0000ffff                          <- sentinella "nessuna valuta"
valido=0
InitNumeric eseguita
dnmid=0000ffff
valido=0
```

`InitNumeric` gira senza eccezioni e **non** popola nulla. Lo stesso vale per
`InitInternational(0x410)` (italiano), misurato in precedenza con la stessa uscita.

Lo statico `CAmt::s_di` è addirittura non inizializzato (il suo costruttore statico non gira
al solo `LoadLibrary`), e `CAmt::Di()` è banale:

```c
CDenomInfo * __cdecl CAmt::Di(void) { return &s_di; }   /* 0x294a94c0 */
```

```
$ tools/money_oracle.exe ofdutil.dll 294a94c0 denom 294a94c0 29495f6d 294a92e2 29493a59 294a921c
di=294c5b38                             <- &s_di, come dice il corpo di Di()
InitNumeric eseguita
dnmid=0000ffff
fault: passo=RefreshDenomInfo codice=c0000005 indirizzo=29e050aa
```

Il fault cade **dentro `mscofd`** (`0x29e050aa`): `RefreshDenomInfo` → `CreateCrncList` →
`COfdFile::PoolCrncOpen(*(COfdFile**)(this+0x864))` con campo nullo. È la conferma sperimentale
della lettura del decompilato.

### 2b. Cosa resta comunque misurabile (e cosa no)

Il solo costruttore `CAmt(double, _Dnmid *)` non ha bisogno della tabella: memorizza il valore
in `cy` e conserva il puntatore così com'è. Con `_Dnmid` nullo infatti

```
$ tools/money_oracle.exe ofdutil.dll 294937bd cydiv 294a97f2 1001 2 0 0
CAmt da 1001.000000: 0098bd90 00000000 00000000
```

`0x0098bd90` = 10.010.000 = 1001 × 10000, cioè la codifica `cy` attesa: il costruttore è
utilizzabile, ed è una base per future prove di *codifica*, non di arrotondamento.

Gli operatori invece **non** sono ancora sfruttabili: `CAmt::operator*` è
`??DCAmt@@QBE?AV0@N@Z` (`0x294a97f2`) e restituisce un `CAmt` per valore; con la convenzione
di chiamata usata finora il primo dword letto dal buffer di ritorno è `0x01317b20`, cioè un
puntatore, non un importo. Finché non si decodifica quel ritorno (o non si ha un `_Dnmid`
valido, che è il punto 2) nessun numero che l'utente vede può essere attribuito a queste
chiamate, quindi nessuna voce di `tools/calcoli_registry.json` va chiusa su questa base.

## 3. Non esiste un `COfdFile` ottenibile da un percorso in questa architettura

`mscofd` **ha** l'apertura che servirebbe:

```
?FileOpen@COfdEngine@@QAE?AVCOfdFile@@PBD00H@Z    0x29e0120c
```

ma il primo passo del suo corpo è

```c
This = COfdOleObject::GetInterface((COfdOleObject *)this,0,1);
...
HVar2 = (*This->lpVtbl[3].QueryInterface)(This,(IID *)*puVar1,ppvObject);
```

cioè pretende un `IOfdEngine` COM già dentro l'oggetto. `COfdEngine::COfdEngine()` (`0x29e01047`)
non ne crea nessuno: è solo `COfdOleObject::COfdOleObject()` più la vtable.

E `mscofd.dll` **non è il server COM** di quella interfaccia: sui byte del DLL

```
DllGetClassObject    False
DllRegisterServer    False
DllCanUnloadNow      False
```

Quindi non c'è modo, con `LoadLibrary` + `GetProcAddress`, di fabbricare un `IOfdEngine` e di
conseguenza un `COfdFile`.

Gli unici ingressi che accettano un percorso, in `mnyob99`, sono di livello applicativo:

```
?HOpen@@YAPAXPADKK@Z                 0x1050bf92   -> apre il file (handle 0x318)
?FIsDocOpen@@YAHXZ                   0x106229a8   -> resta 0
?FileOpenDefault@@YAXPADPAUHWND__@@Z 0x105aa00a   -> vuole una finestra MFC
?ErrOpenDoc@@YAHPADPBDHH1PAHH@Z      0x1058d178   -> percorso di errore, non un apertura
```

`?HOpen` apre davvero il file ma non espone alcun `COfdFile` e lascia `FIsDocOpen` a 0: il
documento non è "aperto" per il motore, e senza `COfdFile` la catena del punto 2 resta chiusa.

## 4. Conseguenza sui calcoli

Tutti i numeri che l'utente vede passano per gli importi dell'originale (`CAmt`, `cy` a 1/10000)
o per gli oggetti del motore (`CLoan`, `CBgtEng`, `CTaxCal`, `CPosition`) nati dal pool di
`COfdEngine`/`CMoneyFile` creato da `CObeliskDLL::InitInstance`. Entrambe le vie richiedono un
archivio aperto dal motore MFC, che in questa architettura significa eseguire i dialoghi modali
dell'applicazione: non è una funzione pura invocabile dall'oracolo.

Restano perciò `non_dimostrata` le voci che dipendono dai dati dell'archivio (report, IVA e
fatture, budget, cambi, conto EUR) e quelle che dipendono dagli oggetti del motore (prestiti,
investimenti, XIRR, FIFO).

## 4b. Altre funzioni libere passate al setaccio (16/11)

`?DExchangeCrncRate@@YANJJ@Z` (`ofdutil` `0x294a5687`, `double f(long, long)`) è pura e non
richiede oggetti, ma legge anch'essa la tabella delle valute: risponde **1** a ogni coppia
provata (`0,1` `1,0` `0,2` `2,0` `978,380` `380,978` `1,2` `0,978` `978,0`), cioè "nessun
cambio noto". Non è utilizzabile come prova dei cambi finché la tabella è vuota (punto 2).

`RoundingHelper` (`inv7:0x60019ac7`), che è la primitiva di arrotondamento dell'originale, ha
questo corpo completo:

```c
int __cdecl RoundingHelper(int value, int nSteps, int *steps, int up)
{
  if (nSteps == 0) return value;
  iVar1 = *steps;
  if (iVar1 < nSteps) iVar1 = ((nSteps - iVar1) + 1) * steps[iVar1];
  else iVar1 = steps[nSteps];
  if (up != 0) value = value + -1 + iVar1;
  return (value / iVar1) * iVar1;
}
```

Conferma che espone **solo** difetto (`up=0`) ed eccesso (`up=1`): non esiste un canale "al più
vicino". Per questo `auto_budget__scaglioni` resta aperta — il valore più vicino lo compone
`CBgtEng` sui propri `AddRow`/`SetAmts`, che vogliono un `COfdBgt` aperto dal core Money.

## 4c. La via COM: il motore si crea, l'apertura si ferma sulla tabella paese

`msofd.dll` (base `0x29800000`, **non** `0x29900000`) è il server in-proc: esporta
`DllGetClassObject` e confronta `rclsid` con due GUID in `.rdata` a RVA `0x140c60` e `0x140c70`:

```
{7C529E79-7834-11D2-B1EB-0000F87A53FF}
{7C529E7A-7834-11D2-B1EB-0000F87A53FF}
```

Misurato (firma `com` dell'oracolo): per **entrambi** `DllGetClassObject` torna `hr=00000000` e
`IClassFactory::CreateInstance` (slot 3) torna `hr=00000000` con un oggetto vivo. Il costruttore
`COfdEngine(IOfdEngine*, int)` (`mscofd` `0x29e01071`) accetta quell'oggetto e produce un
`COfdEngine` con vtable valida `0x29e28a94`.

`COfdEngine::FileOpen` (`mscofd` `0x29e0120c`), letto in disassembly, inoltra a **slot `0x24`**
della vtable del motore con `(BSTR percorso, BSTR, BSTR, flags, IOfdFile** out)`; il primo
argomento dichiarato è il puntatore nascosto di ritorno, il percorso va nel secondo.
Chiamando direttamente gli slot con quei parametri:

```
clsid 0  slot 9 (0x24): hr=800a140b     <- metodo di apertura
clsid 0  slot 10/11   : hr=800a140b
clsid 1  slot 7..12   : hr=00000000 ma out=00000000   (classe diversa, non e' il motore)
```

L'errore non dipende dal file: identico su `sample.mny` (3,7 MB, archivio MSISAM vero) e su un
percorso inesistente. `0x800A140B` e `0x800A13C7` nascono in `msofd` da un unico controllo:

```c
if (*(int *)(&DAT_29948148 + *(int *)(this + 0x28c) * 0x14) == 0)
    return 0x800a140b;      /* FUN_298199a0 */
```

cioè la tabella paese/valuta del motore (`DAT_29948148`, indicizzata dal paese a `this+0x28c`)
è **vuota**. Nel corpus decompilato nessuna funzione la scrive: la popola lo stato
installato dell'applicazione, che una copia portabile non ha.

Nota di percorso: `fixtures/valuta_estera.mny` **non esiste su disco** (il percorso veniva solo
normalizzato con `GetFullPathNameA`); gli archivi veri sono `../Money2000_Portable/sample.mny` e
`.parity/*.mny`. Le misure sopra sono state ripetute su `sample.mny` con esito identico.

Riproduzione:

```
tools/money_oracle.exe ../Money2000_Portable/msofd.dll 1 com 0
tools/money_oracle.exe ../Money2000_Portable/msofd.dll 1 engopen 0 ../Money2000_Portable/sample.mny 9 9
```

## 4d. Tentativo (a): registrare e avviare l'originale (16/11)

Autorizzato l'intervento sullo stato del sistema, l'esito è stato questo.

`MoneyReg.exe` non è un installer: è un registrar generico
(`Usage: MoneyReg [flags] [output=<filename>] <filename> [<filename>...]`, chiama
`DllRegisterServer`). Senza elevazione:

```
$ ./MoneyReg.exe msofd.dll mscofd.dll
Registration failure: msofd.dll (0x80040201)
mscofd.dll is not a valid COM DLL (0x0000007F)
$ ./MoneyReg.exe ofdutil.dll
ofdutil.dll is not a valid COM DLL (0x0000007F)
```

Con elevazione la registrazione riesce:

```
Registered: ...\Money2000_Portable\msofd.dll
```

ma **non pubblica la coclass del motore**: dopo la registrazione nessuna di queste chiavi
esiste

```
HKCR\CLSID\{7C529E79-7834-11D2-B1EB-0000F87A53FF}
HKLM\SOFTWARE\Classes\Wow6432Node\CLSID\{7C529E79-…}
HKLM\SOFTWARE\WOW6432Node\Classes\CLSID\{7C529E79-…}
HKCU\Software\Classes\CLSID\{7C529E79-…}
```

e `reg query "HKLM\SOFTWARE\Classes\CLSID" /f "msofd.dll" /s /d` non trova nulla: il
`DllRegisterServer` del DLL registra la type library, non l'engine.

`msmoney.exe` (28 KB, importa `?InitInstance@CObeliskDLL`, `?Run@CObeliskDLL`,
`?theObeliskDLL` da `mnyob99.dll` e `CMnyApp` da `mnyui.dll`) **non parte** da una cartella
portabile: esce subito con codice 0, senza finestra e senza creare
`HKCU\Software\Microsoft\Money`.

Dopo tutto questo la sonda resta identica:

```
$ tools/money_oracle.exe ../Money2000_Portable/msofd.dll 1 engopen 0 ../Money2000_Portable/sample.mny 9 9
slot  9 (0x24): hr=800a140b out=00000000
```

Cioè la tabella paese resta vuota: la registrazione del DLL non la popola e l'applicazione,
che la popolerebbe al primo avvio, non si avvia senza installazione.

Ripristino dello stato creato: `MoneyReg.exe -u msofd.dll` con elevazione.

## 5. Riproduzione in tre comandi

```
cmd //c "tools\\build_money_oracle.bat"
tools/money_oracle.exe ../Money2000_Portable/ofdutil.dll 29495d73 mkdenom 29495d73 294a92e2 294a921c 29495f6d
tools/money_oracle.exe ../Money2000_Portable/ofdutil.dll 294a94c0 denom 294a94c0 29495f6d 294a92e2 29493a59 294a921c
```

Atteso: `dnmid=0000ffff`, `valido=0`, e il fault `c0000005` a `0x29e050aa` nel secondo comando.
