//! Traduzioni 1:1 da `msofd.dll` (servizi condivisi), lotti 1B-39..1B-63.
//!
//! Lotti: 750 funzioni `compila`, in venticinque blocchi da 30. I blocchi 1B-39..1B-46
//! hanno selezionato 240 corpi leaf. Il lotto 1B-47 aggiunge 30 funzioni
//! dirette: tredici copiatori/accessori a offset fisso e diciassette wrapper
//! con chiamate interne gia' risolte verso funzioni dei lotti precedenti.
//! Il lotto 1B-48 aggiunge otto wrapper della routine vuota, cinque wrapper
//! diretti, sei inizializzatori di array e undici accessori/mappature pure,
//! senza nuove eccezioni rispetto ai lotti 1B-46/1B-47.
//! Il lotto 1B-49 aggiunge tre getter double, accessori e predicati, copiatori
//! a offset fisso, ricerche hash, shift di vettori e un inizializzatore, senza
//! nuove eccezioni rispetto ai lotti 1B-46/1B-47/1B-48.
//! Il lotto 1B-50 aggiunge wrapper interni, accessori con array locali,
//! copiatori, ricerche, uno shift e uno scambio XOR, senza nuove eccezioni.
//! Il lotto 1B-51 aggiunge accessori e copiatori con compattazione, tre
//! stringhe wide, arrotondamenti, conversioni valuta e un allocatore, senza
//! nuove eccezioni.
//! Il lotto 1B-52 aggiunge cinque ricerche wide, due clear, due copie di
//! vettori, un append, dodici free/allocatori e otto cleanup di contenitori,
//! con shim CRT per `free`, `malloc` e `wcscmp`.
//! Il lotto 1B-53 aggiunge tredici costruttori con marcatori di vtable, sei
//! inizializzatori CURRENCY, otto copie/cleanup/ricerche e tre routine
//! floating, con costanti qword lette dal PE e `float10` reso come `f64`.
//! Il lotto 1B-54 aggiunge undici costruttori/copie con vtable, quattordici
//! inizializzatori di globali, un clear di tre globali, una tabella con
//! contatore, un accessore di globali, un setter di record e una routine
//! logaritmica; vtable e dati statici sono letti dal PE, con `float10` reso
//! come `f64`.
//! Il lotto 1B-55 aggiunge ventidue accessori/costruttori e distruttori,
//! quattro inizializzatori/allocatori, due ricerche hash, una selezione di
//! record, una compattazione di slot e i due shim CRT `__alldiv`/`__allrem`;
//! i dati PE sono incorporati e le vtable restano marcatori statici.
//! Il lotto 1B-56 aggiunge quattro wrapper di rilascio, costruttori e
//! distruttori con marcatori di vtable, due estrattori da lista libera, tre
//! ricerche hash, due predicati di codice, una validazione a stati, una
//! selezione di intervalli e una divisione a 64 bit; la tabella PE `2999b150`
//! e' condivisa dalle due ricerche e le vtable restano marcatori statici.
//! Il lotto 1B-57 aggiunge dodici wrapper di rilascio, nove distruttori di
//! contenitori hash, tre allocatori da lista libera, due helper di push, un
//! costruttore con vtable, un distruttore delegato, un conteggio di record e
//! una delega di accessorio; tutte le chiamate sono verso funzioni gia'
//! tradotte o incluse nel lotto e non introduce nuove tabelle PE.
//! Il lotto 1B-58 aggiunge dieci famiglie di vettori (inserimento, resize
//! e init) e due wrapper hash; tutte le chiamate sono verso funzioni gia'
//! tradotte o incluse nel lotto e non introduce nuove tabelle PE.
//! Il lotto 1B-59 completa quattordici funzioni delle famiglie vettoriali
//! 1B-58, nove deleghe/accessi virtuali, cinque lookup/erase e due refcount;
//! tutte le chiamate sono verso funzioni gia' tradotte o incluse nel lotto,
//! non introduce nuove tabelle PE e mantiene gli offset `+0x230`/`+0x234`.
//! Il lotto 1B-60 aggiunge sei copie/accessi virtuali, sei fusioni/copie di
//! contenitori 0x20, otto distruzioni/rimozioni hash, tre trasferimenti e
//! refcount, due routine aritmetiche, un ordinamento e quattro accessori o
//! predicati; tutte le chiamate sono verso funzioni gia' tradotte o incluse
//! nel lotto e non introduce nuove tabelle PE.
//! Il lotto 1B-61 aggiunge trenta handler `Catch` di continuazione, tutti
//! senza chiamate e con il solo indirizzo di ripresa; tutte le chiamate
//! restano nel set delle 690 e non introduce nuove tabelle PE.
//! Il lotto 1B-62 aggiunge trenta wrapper COM `QueryInterface` della famiglia
//! 0x2982..0x298a: ogni wrapper usa lo slot 0 della vtable con l'IID `DAT_`
//! indicato, applica lo scostamento di base del decompilato (byte = valore
//! intero * 4) e rilascia l'interfaccia con lo slot 2. I marker IID sono
//! statici: il contenuto non e' nel corpus e non viene inventato; la
//! provenienza e' l'indirizzo della funzione nel decompilato.
//! Il lotto 1B-63 aggiunge trenta wrapper COM `QueryInterface` della stessa
//! famiglia, con il controllo della dword a `+0x5c` dopo il rilascio: se il
//! campo non e' zero il wrapper restituisce `0x800a13a5`. I marker IID sono
//! statici e la provenienza e' l'indirizzo della funzione nel decompilato.
//! Il lotto 1B-64A aggiunge 24 wrapper della stessa famiglia generati in
//! `msofd_auto.rs` da `tools/translate_batch.py`; `msofd.rs` resta a 750
//! funzioni e il totale del binario sale a 774 (13.516 da tradurre).
//! Il lotto 1B-64 chiude 11 corpi (quattro in `msofd_array.rs`, sette in
//! `msofd_1b64.rs`) e documenta 19 residui; il lotto 1B-65 aggiunge 10
//! array-growth. `msofd` sale a 795 funzioni `compila` (13.495 da tradurre).
//! Restano fuori i copiatori da tabella e i getter banali con un solo parametro
//! `out`; le routine di ricerca e gli accessori compositi sono inclusi quando
//! hanno piu' uscite o svolgono un attraversamento. I lotti 1B-46 e 1B-47
//! ammettono accessori `out` diretti, documentati come eccezione nel piano.
//!
//! I blocchi sono omogenei: costanti e predicati, getter e setter di campi a
//! offset fisso, inizializzatori di oggetti e routine scalari. Gli offset sono
//! quelli del decompilato 32-bit; i campi interi mantengono la larghezza
//! originale.

#![allow(dead_code)]

use super::mfc::{rd32, rdf64, wr32};

/// `msofd:298013b1` — costante 0.
pub fn fn_298013b1() -> u32 {
    0
}

/// `msofd:29922278` — dword a `+0x10c`.
pub unsafe fn fn_29922278(param_1: *const u8) -> u32 {
    rd32(param_1, 0x10c)
}

/// `msofd:29803d7c` — vero per i codici 8, 9, 10, 0xb, 0xe e 0xf.
pub fn fn_29803d7c(param_1: i32) -> u32 {
    if param_1 != 8
        && param_1 != 9
        && param_1 != 10
        && param_1 != 0xb
        && param_1 != 0xe
        && param_1 != 0xf
    {
        return 0;
    }
    1
}

/// `msofd:29806f24` — `E_NOTIMPL`.
pub fn fn_29806f24() -> u32 {
    0x8000_4001
}

/// `msofd:29806f2c` — `E_NOTIMPL`.
pub fn fn_29806f2c() -> u32 {
    0x8000_4001
}

/// `msofd:29806f32` — `E_NOTIMPL`.
pub fn fn_29806f32() -> u32 {
    0x8000_4001
}

/// `msofd:298083ed` — vero se `+0x34` e' zero oppure `+0x38` e' il suo
/// predecessore.
pub unsafe fn fn_298083ed(param_1: *const u8) -> u32 {
    let first = rd32(param_1, 0x34) as i32;
    let second = rd32(param_1, 0x38) as i32;
    if first != 0 && second != first.wrapping_sub(1) {
        return 0;
    }
    1
}

/// `msofd:29808617` — vero se il contatore a `+0x338` e' positivo e i due
/// campi a `+0x1b0`/`+0x1b4` sono valorizzati, oppure se uno dei due vale -2.
pub unsafe fn fn_29808617(param_1: *const u8) -> u32 {
    let count = rd32(param_1, 0x338) as i32;
    let first = rd32(param_1, 0x1b0) as i32;
    let second = rd32(param_1, 0x1b4) as i32;
    let mut result = 0;
    if (count > 0 && first != -1 && second != -1) || first == -2 || second == -2 {
        result = 1;
    }
    result
}

/// `msofd:2980de79` — costante 0.
pub fn fn_2980de79() -> u32 {
    0
}

/// `msofd:2980df0b` — codice `0x800a1390`.
pub fn fn_2980df0b() -> u32 {
    0x800a_1390
}

/// `msofd:298084a4` — inizializza otto dword con zeri e -1.
pub unsafe fn fn_298084a4(param_1: *mut u8) {
    wr32(param_1, 8, 0xffff_ffff);
    wr32(param_1, 0, 0);
    wr32(param_1, 4, 0);
    wr32(param_1, 0xc, 0xffff_ffff);
    wr32(param_1, 0x10, 0xffff_ffff);
    wr32(param_1, 0x14, 0);
    wr32(param_1, 0x18, 0);
    wr32(param_1, 0x1c, 0xffff_ffff);
}

/// `msofd:298097cf` — imposta a -1 le dword da `+0x6c` a `+0x78`.
pub unsafe fn fn_298097cf(param_1: *mut u8) {
    wr32(param_1, 0x6c, 0xffff_ffff);
    wr32(param_1, 0x70, 0xffff_ffff);
    wr32(param_1, 0x74, 0xffff_ffff);
    wr32(param_1, 0x78, 0xffff_ffff);
}

/// `msofd:2980a920` — imposta `+0x6c` solo se vale ancora -1.
pub unsafe fn fn_2980a920(this: *mut u8, param_1: u32) {
    if rd32(this, 0x6c) as i32 == -1 {
        wr32(this, 0x6c, param_1);
    }
}

/// `msofd:2980c673` — inizializza otto dword con i valori predefiniti.
pub unsafe fn fn_2980c673(param_1: *mut u8) {
    wr32(param_1, 0, 0);
    wr32(param_1, 4, 0x11);
    wr32(param_1, 8, 0);
    wr32(param_1, 0xc, 0);
    wr32(param_1, 0x10, 0);
    wr32(param_1, 0x14, 10);
    wr32(param_1, 0x18, 0);
    wr32(param_1, 0x1c, 1);
}

/// `msofd:2981237a` — inizializza l'oggetto dai cinque argomenti e dalla
/// coppia di dword puntata da `param_4`.
pub unsafe fn fn_2981237a(
    this: *mut u8,
    param_1: u32,
    param_2: u32,
    param_3: u32,
    param_4: *const u8,
    param_5: u32,
) -> u32 {
    wr32(this, 4, 0);
    wr32(this, 0x38, 0xffff_ffff);
    wr32(this, 0xc, 1);
    wr32(this, 0x18, 1);
    wr32(this, 0x10, param_3);
    wr32(this, 8, param_1);
    wr32(this, 0x1c, param_3);
    wr32(this, 0x14, param_5);
    wr32(this, 0x24, param_2);
    wr32(this, 0x20, param_5);
    wr32(this, 0x30, rd32(param_4, 0));
    wr32(this, 0x34, rd32(param_4, 4));
    0
}

/// `msofd:29812405` — inizializza l'oggetto con i valori predefiniti e
/// `param_1` a `+0x24`.
pub unsafe fn fn_29812405(this: *mut u8, param_1: u32) -> u32 {
    wr32(this, 0x38, 0xffff_ffff);
    wr32(this, 0xc, 1);
    wr32(this, 0x18, 1);
    wr32(this, 0x10, 8);
    wr32(this, 0x24, param_1);
    wr32(this, 0x1c, 8);
    wr32(this, 4, 0);
    wr32(this, 0x14, 0);
    wr32(this, 8, 0xffff_fffe);
    wr32(this, 0x20, 0);
    0
}

/// `msofd:2981281e` — inizializza cinque dword e azzera le nove successive.
pub unsafe fn fn_2981281e(param_1: *mut u8) -> *mut u8 {
    wr32(param_1, 0, 0);
    wr32(param_1, 8, 0);
    wr32(param_1, 4, 0);
    wr32(param_1, 0xc, 0x20);
    wr32(param_1, 0x10, 0);
    for index in 0..9 {
        wr32(param_1, 0x14 + index * 4, 0);
    }
    param_1
}

/// `msofd:298134a3` — inizializza tre dword.
pub unsafe fn fn_298134a3(param_1: *mut u8) {
    wr32(param_1, 0, 0);
    wr32(param_1, 8, 0);
    wr32(param_1, 4, 0xffff_ffff);
}

/// `msofd:2981373c` — azzera le dword da `+0` a `+0x10` e da `+0x1c` a `+0x24`.
pub unsafe fn fn_2981373c(param_1: *mut u8) {
    wr32(param_1, 0x18, 0);
    wr32(param_1, 0x24, 0);
    wr32(param_1, 0x20, 0);
    wr32(param_1, 0x1c, 0);
    wr32(param_1, 0, 0);
    wr32(param_1, 4, 0);
    wr32(param_1, 8, 0);
    wr32(param_1, 0xc, 0);
    wr32(param_1, 0x10, 0);
}

/// `msofd:29813760` — azzera dodici dword consecutive.
pub unsafe fn fn_29813760(param_1: *mut u8) {
    wr32(param_1, 4, 0);
    wr32(param_1, 8, 0);
    wr32(param_1, 0xc, 0);
    wr32(param_1, 0x14, 0);
    wr32(param_1, 0x18, 0);
    wr32(param_1, 0x1c, 0);
    wr32(param_1, 0x10, 0);
    wr32(param_1, 0x20, 0);
    wr32(param_1, 0x24, 0);
    wr32(param_1, 0, 0);
    wr32(param_1, 0x28, 0);
    wr32(param_1, 0x2c, 0);
}

/// `msofd:29840961` — azzera tre dword.
pub unsafe fn fn_29840961(param_1: *mut u8) {
    wr32(param_1, 8, 0);
    wr32(param_1, 0, 0);
    wr32(param_1, 4, 0);
}

/// `msofd:29855763` — tre dword a -1 e una word a zero a `+0xc`.
pub unsafe fn fn_29855763(param_1: *mut u8) {
    wr32(param_1, 0, 0xffff_ffff);
    wr32(param_1, 4, 0xffff_ffff);
    wr32(param_1, 8, 0xffff_ffff);
    (param_1.add(0xc) as *mut u16).write_unaligned(0);
}

/// `msofd:298081fe` — scambia due coppie di dword con la sequenza xor.
pub unsafe fn fn_298081fe(this: *mut u8, param_1: *mut u8) {
    wr32(this, 0, rd32(this, 0) ^ rd32(param_1, 0));
    wr32(param_1, 0, rd32(param_1, 0) ^ rd32(this, 0));
    wr32(this, 0, rd32(this, 0) ^ rd32(param_1, 0));
    wr32(this, 4, rd32(this, 4) ^ rd32(param_1, 4));
    wr32(param_1, 4, rd32(param_1, 4) ^ rd32(this, 4));
    wr32(this, 4, rd32(this, 4) ^ rd32(param_1, 4));
}

/// `msofd:2981bd03` — copia la dword da `+0xc` a `+0x10`.
pub unsafe fn fn_2981bd03(param_1: *mut u8) {
    wr32(param_1, 0x10, rd32(param_1, 0xc));
}

/// `msofd:29811ecb` — scrive due dword nello slot `param_1` della tabella.
pub unsafe fn fn_29811ecb(this: *mut u8, param_1: i32, param_2: *const u8) {
    if param_1 < rd32(this, 0x1c) as i32 {
        let base = (rd32(this, 0x18) as i32)
            .wrapping_add(param_1.wrapping_mul(0x20)) as isize;
        let dst = this.offset(base);
        wr32(dst, 0x14, rd32(param_2, 0));
        wr32(dst, 0x18, rd32(param_2, 4));
    }
}

/// `msofd:29816f55` — confronto ternario fra due codici char.
pub fn fn_29816f55(param_1: i8, param_2: i8) -> i8 {
    let mut result = param_1;
    if param_2 != 2 {
        result = param_2;
        if param_1 != 2 {
            if param_1 != 1 {
                result = 0;
            } else {
                result = 1;
                if param_2 != 1 {
                    result = 0;
                }
            }
        }
    }
    result
}

/// `msofd:29816f80` — variante del confronto ternario fra due codici char.
pub fn fn_29816f80(param_1: i8, param_2: i8) -> i8 {
    let mut result = param_1;
    if param_2 != 2 {
        result = param_2;
        if param_1 != 2 {
            result = 1;
            if param_1 != 1 && param_2 != 1 {
                result = 0;
            }
        }
    }
    result
}

/// `msofd:29906e01` — scrive `param_1` a `+8`.
pub unsafe fn fn_29906e01(this: *mut u8, param_1: u32) {
    wr32(this, 8, param_1);
}

/// `msofd:299224e7` — dword a `+4` meno uno.
pub unsafe fn fn_299224e7(param_1: *const u8) -> i32 {
    (rd32(param_1 as *const u8, 4) as i32).wrapping_sub(1)
}

/// `msofd:299226fc` — -1 se la dword a `+8` e' diversa da zero, altrimenti 0.
pub unsafe fn fn_299226fc(param_1: *const u8) -> i32 {
    -((rd32(param_1, 8) != 0) as i32)
}

/// `msofd:29822626` — costante 0.
pub fn fn_29822626() -> u32 {
    0
}

/// `msofd:29855394` — costante 0.
pub fn fn_29855394() -> u32 {
    0
}

/// `msofd:298ef8bd` — costante 0.
pub fn fn_298ef8bd() -> u32 {
    0
}

/// `msofd:298f06f9` — costante 0.
pub fn fn_298f06f9() -> u32 {
    0
}

/// `msofd:299027d0` — dword a `+4`.
pub unsafe fn fn_299027d0(param_1: *const u8) -> u32 {
    rd32(param_1, 4)
}

/// `msofd:29906dfd` — dword a `+8`.
pub unsafe fn fn_29906dfd(param_1: *const u8) -> u32 {
    rd32(param_1, 8)
}

/// `msofd:299226f8` — dword a `+8`.
pub unsafe fn fn_299226f8(param_1: *const u8) -> u32 {
    rd32(param_1, 8)
}

/// `msofd:2981838f` — vero se `+0x74` e' valorizzato e diverso da -1.
pub unsafe fn fn_2981838f(param_1: *const u8) -> u32 {
    let value = rd32(param_1, 0x74);
    if value != 0 && value != 0xffff_ffff {
        return 1;
    }
    0
}

/// `msofd:29840a2c` — vero se la dword a `+4` e' zero.
pub unsafe fn fn_29840a2c(param_1: *const u8) -> bool {
    rd32(param_1, 4) == 0
}

/// `msofd:298d162b` — vero se i bit 2 o 14 della dword a `+0xd4` sono accesi.
pub unsafe fn fn_298d162b(param_1: *const u8) -> u32 {
    let flags = rd32(param_1, 0xd4);
    if (flags & 4) == 0 && (flags & 0x4000) == 0 {
        return 0;
    }
    1
}

/// `msofd:29815151` — inizializza tre dword a -1, azzera due word e tre dword.
pub unsafe fn fn_29815151(param_1: *mut u8) {
    wr32(param_1, 0, 0xffff_ffff);
    wr32(param_1, 8, 0xffff_ffff);
    wr32(param_1, 4, 0xffff_ffff);
    wr32(param_1, 0x20, 0);
    wr32(param_1, 0x24, 0);
    (param_1.add(0x10) as *mut u16).write_unaligned(0);
    (param_1.add(0x12) as *mut u16).write_unaligned(0);
    wr32(param_1, 0x18, 0);
}

/// `msofd:2981a2dc` — inizializza l'oggetto e azzera dieci dword da `+0x2c`.
pub unsafe fn fn_2981a2dc(param_1: *mut u8) {
    wr32(param_1, 0xc, 0xffff_ffff);
    wr32(param_1, 0x10, 0xffff_ffff);
    (param_1.add(4) as *mut u16).write_unaligned(0);
    wr32(param_1, 8, 0);
    wr32(param_1, 0x14, 0);
    wr32(param_1, 0x54, 0);
    wr32(param_1, 0x28, 0);
    for index in 0..10 {
        wr32(param_1, 0x2c + index * 4, 0);
    }
    wr32(param_1, 0x58, 0);
    wr32(param_1, 0x5c, 0);
    wr32(param_1, 0x168, 0xffff_ffff);
    (param_1.add(0x60) as *mut u16).write_unaligned(0);
    wr32(param_1, 0x164, 0);
    wr32(param_1, 0, 1);
}

/// `msofd:2981a71e` — inizializza campi sparsi e azzera la word a `+0xc`.
pub unsafe fn fn_2981a71e(param_1: *mut u8) {
    wr32(param_1, 4, 0xffff_ffff);
    wr32(param_1, 8, 0xffff_ffff);
    wr32(param_1, 0, 0);
    (param_1.add(0xc) as *mut u16).write_unaligned(0);
    wr32(param_1, 0x214, 1);
    wr32(param_1, 0x220, 0);
    wr32(param_1, 0x22c, 0);
    wr32(param_1, 0x228, 0);
    wr32(param_1, 0x224, 0);
    wr32(param_1, 0x21c, 0xffff_ffff);
    wr32(param_1, 0x218, 0);
}

/// `msofd:298c17ee` — inizializza cinque dword.
pub unsafe fn fn_298c17ee(param_1: *mut u8) {
    wr32(param_1, 8, 0xffff_ffff);
    wr32(param_1, 4, 0);
    wr32(param_1, 0, 0);
    wr32(param_1, 0xc, 0);
    wr32(param_1, 0x10, 0);
}

/// `msofd:298e47eb` — inizializza quattro dword con due -1.
pub unsafe fn fn_298e47eb(param_1: *mut u8) {
    wr32(param_1, 0, 0);
    wr32(param_1, 0xc, 0);
    wr32(param_1, 4, 0xffff_ffff);
    wr32(param_1, 8, 0xffff_ffff);
}

/// `msofd:298e47fd` — inizializza quattro dword con tre -1.
pub unsafe fn fn_298e47fd(param_1: *mut u8) {
    wr32(param_1, 0, 0);
    wr32(param_1, 0xc, 0xffff_ffff);
    wr32(param_1, 4, 0xffff_ffff);
    wr32(param_1, 8, 0xffff_ffff);
}

/// `msofd:2990c5d3` — inizializza otto dword con -1 e zeri.
pub unsafe fn fn_2990c5d3(param_1: *mut u8) {
    wr32(param_1, 8, 0xffff_ffff);
    wr32(param_1, 0x1c, 0);
    wr32(param_1, 0x18, 0);
    wr32(param_1, 0x14, 0xffff_ffff);
    wr32(param_1, 0x10, 0xffff_ffff);
    wr32(param_1, 0xc, 0xffff_ffff);
    wr32(param_1, 0, 0);
    wr32(param_1, 4, 0);
}

/// `msofd:2990c7c1` — azzera sette dword consecutive.
pub unsafe fn fn_2990c7c1(param_1: *mut u8) {
    for index in 0..7 {
        wr32(param_1, index * 4, 0);
    }
}

/// `msofd:2990e46a` — azzera tre dword.
pub unsafe fn fn_2990e46a(param_1: *mut u8) {
    wr32(param_1, 0, 0);
    wr32(param_1, 4, 0);
    wr32(param_1, 8, 0);
}

/// `msofd:29922002` — azzera tre dword.
pub unsafe fn fn_29922002(param_1: *mut u8) {
    wr32(param_1, 4, 0);
    wr32(param_1, 0, 0);
    wr32(param_1, 8, 0);
}

/// `msofd:298163cb` — scrive quattro dword a `+0x70`.
pub unsafe fn fn_298163cb(
    this: *mut u8,
    param_1: u32,
    param_2: u32,
    param_3: u32,
    param_4: u32,
) {
    wr32(this, 0x70, param_1);
    wr32(this, 0x74, param_2);
    wr32(this, 0x78, param_3);
    wr32(this, 0x7c, param_4);
}

/// `msofd:2981a295` — inizializza tre campi a zero e `+4` con `param_1`.
pub unsafe fn fn_2981a295(this: *mut u8, param_1: u32) {
    wr32(this, 8, 0);
    wr32(this, 0, 0);
    wr32(this, 0xc, 0);
    wr32(this, 4, param_1);
}

/// `msofd:29812a25` — accoda la dword a `+4` se il contatore non ha
/// raggiunto otto elementi.
pub unsafe fn fn_29812a25(param_1: *mut u8) -> u32 {
    let index = rd32(param_1, 0x10) as i32;
    if index == 8 {
        return 0x800a_13ea;
    }
    let next = index.wrapping_add(1);
    wr32(param_1, 0x10, next as u32);
    let offset = 0x14 + (next as isize).wrapping_mul(4);
    wr32(param_1, offset as usize, rd32(param_1, 4));
    0
}

/// `msofd:29812d09` — incrementa la dword a `+0xa0`.
pub unsafe fn fn_29812d09(param_1: *mut u8) {
    let value = rd32(param_1, 0xa0) as i32;
    wr32(param_1, 0xa0, value.wrapping_add(1) as u32);
}

/// `msofd:298163ea` — scrive `param_1` a `+0x18` e restituisce 0.
pub unsafe fn fn_298163ea(this: *mut u8, param_1: u32) -> u32 {
    wr32(this, 0x18, param_1);
    0
}

/// `msofd:29840adc` — scrive `param_1` a `+4`.
pub unsafe fn fn_29840adc(this: *mut u8, param_1: u32) {
    wr32(this, 4, param_1);
}

/// `msofd:29856170` — azzera `+0x6c` e restituisce 0.
pub unsafe fn fn_29856170(param_1: *mut u8) -> u32 {
    wr32(param_1, 0x6c, 0);
    0
}

/// `msofd:29856177` — copia `+0x60` meno uno in `+0x6c` e restituisce 0.
pub unsafe fn fn_29856177(param_1: *mut u8) -> u32 {
    let value = rd32(param_1, 0x60) as i32;
    wr32(param_1, 0x6c, value.wrapping_sub(1) as u32);
    0
}

/// `msofd:2981bcf7` — vero se le dword a `+0x10` e `+0xc` coincidono.
pub unsafe fn fn_2981bcf7(param_1: *const u8) -> bool {
    rd32(param_1, 0x10) == rd32(param_1, 0xc)
}

/// `msofd:29909d90` — vero se `+8` e' valorizzato e i bit 0-1 della byte a
/// `+0x4d` sono accesi.
pub unsafe fn fn_29909d90(param_1: *const u8) -> u32 {
    if rd32(param_1, 8) != 0 && (*param_1.add(0x4d) & 3) != 0 {
        return 1;
    }
    0
}

/// `msofd:2981bb7d` — routine vuota.
pub fn fn_2981bb7d() {}

/// `msofd:2981bc9a` — routine vuota.
pub fn fn_2981bc9a() {}

/// `msofd:298fc46c` — routine vuota.
pub fn fn_298fc46c() {}

/// `msofd:2990774f` — routine vuota.
pub fn fn_2990774f() {}

/// `msofd:298adf08` — codice `0x800a1390`.
pub fn fn_298adf08() -> u32 {
    0x800a_1390
}

/// `msofd:298f9cfb` — dword puntata da `param_1`.
pub unsafe fn fn_298f9cfb(param_1: *const u8) -> u32 {
    rd32(param_1, 0)
}

/// `msofd:298f9ec0` — dword a `+0x18`.
pub unsafe fn fn_298f9ec0(param_1: *const u8) -> u32 {
    rd32(param_1, 0x18)
}

/// `msofd:298f9ec4` — dword puntata da `param_1`.
pub unsafe fn fn_298f9ec4(param_1: *const u8) -> u32 {
    rd32(param_1, 0)
}

/// `msofd:298fa086` — dword puntata da `param_1`.
pub unsafe fn fn_298fa086(param_1: *const u8) -> u32 {
    rd32(param_1, 0)
}

/// `msofd:298fa24f` — dword puntata da `param_1`.
pub unsafe fn fn_298fa24f(param_1: *const u8) -> u32 {
    rd32(param_1, 0)
}

/// `msofd:2981bb6d` — azzera quattro dword.
pub unsafe fn fn_2981bb6d(param_1: *mut u8) {
    wr32(param_1, 0, 0);
    wr32(param_1, 4, 0);
    wr32(param_1, 8, 0);
    wr32(param_1, 0xc, 0);
}

/// `msofd:2981bc8d` — azzera tre dword.
pub unsafe fn fn_2981bc8d(param_1: *mut u8) {
    wr32(param_1, 0, 0);
    wr32(param_1, 0xc, 0);
    wr32(param_1, 0x10, 0);
}

/// `msofd:2981bcdc` — azzera tre dword.
pub unsafe fn fn_2981bcdc(param_1: *mut u8) {
    wr32(param_1, 0, 0);
    wr32(param_1, 0xc, 0);
    wr32(param_1, 0x10, 0);
}

/// `msofd:29827349` — azzera due word e la dword a `+8`.
pub unsafe fn fn_29827349(param_1: *mut u8) {
    (param_1 as *mut u16).write_unaligned(0);
    (param_1.add(2) as *mut u16).write_unaligned(0);
    wr32(param_1, 8, 0);
}

/// `msofd:29855908` — imposta `+0x70`, `+0x74` e il qword a `+0x78`.
pub unsafe fn fn_29855908(this: *mut u8, param_1: i32, param_2: u32, param_3: u64) {
    wr32(this, 0x74, param_2);
    (this.add(0x78) as *mut u64).write_unaligned(param_3);
    wr32(this, 0x70, param_1.wrapping_add(0x5c) as u32);
}

/// `msofd:298e2682` — inizializza tre dword.
pub unsafe fn fn_298e2682(this: *mut u8, param_1: u32, param_2: u32) {
    wr32(this, 8, 0);
    wr32(this, 0, param_1);
    wr32(this, 4, param_2);
}

/// `msofd:29906cd7` — inizializza tre dword con il flag a `+8`.
pub unsafe fn fn_29906cd7(this: *mut u8, param_1: u32, param_2: u32) {
    wr32(this, 8, 1);
    wr32(this, 4, param_1);
    wr32(this, 0, param_2);
}

/// `msofd:29906dc6` — copia un qword e la dword successiva.
pub unsafe fn fn_29906dc6(this: *mut u8, param_1: *const u8) {
    (this as *mut u64).write_unaligned((param_1 as *const u64).read_unaligned());
    wr32(this, 8, rd32(param_1, 8));
}

/// `msofd:29911a22` — inizializza tre dword con `param_1` in testa.
pub unsafe fn fn_29911a22(this: *mut u8, param_1: u32) {
    wr32(this, 4, 0);
    wr32(this, 8, 0);
    wr32(this, 0, param_1);
}

/// `msofd:29911a33` — inizializza tre dword con `param_1` a `+4`.
pub unsafe fn fn_29911a33(this: *mut u8, param_1: u32) {
    wr32(this, 0, 0);
    wr32(this, 8, 0);
    wr32(this, 4, param_1);
}

/// `msofd:29903a87` — aggiorna lo slot indicizzato a `param_1*0x10`.
pub unsafe fn fn_29903a87(this: *mut u8, param_1: i32) {
    let slot = this.offset((param_1 as isize).wrapping_mul(0x10));
    if rd32(slot, 0x18) == 0 {
        wr32(slot, 0x14, 0xffff_ffff);
    }
    wr32(slot, 0x1c, 0);
}

/// `msofd:299082b2` — mappa 2 in 1 e accende il bit 0 della byte a `+9`.
pub unsafe fn fn_299082b2(this: *mut u8, mut param_1: i32) {
    if param_1 == 2 {
        param_1 = 1;
    }
    if param_1 == 1 {
        let flag = this.add(9);
        *flag |= 1;
    }
}

/// `msofd:298d331d` — vero se `param_1` e' zero.
pub fn fn_298d331d(param_1: i32) -> bool {
    param_1 == 0
}

/// `msofd:298e6f53` — azzera `+0x354` e restituisce 0.
pub unsafe fn fn_298e6f53(param_1: *mut u8) -> u32 {
    wr32(param_1, 0x354, 0);
    0
}

/// `msofd:298e6f5d` — copia `+0x334` meno uno in `+0x354` e restituisce 0.
pub unsafe fn fn_298e6f5d(param_1: *mut u8) -> u32 {
    let value = rd32(param_1, 0x334) as i32;
    wr32(param_1, 0x354, value.wrapping_sub(1) as u32);
    0
}

/// `msofd:298fc44c` — azzera due dword.
pub unsafe fn fn_298fc44c(param_1: *mut u8) {
    wr32(param_1, 0, 0);
    wr32(param_1, 4, 0);
}

/// `msofd:298fc483` — vero se le due coppie di dword coincidono.
pub unsafe fn fn_298fc483(this: *const u8, param_1: *const u8) -> bool {
    if rd32(this, 4) == rd32(param_1, 4) {
        return rd32(this, 0) == rd32(param_1, 0);
    }
    false
}

/// `msofd:29922286` — scrive `param_1` a `+0x110`.
pub unsafe fn fn_29922286(this: *mut u8, param_1: u32) {
    wr32(this, 0x110, param_1);
}

/// `msofd:299244fc` — incrementa la dword a `+4` e la restituisce.
pub unsafe fn fn_299244fc(param_1: *mut u8) -> u32 {
    let value = rd32(param_1, 4).wrapping_add(1);
    wr32(param_1, 4, value);
    value
}

/// `msofd:29922163` — zero se le tre dword coincidono, altrimenti uno.
pub unsafe fn fn_29922163(this: *const u8, param_1: *const u8) -> u32 {
    if rd32(this, 8) == rd32(param_1, 8)
        && rd32(this, 4) == rd32(param_1, 4)
        && rd32(this, 0) == rd32(param_1, 0)
    {
        return 0;
    }
    1
}

/// `msofd:298e26b1` — dword a `+0x84`.
pub unsafe fn fn_298e26b1(param_1: *const u8) -> u32 {
    rd32(param_1, 0x84)
}

/// `msofd:2992227f` — dword a `+0x110`.
pub unsafe fn fn_2992227f(param_1: *const u8) -> u32 {
    rd32(param_1, 0x110)
}

/// `msofd:29922293` — dword a `+0x108`.
pub unsafe fn fn_29922293(param_1: *const u8) -> u32 {
    rd32(param_1, 0x108)
}

/// `msofd:2992229a` — dword a `+0xc`.
pub unsafe fn fn_2992229a(param_1: *const u8) -> u32 {
    rd32(param_1, 0xc)
}

/// `msofd:2990e477` — routine vuota.
pub fn fn_2990e477() {}

/// `msofd:29911773` — costante 0.
pub fn fn_29911773() -> u32 {
    0
}

/// `msofd:29911aac` — costante 0.
pub fn fn_29911aac() -> u32 {
    0
}

/// `msofd:29911d2a` — costante 0.
pub fn fn_29911d2a() -> u32 {
    0
}

/// `msofd:29897c74` — dword indicizzata a `this + index*4 + 0x6c`.
pub unsafe fn fn_29897c74(this: *const u8, param_1: i32) -> u32 {
    let offset = (param_1 as isize).wrapping_mul(4).wrapping_add(0x6c);
    rd32(this, offset as usize)
}

/// `msofd:29876f8c` — vero per l'insieme di codici gestiti.
pub fn fn_29876f8c(param_1: i32) -> u32 {
    matches!(
        param_1,
        0 | 0x12 | 1 | 0x11 | 3 | 5 | 9 | 10 | 0xb | 0xf | 0x10 | 0x19 | 0x1a | 0x1b | 0x1c
            | 0x13 | 0x14 | 0x15 | 0x16 | 0x17 | 0x18
    ) as u32
}

/// `msofd:298cac90` — scrive `param_1` a `+0xe8`.
pub unsafe fn fn_298cac90(this: *mut u8, param_1: u32) {
    wr32(this, 0xe8, param_1);
}

/// `msofd:298d1641` — azzera i bit richiesti nelle dword a `+0xd8` e `+0xd4`.
pub unsafe fn fn_298d1641(this: *mut u8, param_1: u32) -> u32 {
    if (param_1 & 0xf000_0000) != 0 {
        wr32(this, 0xd8, rd32(this, 0xd8) & !(param_1 & 0xf000_0000));
    }
    if (param_1 & 0x0fff_ffff) != 0 {
        wr32(this, 0xd4, rd32(this, 0xd4) & !(param_1 & 0x0fff_ffff));
    }
    rd32(this, 0xd4)
}

/// `msofd:298d1670` — accende i bit richiesti nelle dword a `+0xd8` e `+0xd4`.
pub unsafe fn fn_298d1670(this: *mut u8, param_1: u32) -> u32 {
    if (param_1 & 0xf000_0000) != 0 {
        wr32(this, 0xd8, rd32(this, 0xd8) | (param_1 & 0xf000_0000));
    }
    if (param_1 & 0x0fff_ffff) != 0 {
        wr32(this, 0xd4, rd32(this, 0xd4) | (param_1 & 0x0fff_ffff));
    }
    rd32(this, 0xd4)
}

/// `msofd:298e6ed6` — valida `param_1` contro `+0x334` e lo copia a `+0x354`.
pub unsafe fn fn_298e6ed6(this: *mut u8, param_1: i32) -> u32 {
    if param_1 < -1 || (rd32(this, 0x334) as i32) < param_1 {
        return 0x800a_1396;
    }
    wr32(this, 0x354, param_1 as u32);
    0
}

/// `msofd:298fae2d` — inizializza l'oggetto con tipo 6 e azzera 0x20 dword.
pub unsafe fn fn_298fae2d(param_1: *mut u8) -> *mut u8 {
    wr32(param_1, 0x10, 0);
    wr32(param_1, 0x1c, 0);
    wr32(param_1, 0x18, 0);
    wr32(param_1, 0x14, 0);
    wr32(param_1, 8, 0);
    wr32(param_1, 0xc, 0);
    wr32(param_1, 4, 0);
    for index in 0..0x20usize {
        wr32(param_1, 0x20 + index * 4, 0);
    }
    wr32(param_1, 0, 6);
    wr32(param_1, 0xc, param_1 as usize as u32);
    param_1
}

/// `msofd:298fb0b1` — inizializza l'oggetto con tipo 5 e azzera 0x60 dword.
pub unsafe fn fn_298fb0b1(param_1: *mut u8) -> *mut u8 {
    wr32(param_1, 0x10, 0);
    wr32(param_1, 0x1c, 0);
    wr32(param_1, 0x18, 0);
    wr32(param_1, 0x14, 0);
    wr32(param_1, 0x20, 0xffff_ffff);
    wr32(param_1, 0xc, 0);
    wr32(param_1, 8, 0);
    wr32(param_1, 4, 0);
    for index in 0..0x60usize {
        wr32(param_1, 0x24 + index * 4, 0);
    }
    wr32(param_1, 0, 5);
    wr32(param_1, 0xc, param_1 as usize as u32);
    param_1
}

/// `msofd:29856105` — valida `param_1` contro `+0x60` e lo copia a `+0x6c`.
pub unsafe fn fn_29856105(this: *mut u8, param_1: i32) -> u32 {
    if param_1 < -1 || (rd32(this, 0x60) as i32) < param_1 {
        return 0x800a_1396;
    }
    wr32(this, 0x6c, param_1 as u32);
    0
}

/// `msofd:29856181` — incrementa `+0x6c` fino a `+0x60`.
pub unsafe fn fn_29856181(param_1: *mut u8) -> u32 {
    let limit = rd32(param_1, 0x60) as i32;
    let current = rd32(param_1, 0x6c) as i32;
    if limit == 0 {
        if current == -1 {
            wr32(param_1, 0x6c, 0);
            return 0;
        }
    } else if current < limit {
        wr32(param_1, 0x6c, current.wrapping_add(1) as u32);
        return 0;
    }
    0x800a_139c
}

/// `msofd:298561aa` — decrementa `+0x6c`.
pub unsafe fn fn_298561aa(param_1: *mut u8) -> u32 {
    let limit = rd32(param_1, 0x60) as i32;
    let current = rd32(param_1, 0x6c) as i32;
    if limit == 0 {
        if current == 0 {
            wr32(param_1, 0x6c, 0xffff_ffff);
            return 0;
        }
    } else if current >= 0 {
        wr32(param_1, 0x6c, current.wrapping_sub(1) as u32);
        return 0;
    }
    0x800a_139c
}

/// `msofd:298e6f6d` — incrementa `+0x354` fino a `+0x334`.
pub unsafe fn fn_298e6f6d(param_1: *mut u8) -> u32 {
    let limit = rd32(param_1, 0x334) as i32;
    let current = rd32(param_1, 0x354) as i32;
    if limit == 0 {
        if current == -1 {
            wr32(param_1, 0x354, 0);
            return 0;
        }
    } else if current < limit {
        wr32(param_1, 0x354, current.wrapping_add(1) as u32);
        return 0;
    }
    0x800a_139c
}

/// `msofd:298e6fa5` — decrementa `+0x354`.
pub unsafe fn fn_298e6fa5(param_1: *mut u8) -> u32 {
    let limit = rd32(param_1, 0x334) as i32;
    let current = rd32(param_1, 0x354) as i32;
    if limit == 0 {
        if current == 0 {
            wr32(param_1, 0x354, 0xffff_ffff);
            return 0;
        }
    } else if current >= 0 {
        wr32(param_1, 0x354, current.wrapping_sub(1) as u32);
        return 0;
    }
    0x800a_139c
}

/// `msofd:29840a3d` — accoda una voce da 0x18 byte se c'e' spazio.
pub unsafe fn fn_29840a3d(
    this: *mut u8,
    param_1: *const u8,
    param_2: u32,
    param_3: u32,
    param_4: u32,
) -> bool {
    let count = rd32(this, 4) as i32;
    let capacity = rd32(this, 0) as i32;
    if count < capacity {
        let base = rd32(this, 8);
        let slot = base
            .wrapping_add((count as u32).wrapping_mul(0x18)) as usize as *mut u8;
        wr32(slot, 0, rd32(param_1, 0));
        wr32(slot, 4, rd32(param_1, 4));
        let current = rd32(this, 4);
        let base = rd32(this, 8);
        let slot = base.wrapping_add(current.wrapping_mul(0x18)) as usize as *mut u8;
        wr32(slot, 0xc, param_2);
        wr32(slot, 0x10, param_3);
        wr32(slot, 0x14, param_4);
        wr32(this, 4, current.wrapping_add(1));
    }
    count < capacity
}

/// `msofd:298f9cfe` — indirizzo dello slot `param_1*0x11c + field`.
pub unsafe fn fn_298f9cfe(this: *const u8, param_1: i32) -> i32 {
    if param_1 < 0 || (rd32(this, 0) as i32) <= param_1 {
        return 0;
    }
    param_1
        .wrapping_mul(0x11c)
        .wrapping_add(rd32(this, 8) as i32)
}

/// `msofd:298f9ec7` — indirizzo dello slot `param_1*0x82 + field`.
pub unsafe fn fn_298f9ec7(this: *const u8, param_1: i32) -> i32 {
    if param_1 < 0 || (rd32(this, 0) as i32) <= param_1 {
        return 0;
    }
    param_1.wrapping_mul(0x82).wrapping_add(rd32(this, 8) as i32)
}

/// `msofd:298fa089` — indirizzo dello slot `param_1*0xa0 + field`.
pub unsafe fn fn_298fa089(this: *const u8, param_1: i32) -> i32 {
    if param_1 < 0 || (rd32(this, 0) as i32) <= param_1 {
        return 0;
    }
    param_1.wrapping_mul(0xa0).wrapping_add(rd32(this, 8) as i32)
}

/// `msofd:298fa252` — indirizzo dello slot `param_1*0x148 + field`.
pub unsafe fn fn_298fa252(this: *const u8, param_1: i32) -> i32 {
    if param_1 < 0 || (rd32(this, 0) as i32) <= param_1 {
        return 0;
    }
    param_1.wrapping_mul(0x148).wrapping_add(rd32(this, 4) as i32)
}

/// `msofd:298fa41e` — indirizzo dello slot `param_1*0x1a4 + field`.
pub unsafe fn fn_298fa41e(this: *const u8, param_1: i32) -> i32 {
    if param_1 < 0 || (rd32(this, 0) as i32) <= param_1 {
        return 0;
    }
    param_1.wrapping_mul(0x1a4).wrapping_add(rd32(this, 4) as i32)
}

/// `msofd:29906548` — confronto crescente fra due coppie di dword.
pub unsafe fn fn_29906548(this: *const u8, param_1: *const u8) -> bool {
    if rd32(this, 4) == rd32(param_1, 4) {
        return rd32(this, 0) < rd32(param_1, 0);
    }
    (rd32(this, 4) as i32) < (rd32(param_1 as *const u8, 4) as i32)
}

/// `msofd:2990656e` — confronto decrescente fra due coppie di dword.
pub unsafe fn fn_2990656e(this: *const u8, param_1: *const u8) -> bool {
    if rd32(this, 4) == rd32(param_1, 4) {
        return rd32(param_1, 0) < rd32(this, 0);
    }
    (rd32(param_1 as *const u8, 4) as i32) < (rd32(this, 4) as i32)
}

/// `msofd:299065b9` — confronto non crescente fra due coppie di dword.
pub unsafe fn fn_299065b9(this: *const u8, param_1: *const u8) -> bool {
    if rd32(this, 4) == rd32(param_1, 4) {
        return !(rd32(this, 0) < rd32(param_1, 0));
    }
    (rd32(param_1 as *const u8, 4) as i32) < (rd32(this, 4) as i32)
}

/// `msofd:29807766` — costante 0.
pub fn fn_29807766() -> u32 {
    0
}

/// `msofd:298092af` — routine vuota.
pub fn fn_298092af() {}

/// `msofd:298097e9` — costante 0.
pub fn fn_298097e9() -> u32 {
    0
}

/// `msofd:298182e2` — costante 0.
pub fn fn_298182e2() -> u32 {
    0
}

/// `msofd:29908f0f` — offset `param_1*0x20 + 0x10 + field`.
pub unsafe fn fn_29908f0f(this: *const u8, param_1: i32) -> i32 {
    param_1
        .wrapping_mul(0x20)
        .wrapping_add(0x10)
        .wrapping_add(rd32(this, 0x14) as i32)
}

/// `msofd:299097da` — errore se `+8` e' nullo, altrimenti test del bit 0 di
/// `+0x4c`.
pub unsafe fn fn_299097da(param_1: *const u8) -> u32 {
    if rd32(param_1, 8) == 0 {
        return 0x800a_138f;
    }
    ((*param_1.add(0x4c) & 1) == 0) as u32
}

/// `msofd:299097f1` — errore se `+8` e' nullo, altrimenti test del bit 1 di
/// `+0x4c`.
pub unsafe fn fn_299097f1(param_1: *const u8) -> u32 {
    if rd32(param_1, 8) == 0 {
        return 0x800a_138f;
    }
    ((*param_1.add(0x4c) & 2) == 0) as u32
}

/// `msofd:29813723` — vero se i campi `+0x24`, `+0x28` e `+0x2c` sono
/// valorizzati.
pub unsafe fn fn_29813723(param_1: *const u8) -> u32 {
    if rd32(param_1, 0x2c) != 0xffff_ffff
        && rd32(param_1, 0x24) != 0xffff_ffff
        && rd32(param_1, 0x28) != 0xffff_ffff
    {
        return 1;
    }
    0
}

/// `msofd:298d1d92` — mappa i codici 0xc, 0xd e 0x13 sui valori 1, 2 e 0.
pub fn fn_298d1d92(param_1: i32) -> i32 {
    if param_1 < 9 {
        return -1;
    }
    if param_1 > 0xb {
        if param_1 == 0xc {
            return 1;
        }
        if param_1 == 0xd {
            return 2;
        }
        if param_1 != 0x13 {
            return -1;
        }
    }
    0
}

/// `msofd:298186e4` — mappa le soglie dei codici sui relativi errori.
pub fn fn_298186e4(param_1: i32) -> u32 {
    if param_1 > 0x30402 {
        return 0x800a_1438;
    }
    if param_1 > 0x30209 {
        return 0x800a_1437;
    }
    if param_1 > 0x3019f {
        return 0x800a_1436;
    }
    if param_1 > 0x202cf {
        return 0x800a_1435;
    }
    (((param_1 != 0x202cf) as u32).wrapping_sub(1) & 0x49).wrapping_add(0x800a_13eb)
}

/// `msofd:29909da1` — vero se `+8` e' valorizzato e il bit 1 di `+0x4d` e'
/// acceso.
pub unsafe fn fn_29909da1(param_1: *const u8) -> u32 {
    if rd32(param_1, 8) != 0 && (*param_1.add(0x4d) & 2) != 0 {
        return 1;
    }
    0
}

/// `msofd:29909db2` — vero se `+8` e' valorizzato e il bit 0 di `+0x4d` e'
/// acceso.
pub unsafe fn fn_29909db2(param_1: *const u8) -> u32 {
    if rd32(param_1, 8) != 0 && (*param_1.add(0x4d) & 1) != 0 {
        return 1;
    }
    0
}

/// `msofd:2990bb92` — errore se `+8` e' nullo; altrimenti vero solo se il bit
/// 1 di `+0x4c` e' spento o il contatore e' esaurito.
pub unsafe fn fn_2990bb92(param_1: *const u8) -> u32 {
    if rd32(param_1, 8) == 0 {
        return 0x800a_138f;
    }
    let count = rd32(param_1, 0x338) as i32;
    if (*param_1.add(0x4c) & 2) != 0
        && (count < 1
            || rd32(param_1, 0x1b0) == 0xffff_ffff
            || count <= rd32(param_1, 0x33c) as i32)
    {
        return 0;
    }
    1
}

/// `msofd:2990bbc6` — errore se `+8` e' nullo; altrimenti vero solo se il bit
/// 0 di `+0x4c` e' spento o il contatore e' esaurito.
pub unsafe fn fn_2990bbc6(param_1: *const u8) -> u32 {
    if rd32(param_1, 8) == 0 {
        return 0x800a_138f;
    }
    let count = rd32(param_1, 0x338) as i32;
    if (*param_1.add(0x4c) & 1) != 0
        && (count < 1
            || rd32(param_1, 0x1b0) == 0xffff_ffff
            || (rd32(param_1, 0x33c) as i32) < 0)
    {
        return 0;
    }
    1
}

/// `msofd:298facc4` — inizializza il tipo 4 e azzera 0x40 dword.
pub unsafe fn fn_298facc4(param_1: *mut u8) {
    wr32(param_1, 4, 0xffff_ffff);
    wr32(param_1, 8, 0);
    wr32(param_1, 0xc, 0);
    wr32(param_1, 0x18, 0);
    wr32(param_1, 0x10, 0);
    wr32(param_1, 0x14, 0);
    for index in 0..0x40usize {
        wr32(param_1, 0x1c + index * 4, 0);
    }
    wr32(param_1, 0, 4);
}

/// `msofd:29907478` — imposta il codice 0xb o 2 e la word a `+8`.
pub unsafe fn fn_29907478(this: *mut u8, param_1: i16, param_2: i16) {
    if param_2 == 0xb {
        (this as *mut u16).write_unaligned(0xb);
        if param_1 == 0 {
            (this.add(8) as *mut u16).write_unaligned(0);
        } else {
            (this.add(8) as *mut u16).write_unaligned(0xffff);
        }
    } else {
        (this as *mut u16).write_unaligned(2);
        (this.add(8) as *mut u16).write_unaligned(param_1 as u16);
    }
}

/// `msofd:2990c6da` — vero se il codice dello slot e' 8 con valore diverso da
/// 10 oppure se il bit 0x2000 e' acceso.
pub unsafe fn fn_2990c6da(this: *const u8, param_1: i32) -> u32 {
    let offset = (param_1 as isize).wrapping_mul(0x38).wrapping_add(0x1d0);
    let code = (this.add(offset as usize) as *const u16).read_unaligned();
    let extra_offset = (param_1 as isize).wrapping_mul(4).wrapping_add(0x70);
    let extra = rd32(this, extra_offset as usize) as i32;
    if (code == 8 && extra != 10) || (code & 0x2000) != 0 {
        return 1;
    }
    0
}

/// `msofd:2981243b` — inizializza a -1 le coppie di dword degli slot.
pub unsafe fn fn_2981243b(param_1: *mut u8) {
    let count = rd32(param_1, 0x18) as i32;
    if count != -1 && count > 0 {
        for index in 0..count {
            let base = 0x28 + (index as usize) * 0x20;
            wr32(param_1, base, 0xffff_ffff);
            wr32(param_1, base + 4, 0xffff_ffff);
        }
    }
}

/// `msofd:298084c1` — fonde i sette campi di `param_1` nell'oggetto e
/// incrementa il contatore a `+0x20`.
pub unsafe fn fn_298084c1(this: *mut u8, param_1: *const u8) {
    if rd32(this, 0x20) == 0 {
        wr32(this, 0, rd32(param_1, 0));
        wr32(this, 4, rd32(param_1, 4));
        if rd32(this, 8) != rd32(param_1, 8) {
            wr32(this, 8, rd32(param_1, 8));
            if rd32(this, 0xc) as i32 == -1 {
                wr32(this, 0xc, rd32(param_1, 0xc));
            }
            wr32(this, 0x10, rd32(param_1, 0x10));
            wr32(this, 0x14, rd32(param_1, 0x14));
            wr32(this, 0x18, rd32(param_1, 0x18));
        }
    } else {
        wr32(this, 0, rd32(this, 0) | rd32(param_1, 0));
        wr32(this, 4, rd32(this, 4) | rd32(param_1, 4));
        if rd32(this, 8) != rd32(param_1, 8) {
            wr32(this, 8, 0xffff_ffff);
            wr32(this, 0xc, 0xffff_ffff);
            wr32(this, 0x10, 0xffff_ffff);
            wr32(this, 0x14, 0);
            wr32(this, 0x18, 0);
        }
    }
    let counter = rd32(this, 0x20);
    wr32(this, 0x20, counter.wrapping_add(1));
}

/// `msofd:298fae5c` — inizializza il tipo 3 e i riferimenti circolari.
pub unsafe fn fn_298fae5c(param_1: *mut u8) {
    wr32(param_1, 0x18, 0);
    wr32(param_1, 0x24, 0);
    wr32(param_1, 0x20, 0);
    wr32(param_1, 0x1c, 0);
    wr32(param_1, 0x28, 0xffff_ffff);
    wr32(param_1, 0x14, 0);
    wr32(param_1, 0x10, 0);
    wr32(param_1, 0x34, 0);
    wr32(param_1, 0x40, 0);
    wr32(param_1, 0x3c, 0);
    wr32(param_1, 0x38, 0);
    wr32(param_1, 0x2c, 0);
    wr32(param_1, 0x30, 0);
    wr32(param_1, 4, 0);
    (param_1.add(0x44) as *mut u16).write_unaligned(0);
    wr32(param_1, 0, 3);
    wr32(param_1, 0xc, 0);
    wr32(param_1, 0x14, param_1 as usize as u32);
    wr32(param_1, 0x30, param_1 as usize as u32);
}

/// `msofd:2981ca7f` — scrive due valori nel buffer `param_2`.
pub unsafe fn fn_2981ca7f(param_1: u32, param_2: *mut u8, param_3: u32) -> u32 {
    wr32(param_2, 0, param_1);
    wr32(param_2, 4, param_3);
    0
}

/// `msofd:2990a784` — inizializza i quattro blocchi da 0x10 byte e i campi
/// finali dell'oggetto.
pub unsafe fn fn_2990a784(param_1: *mut u8) {
    for index in 0..4usize {
        let base = 0x2b8 + index * 0x10;
        (param_1.add(base - 8) as *mut u16).write_unaligned(0);
        (param_1.add(base - 6) as *mut u16).write_unaligned(0);
        wr32(param_1, base, 0);
        (param_1.add(base + 0x40) as *mut u16).write_unaligned(0);
        (param_1.add(base + 0x42) as *mut u16).write_unaligned(0);
        wr32(param_1, base + 0x48, 0);
    }
    wr32(param_1, 0x33c, 0xffff_ffff);
    wr32(param_1, 0x2a0, 0);
    wr32(param_1, 0x2a8, 0);
    wr32(param_1, 0x2f4, 0);
    wr32(param_1, 0x338, 0);
    wr32(param_1, 0x340, 0);
    wr32(param_1, 0x344, 0);
    wr32(param_1, 0x348, 0);
    wr32(param_1, 0x34c, 0);
}

/// `msofd:298d2d6b` — confronta dieci campi e restituisce 1 se coincidono.
pub unsafe fn fn_298d2d6b(this: *const u8, param_1: *const u8) -> u32 {
    if rd32(this, 0x300) == rd32(param_1, 0x300)
        && rd32(this, 0x2fc) == rd32(param_1, 0x2fc)
        && rd32(this, 0x2f8) == rd32(param_1, 0x2f8)
        && rd32(this, 0x2f0) == rd32(param_1, 0x2f0)
        && rd32(this, 0x2ec) == rd32(param_1, 0x2ec)
        && rd32(this, 0x2e8) == rd32(param_1, 0x2e8)
        && rd32(this, 0x308) == rd32(param_1, 0x308)
        && rd32(this, 0x310) == rd32(param_1, 0x310)
        && rd32(this, 0x30c) == rd32(param_1, 0x30c)
    {
        return 1;
    }
    0
}

/// `msofd:299114dd` — dword dello slot `param_1` o 2 se l'indice non e'
/// valido.
pub unsafe fn fn_299114dd(this: *const u8, param_1: i32) -> u32 {
    let mut index = param_1;
    if index == -1 {
        index = rd32(this, 0x14) as i32;
    }
    if index == -1 || (rd32(this, 0x1c) as i32) <= index {
        return 2;
    }
    let address = (rd32(this, 0x18) as usize)
        .wrapping_add((index as isize).wrapping_mul(0x10) as usize)
        .wrapping_add(0xc);
    rd32(address as *const u8, 0)
}

/// `msofd:29816470` — errore per le combinazioni di codice e secondo
/// parametro non ammesse.
pub unsafe fn fn_29816470(param_1: i32, param_2: *const u8) -> u32 {
    let mut result = 0;
    if param_1 != 0 && param_1 != 0xd {
        let code = (param_2 as *const i16).read_unaligned();
        let bad = matches!(code, 0 | 9 | 10 | 0xb | 0xd)
            || (code == 1 && !matches!(param_1, 0x11 | 0x13 | 0x14 | 0x18));
        if bad {
            result = 0x800a_13ad;
        }
    }
    result
}

/// `msofd:29816a25` — azzera una dword ogni 0x28 byte nel buffer a `+0x20`.
pub unsafe fn fn_29816a25(param_1: *mut u8) {
    let mut index = 0i32;
    if (rd32(param_1, 0x30) as i32) > 0 {
        let mut offset = 0usize;
        loop {
            offset = offset.wrapping_add(0x28);
            let base = rd32(param_1, 0x20) as usize;
            let dst = base.wrapping_add(offset).wrapping_sub(4) as *mut u8;
            wr32(dst, 0, 0);
            index = index.wrapping_add(1);
            if index >= rd32(param_1, 0x30) as i32 {
                break;
            }
        }
    }
}

/// `msofd:298fc5c8` — normalizza i code page noti.
pub fn fn_298fc5c8(param_1: u32) -> u32 {
    let low = param_1 & 0x3ff;
    if low < 0xb {
        if low == 10 {
            if ((param_1 as u16) & 0xfc00) != 0xc00 {
                return param_1;
            }
        } else if low != 0 {
            if low == 6 {
                return 0x414;
            }
            if low != 7 && low != 9 {
                return param_1;
            }
        }
    } else if low != 0xc && low != 0x10 && low != 0x16 {
        if low != 0x1d {
            return param_1;
        }
        return 0x40b;
    }
    0x409
}

/// `msofd:298c1671` — inizializza otto valori di output.
pub unsafe fn fn_298c1671(
    param_1: *mut u8,
    param_2: *mut u8,
    param_3: *mut u8,
    param_4: *mut u8,
    param_5: *mut u8,
    param_6: *mut u8,
    param_7: *mut u8,
    param_8: *mut u8,
) {
    wr32(param_1, 0, 0xffff_ffff);
    wr32(param_3, 0, 0);
    wr32(param_2, 0, 0);
    wr32(param_4, 0, 0);
    wr32(param_5, 0, 0xffff_ffff);
    wr32(param_7, 0, 0);
    wr32(param_6, 0, 0);
    wr32(param_8, 0, 0);
}

/// `msofd:298c1648` — inizializza sei valori di output.
pub unsafe fn fn_298c1648(
    param_1: *mut u8,
    param_2: *mut u8,
    param_3: *mut u8,
    param_4: *mut u8,
    param_5: *mut u8,
    param_6: *mut u8,
) {
    wr32(param_1, 0, 0xffff_ffff);
    wr32(param_3, 0, 0);
    wr32(param_2, 0, 0);
    wr32(param_4, 0, 0xffff_ffff);
    wr32(param_6, 0, 0);
    wr32(param_5, 0, 0);
}

/// `msofd:29900a31` — azzera il buffer interno a `+0x278` per `param_1+2`
/// byte.
pub unsafe fn fn_29900a31(this: *mut u8, param_1: i32) -> u32 {
    let length = param_1.wrapping_add(2) as u32;
    let base = if length < 0x401 {
        this.add(0x278)
    } else {
        std::ptr::null_mut()
    };
    let mut offset = 0usize;
    for _ in 0..(length / 4) {
        wr32(base, offset, 0);
        offset = offset.wrapping_add(4);
    }
    for _ in 0..(length & 3) {
        *base.add(offset) = 0;
        offset = offset.wrapping_add(1);
    }
    0
}

/// `msofd:299117a4` — vero se i cinque campi indicati hanno i valori attesi.
pub unsafe fn fn_299117a4(param_1: *const u8) -> u32 {
    if rd32(param_1, 0xc) != 0
        && rd32(param_1, 0) != 0xffff_ffff
        && rd32(param_1, 0x30) == 0
        && rd32(param_1, 0x34) == 0
        && rd32(param_1, 0x38) == 0
    {
        1
    } else {
        0
    }
}

/// `msofd:298163a0` — riconosce il codice -0xfa5 con tipo 2..6.
pub unsafe fn fn_298163a0(param_1: *const u8) -> u32 {
    let code = rd32(param_1, 0) as i32;
    let kind = rd32(param_1, 0x14) as i32;
    ((code == -0xfa5) && matches!(kind, 2 | 3 | 4 | 5 | 6)) as u32
}

/// `msofd:2991007f` — vero se il puntatore a `+4` ha i due campi attesi.
pub unsafe fn fn_2991007f(param_1: *const u8) -> u32 {
    let base = rd32(param_1, 4) as usize;
    if base != 0
        && rd32(base as *const u8, 8) != 0
        && (*(base as *const u8).add(0x18) & 1) != 0
    {
        1
    } else {
        0
    }
}

/// `msofd:29842401` — vero se `param_1` cade nell'intervallo dello slot.
pub unsafe fn fn_29842401(this: *const u8, param_1: i32) -> u32 {
    let base = rd32(this, 0x38) as usize;
    let start = rd32(base as *const u8, 0x300) as i32;
    let count = rd32(base as *const u8, 0x304) as i32;
    if param_1 < start || count.wrapping_sub(1).wrapping_add(start) < param_1 {
        0
    } else {
        1
    }
}

/// `msofd:29816e4b` — vero quando il saldo degli slot liberi supera 0x2f.
pub unsafe fn fn_29816e4b(param_1: *const u8) -> u32 {
    let count = rd32(param_1, 0x30) as i32;
    let base = rd32(param_1, 0x20) as usize;
    let mut balance = 0i32;
    if count > 0 {
        let mut index = 0i32;
        let mut offset = 0usize;
        loop {
            if rd32(base as *const u8, offset) == 0xffff_ffff {
                balance = balance.wrapping_add(1);
                if balance > 0x2f {
                    return 1;
                }
            } else {
                balance = balance.wrapping_sub(1);
            }
            index = index.wrapping_add(1);
            offset = offset.wrapping_add(0x28);
            if index >= count {
                break;
            }
        }
    }
    0
}

/// `msofd:29812874` — cerca un byte con bit 0x80 negli slot da `+0x10`.
pub unsafe fn fn_29812874(param_1: *const u8) -> u32 {
    let index_offset = (rd32(param_1, 0x10) as i32)
        .wrapping_mul(4)
        .wrapping_add(0x14);
    let mut index = rd32(param_1, index_offset as usize) as i32;
    let end = rd32(param_1 as *const u8, 4) as i32;
    let base = rd32(param_1, 0) as usize;
    if index < end {
        let mut address = (base as isize)
            .wrapping_add(0x10)
            .wrapping_add((index as isize).wrapping_mul(0x28));
        loop {
            if (*(address as *const u8).add(1) & 0x80) != 0 {
                return 1;
            }
            index = index.wrapping_add(1);
            address = address.wrapping_add(0x28);
            if index >= end {
                break;
            }
        }
    }
    0
}

/// `msofd:298128a2` — somma il campo `+0xc` degli slot.
pub unsafe fn fn_298128a2(param_1: *const u8) -> i32 {
    let index_offset = (rd32(param_1, 0x10) as i32)
        .wrapping_mul(4)
        .wrapping_add(0x14);
    let index = rd32(param_1, index_offset as usize) as i32;
    let end = rd32(param_1 as *const u8, 4) as i32;
    let mut sum = 0i32;
    if index < end {
        let count = end.wrapping_sub(index);
        let base = rd32(param_1, 0) as usize;
        let mut offset = (index as isize)
            .wrapping_mul(0x28)
            .wrapping_add(0xc) as usize;
        for _ in 0..count {
            sum = sum.wrapping_add(rd32(base as *const u8, offset) as i32);
            offset = offset.wrapping_add(0x28);
        }
    }
    sum
}

/// `msofd:298128ca` — OR del campo `+0x10` degli slot.
pub unsafe fn fn_298128ca(param_1: *const u8) -> u32 {
    let index_offset = (rd32(param_1, 0x10) as i32)
        .wrapping_mul(4)
        .wrapping_add(0x14);
    let index = rd32(param_1, index_offset as usize) as i32;
    let end = rd32(param_1 as *const u8, 4) as i32;
    let mut value = 0u32;
    if index < end {
        let count = end.wrapping_sub(index);
        let base = rd32(param_1, 0) as usize;
        let mut offset = (index as isize)
            .wrapping_mul(0x28)
            .wrapping_add(0x10) as usize;
        for _ in 0..count {
            value |= rd32(base as *const u8, offset);
            offset = offset.wrapping_add(0x28);
        }
    }
    value
}

/// `msofd:298128f2` — OR del campo `+0x14` degli slot.
pub unsafe fn fn_298128f2(param_1: *const u8) -> u32 {
    let index_offset = (rd32(param_1, 0x10) as i32)
        .wrapping_mul(4)
        .wrapping_add(0x14);
    let index = rd32(param_1, index_offset as usize) as i32;
    let end = rd32(param_1 as *const u8, 4) as i32;
    let mut value = 0u32;
    if index < end {
        let count = end.wrapping_sub(index);
        let base = rd32(param_1, 0) as usize;
        let mut offset = (index as isize)
            .wrapping_mul(0x28)
            .wrapping_add(0x14) as usize;
        for _ in 0..count {
            value |= rd32(base as *const u8, offset);
            offset = offset.wrapping_add(0x28);
        }
    }
    value
}

/// `msofd:29812841` — cerca `param_1` negli slot e restituisce l'indice o -1.
pub unsafe fn fn_29812841(this: *const u8, param_1: i32) -> i32 {
    let end = rd32(this, 4) as i32;
    let index_offset = (rd32(this, 0x10) as i32)
        .wrapping_mul(4)
        .wrapping_add(0x14);
    let mut index = rd32(this, index_offset as usize) as i32;
    if index < end {
        let base = rd32(this, 0) as usize;
        let mut offset = (index as isize)
            .wrapping_mul(0x28)
            .wrapping_add(8) as usize;
        loop {
            if rd32(base as *const u8, offset) == param_1 as u32 {
                break;
            }
            index = index.wrapping_add(1);
            offset = offset.wrapping_add(0x28);
            if index >= end {
                break;
            }
        }
    }
    if end <= index {
        index = -1;
    }
    index
}

/// `msofd:29911bb9` — scrive una dword nel campo `+0xc` dell'oggetto a `+0x10`.
pub unsafe fn fn_29911bb9(this: *const u8, param_1: u32) -> u32 {
    let base = rd32(this, 0x10) as usize;
    wr32(base as *mut u8, 0xc, param_1);
    0
}

/// `msofd:29911bc8` — scrive una short estesa nel campo `+4` dell'oggetto a
/// `+0x10`.
pub unsafe fn fn_29911bc8(this: *const u8, param_1: i16) -> u32 {
    let base = rd32(this, 0x10) as usize;
    wr32(base as *mut u8, 4, param_1 as i32 as u32);
    0
}

/// `msofd:29904571` — azzera i due campi `+0x5c`/`+0x60` dell'oggetto a
/// `+0x10`.
pub unsafe fn fn_29904571(param_1: *const u8) {
    let base = rd32(param_1, 0x10) as usize;
    wr32(base as *mut u8, 0x5c, 0xffff_ffff);
    wr32(base as *mut u8, 0x60, 0);
}

/// `msofd:29903a72` — decrementa il contatore dello slot e lo invalida a zero.
pub unsafe fn fn_29903a72(this: *mut u8, param_1: i32) {
    let slot = (param_1 as isize).wrapping_mul(0x10);
    let counter_offset = slot.wrapping_add(0x18);
    let counter = rd32(this, counter_offset as usize) as i32;
    let next = counter.wrapping_sub(1);
    wr32(this, counter_offset as usize, next as u32);
    if next == 0 {
        wr32(this, slot.wrapping_add(0x14) as usize, 0xffff_ffff);
    }
}

/// `msofd:299074ae` — imposta codice e valore a `+8` secondo la variante.
pub unsafe fn fn_299074ae(this: *mut u8, param_1: i32, param_2: i16) {
    if param_2 == 10 {
        (this as *mut u16).write_unaligned(10);
    } else if param_2 == 0xb {
        (this as *mut u16).write_unaligned(0xb);
        if param_1 == 0 {
            (this.add(8) as *mut u16).write_unaligned(0);
            return;
        }
        (this.add(8) as *mut u16).write_unaligned(0xffff);
        return;
    } else {
        (this as *mut u16).write_unaligned(3);
    }
    wr32(this, 8, param_1 as u32);
}

/// `msofd:29911b8d` — errore se il primo campo e' nullo, altrimenti setter a
/// `+8` dell'oggetto a `+0x10`.
pub unsafe fn fn_29911b8d(this: *const u8, param_1: u32) -> u32 {
    if rd32(this, 0) == 0 {
        return 0x800a_13be;
    }
    let base = rd32(this, 0x10) as usize;
    wr32(base as *mut u8, 8, param_1);
    0
}

/// `msofd:29911b63` — imposta o azzera il bit 2 del campo `+0x10`.
pub unsafe fn fn_29911b63(this: *const u8, param_1: i32) -> u32 {
    let base = rd32(this, 0x10) as usize;
    let ptr = base as *mut u8;
    let value = rd32(ptr, 0x10);
    if param_1 == 0 {
        wr32(ptr, 0x10, value | 4);
    } else {
        wr32(ptr, 0x10, value & 0xffff_fffb);
    }
    0
}

/// `msofd:29911dd9` — imposta o azzera il bit 0 del campo `+4`.
pub unsafe fn fn_29911dd9(this: *const u8, param_1: i32) -> u32 {
    let base = rd32(this, 8) as usize;
    if base == 0 {
        return 0x800a_1393;
    }
    let ptr = base as *mut u8;
    let value = rd32(ptr, 4);
    if param_1 == 0 {
        wr32(ptr, 4, value & 0xffff_fffe);
    } else {
        wr32(ptr, 4, value | 1);
    }
    0
}

/// `msofd:29911dfd` — imposta o azzera il bit 1 del campo `+4`.
pub unsafe fn fn_29911dfd(this: *const u8, param_1: i32) -> u32 {
    let base = rd32(this, 8) as usize;
    if base == 0 {
        return 0x800a_1393;
    }
    let ptr = base as *mut u8;
    let value = rd32(ptr, 4);
    if param_1 == 0 {
        wr32(ptr, 4, value & 0xffff_fffd);
    } else {
        wr32(ptr, 4, value | 2);
    }
    0
}

/// `msofd:29908f20` — attiva o disattiva lo slot e aggiorna il contatore.
pub unsafe fn fn_29908f20(this: *mut u8, param_1: i32, param_2: i32) {
    let base = rd32(this, 0x14) as usize;
    let offset = (param_1 as isize).wrapping_mul(0x20);
    let address = base.wrapping_add(offset as usize) as *mut u8;
    let value = rd32(address, 0);
    if param_2 == 0 {
        if value != 0 {
            wr32(address, 0, 0);
            let count = rd32(this, 0x10) as i32;
            wr32(this, 0x10, count.wrapping_sub(1) as u32);
        }
    } else if value == 0 {
        wr32(address, 0, 1);
        let count = rd32(this, 0x10) as i32;
        wr32(this, 0x10, count.wrapping_add(1) as u32);
    }
}

/// `msofd:29908f59` — riempie gli slot e sincronizza il contatore.
pub unsafe fn fn_29908f59(this: *mut u8, param_1: i32) {
    let base = rd32(this, 0x14) as usize;
    if base != 0 && (rd32(this, 0xc) as i32) > 0 {
        let mut index = 0i32;
        let mut offset = 0usize;
        loop {
            index = index.wrapping_add(1);
            wr32(base.wrapping_add(offset) as *mut u8, 0, param_1 as u32);
            offset = offset.wrapping_add(0x20);
            if index >= rd32(this, 0xc) as i32 {
                break;
            }
        }
    }
    if param_1 == 0 {
        wr32(this, 0x10, 0);
    } else {
        wr32(this, 0x10, rd32(this, 0xc));
    }
}

/// `msofd:298024ab` — salva il valore a `+0x90` e aggiorna il campo `+4`
/// dell'oggetto a `+100`.
pub unsafe fn fn_298024ab(this: *mut u8, param_1: i32) {
    wr32(this, 0x90, param_1 as u32);
    let base = rd32(this, 100) as usize;
    let value = if param_1 == 2 { 2 } else { 1 };
    wr32(base as *mut u8, 4, value);
}

/// `msofd:29816a42` — conta gli slot il cui campo `+4` coincide.
pub unsafe fn fn_29816a42(this: *const u8, param_1: i32) -> i32 {
    let count = rd32(this, 0x30) as i32;
    let base = rd32(this, 0x20) as usize;
    let mut matches = 0i32;
    if count > 0 {
        let mut offset = 4usize;
        for _ in 0..count {
            if rd32(base as *const u8, offset) == param_1 as u32 {
                matches = matches.wrapping_add(1);
            }
            offset = offset.wrapping_add(0x28);
        }
    }
    matches
}

/// `msofd:2990d9c5` — confronta due liste di indici saltando le voci attive.
pub unsafe fn fn_2990d9c5(this: *const u8, param_1: i32, param_2: i32) -> u32 {
    let base = rd32(this, 0x14) as isize;
    let mut left = (param_1 as isize)
        .wrapping_mul(0x1c)
        .wrapping_add(4)
        .wrapping_add(base) as usize;
    let mut right = (param_2 as isize)
        .wrapping_mul(0x1c)
        .wrapping_add(4)
        .wrapping_add(base) as usize;
    loop {
        let mut current = rd32(left as *const u8, 0) as i32;
        while current != -1
            && rd32(
                this,
                (current as isize).wrapping_mul(0x58).wrapping_add(0x62c) as usize,
            ) != 0
        {
            left = left.wrapping_add(4);
            current = rd32(left as *const u8, 0) as i32;
        }
        let mut other = rd32(right as *const u8, 0) as i32;
        while other != -1
            && rd32(
                this,
                (other as isize).wrapping_mul(0x58).wrapping_add(0x62c) as usize,
            ) != 0
        {
            right = right.wrapping_add(4);
            other = rd32(right as *const u8, 0) as i32;
        }
        if current != other {
            break;
        }
        if current == -1 {
            return 1;
        }
        left = left.wrapping_add(4);
        right = right.wrapping_add(4);
    }
    0
}

/// `msofd:298e51d1` — cerca `param_1` in due tabelle e restituisce il campo
/// `+0xc` dello slot, oppure -1.
pub unsafe fn fn_298e51d1(this: *const u8, param_1: i32) -> u32 {
    let mut index = 0i32;
    let count = rd32(this, 0x334) as i32;
    if count > 0 {
        let base = rd32(this, 0x330) as usize;
        loop {
            let offset = (index as usize).wrapping_mul(0x10);
            if rd32(base as *const u8, offset.wrapping_add(4)) == param_1 as u32 {
                return rd32(base as *const u8, offset.wrapping_add(0xc));
            }
            index = index.wrapping_add(1);
            if index >= count {
                break;
            }
        }
    }
    index = 0;
    let count = rd32(this, 0x344) as i32;
    if count > 0 {
        let base = rd32(this, 0x340) as usize;
        loop {
            let offset = (index as usize).wrapping_mul(0x10);
            if rd32(base as *const u8, offset.wrapping_add(4)) == param_1 as u32 {
                return rd32(base as *const u8, offset.wrapping_add(0xc));
            }
            index = index.wrapping_add(1);
            if index >= count {
                break;
            }
        }
    }
    0xffff_ffff
}

/// `msofd:29919f88` — cerca `param_2` nella lista a stride 0x28 e restituisce
/// il campo `+8`, oppure 0.
pub unsafe fn fn_29919f88(param_1: *const u8, param_2: i32) -> i32 {
    let mut index = 0i32;
    let mut current = rd32(param_1, 0) as i32;
    loop {
        if current == -1 {
            return 0;
        }
        if current == param_2 {
            break;
        }
        index = index.wrapping_add(1);
        current = rd32(param_1, (index as usize).wrapping_mul(0x28)) as i32;
    }
    rd32(
        param_1,
        (index as usize).wrapping_mul(0x28).wrapping_add(8),
    ) as i32
}

/// `msofd:298faf64` — azzera `param_2` blocchi da 0x82 byte.
pub unsafe fn fn_298faf64(param_1: *mut u8, param_2: i32) {
    let total = param_2.wrapping_mul(0x82) as u32;
    let mut offset = 0usize;
    for _ in 0..(total >> 2) {
        wr32(param_1, offset, 0);
        offset = offset.wrapping_add(4);
    }
    for _ in 0..(total & 3) {
        *param_1.add(offset) = 0;
        offset = offset.wrapping_add(1);
    }
    let mut remaining = param_2;
    let mut block = param_1;
    let mut probe = param_1.add(2);
    while remaining != 0 {
        if probe as usize != 2 {
            (block as *mut u16).write_unaligned(0);
            for index in 0..0x20usize {
                wr32(block, 2 + index * 4, 0);
            }
        }
        block = block.add(0x82);
        probe = probe.add(0x82);
        remaining = remaining.wrapping_sub(1);
    }
}

/// `msofd:299039ee` — cerca o inserisce `param_1` nella tabella a `+0x3e0`.
pub unsafe fn fn_299039ee(this: *mut u8, param_1: i32) -> i32 {
    if param_1 < -0xfdc || param_1 > -4000 {
        let mut count = rd32(this, 4) as i32;
        let mut index = 0x3d;
        if index < count {
            loop {
                let offset = 0x3e0usize.wrapping_add((index as usize).wrapping_sub(0x3d) * 0x10);
                if rd32(this, offset) == param_1 as u32 {
                    return index;
                }
                index = index.wrapping_add(1);
                if index >= count {
                    break;
                }
            }
        }
        let insert = (count as isize).wrapping_add(1).wrapping_mul(0x10) as usize;
        wr32(this, insert, param_1 as u32);
        let slot = (count as isize).wrapping_mul(0x10);
        wr32(this, slot.wrapping_add(0x18) as usize, 0);
        wr32(this, slot.wrapping_add(0x14) as usize, 0xffff_ffff);
        count = count.wrapping_add(1);
        wr32(this, 4, count as u32);
        count.wrapping_sub(1)
    } else {
        (-4000i32).wrapping_sub(param_1)
    }
}

/// `msofd:298160fb` — risale gli slot dal fondo mantenendo il saldo delle
/// voci libere.
pub unsafe fn fn_298160fb(this: *const u8, param_1: i32) {
    let mut index = param_1.wrapping_sub(2);
    let mut balance = 1i32;
    if index >= 0 {
        let base = rd32(this, 0x20) as usize;
        let mut offset = (index as isize).wrapping_mul(0x28) as usize;
        loop {
            if rd32(base as *const u8, offset) == 0xffff_ffff {
                balance = balance.wrapping_sub(1);
                if balance < 1 {
                    return;
                }
            } else {
                balance = balance.wrapping_add(1);
            }
            index = index.wrapping_sub(1);
            offset = offset.wrapping_sub(0x28);
            if index < 0 {
                break;
            }
        }
    }
}

/// `msofd:298160c8` — scorre gli slot in avanti mantenendo il saldo delle voci
/// libere.
pub unsafe fn fn_298160c8(this: *const u8, param_1: i32) {
    let mut index = param_1.wrapping_add(1);
    let mut balance = 0i32;
    if index < rd32(this, 0x24) as i32 {
        let base = rd32(this, 0x20) as usize;
        let mut offset = (index as isize).wrapping_mul(0x28) as usize;
        loop {
            if rd32(base as *const u8, offset) == 0xffff_ffff {
                balance = balance.wrapping_add(1);
            } else {
                balance = balance.wrapping_sub(1);
                if balance < 1 {
                    return;
                }
            }
            index = index.wrapping_add(1);
            offset = offset.wrapping_add(0x28);
            if index >= rd32(this, 0x24) as i32 {
                break;
            }
        }
    }
}

/// `msofd:298081b5` — scambia i tre campi iniziali; i primi due passano da
/// uno scambio XOR.
pub unsafe fn fn_298081b5(this: *mut u8, param_1: *mut u8) {
    let mut value = rd32(this, 4) ^ rd32(param_1, 4);
    wr32(this, 4, value);
    value = rd32(param_1, 4) ^ value;
    wr32(param_1, 4, value);
    value = rd32(this, 4) ^ value;
    wr32(this, 4, value);

    value = rd32(this, 0) ^ rd32(param_1, 0);
    wr32(this, 0, value);
    value = rd32(param_1, 0) ^ value;
    wr32(param_1, 0, value);
    value = rd32(this, 0) ^ value;
    wr32(this, 0, value);

    let third = rd32(param_1, 8);
    wr32(param_1, 8, rd32(this, 8));
    wr32(this, 8, third);

    let first = rd32(param_1, 0);
    let second = rd32(param_1, 4);
    wr32(param_1, 0, rd32(this, 0));
    wr32(param_1, 4, rd32(this, 4));
    wr32(this, 0, first);
    wr32(this, 4, second);
}

/// `msofd:2980841e` — confronto lessicografico crescente fra due buffer
/// preceduti dalla lunghezza a `+0x200`.
pub unsafe fn fn_2980841e(this: *const u8, param_1: *const u8) -> bool {
    let left_len = rd32(this, 0x200);
    let right_len = rd32(param_1, 0x200);
    let mut remaining = if left_len <= right_len {
        left_len
    } else {
        right_len
    };
    let mut left = this;
    let mut right = param_1;
    let mut less = false;
    let mut equal = true;
    while remaining != 0 {
        remaining -= 1;
        let a = *left;
        let b = *right;
        less = a < b;
        equal = a == b;
        left = left.add(1);
        right = right.add(1);
        if !equal {
            break;
        }
    }
    let mut diff = 0i32;
    if !equal {
        diff = 1 - (less as i32) - (less as i32);
    }
    if diff == 0 {
        left_len < right_len
    } else {
        diff < 0
    }
}

/// `msofd:29808461` — confronto lessicografico decrescente fra due buffer
/// preceduti dalla lunghezza a `+0x200`.
pub unsafe fn fn_29808461(this: *const u8, param_1: *const u8) -> bool {
    let left_len = rd32(this, 0x200);
    let right_len = rd32(param_1, 0x200);
    let mut remaining = if left_len <= right_len {
        left_len
    } else {
        right_len
    };
    let mut left = this;
    let mut right = param_1;
    let mut less = false;
    let mut equal = true;
    while remaining != 0 {
        remaining -= 1;
        let a = *left;
        let b = *right;
        less = a < b;
        equal = a == b;
        left = left.add(1);
        right = right.add(1);
        if !equal {
            break;
        }
    }
    let mut diff = 0i32;
    if !equal {
        diff = 1 - (less as i32) - (less as i32);
    }
    if diff == 0 {
        right_len < left_len
    } else {
        0 < diff
    }
}

/// `msofd:298c9761` — vero per i codici noti dell'intervallo `-0xfc300xx`.
pub fn fn_298c9761(param_1: i32) -> u32 {
    let is_known;
    if param_1 < -0xfc3000d {
        if param_1 == -0xfc3000e
            || param_1 == -0xfc3003c
            || param_1 == -0xfc30021
            || param_1 == -0xfc30018
        {
            return 1;
        }
        is_known = param_1 == -0xfc30016;
    } else {
        if param_1 == -0xfc3000c || param_1 == -0xfc30009 {
            return 1;
        }
        if param_1 < -0xfc30005 {
            return 0;
        }
        if param_1 < -0xfc30003 {
            return 1;
        }
        is_known = param_1 == -0xfc30002;
    }
    if is_known {
        1
    } else {
        0
    }
}

/// `msofd:298d1a49` — converte un codice di tipo nel valore di tabella.
pub fn fn_298d1a49(param_1: i32) -> u32 {
    if param_1 < 0xe {
        if param_1 > 8 {
            return 0xffff_ffff;
        }
        if param_1 != 3 {
            if param_1 == 4 {
                return 0x14;
            }
            if param_1 == 5 {
                return 0x11;
            }
            if param_1 == 6 {
                return 4;
            }
            if param_1 != 7 {
                if param_1 != 8 {
                    return 0xffff_ffff;
                }
                return 0x66;
            }
        }
    } else {
        if param_1 == 0xe {
            return 0x80;
        }
        if param_1 == 0xf {
            return 0x7d;
        }
        if param_1 != 0x11 {
            if param_1 == 0x13 {
                return 0xffff_ffff;
            }
            if param_1 != 0x18 {
                return 0xffff_ffff;
            }
            return 0xc4;
        }
    }
    0x13
}

/// `msofd:298d1aab` — converte un codice di tipo nel valore di tabella.
pub fn fn_298d1aab(param_1: i32) -> u32 {
    if param_1 < 0xe {
        if param_1 > 8 {
            return 0xffff_ffff;
        }
        if param_1 == 3 || param_1 == 7 || param_1 == 8 {
            return 0;
        }
        if param_1 == 4 {
            return 3;
        }
        if param_1 == 5 {
            return 2;
        }
        if param_1 == 6 {
            return 4;
        }
        return 0xffff_ffff;
    }
    if param_1 == 0xe || param_1 == 0x11 || param_1 == 0x18 {
        return 0;
    }
    if param_1 == 0xf {
        return 2;
    }
    0xffff_ffff
}

/// Tabella inversa della permutazione a 256 byte usata da `2990bc33`.
const ANSI_ORDER_2990BC33: [u8; 256] = [
    12, 27, 25, 30, 23, 22, 29, 26, 28, 41, 21, 31, 32, 33, 34, 35,
    36, 37, 38, 39, 24, 9, 1, 2, 3, 4, 5, 6, 7, 8, 20, 10,
    0, 43, 47, 50, 51, 52, 53, 59, 60, 61, 62, 63, 64, 66, 69, 70,
    124, 125, 127, 130, 131, 132, 133, 134, 135, 136, 71, 72, 73, 74, 75, 76,
    77, 137, 154, 156, 160, 163, 174, 175, 177, 180, 189, 191, 193, 196, 197, 201,
    216, 217, 219, 222, 226, 228, 239, 240, 243, 244, 251, 78, 79, 80, 81, 82,
    83, 138, 153, 155, 159, 164, 173, 176, 178, 179, 190, 192, 194, 195, 198, 202,
    215, 218, 220, 221, 227, 229, 238, 241, 242, 245, 250, 84, 85, 86, 87, 11,
    13, 40, 56, 88, 46, 89, 90, 91, 92, 93, 224, 54, 213, 14, 15, 16,
    17, 57, 58, 45, 48, 94, 65, 68, 95, 96, 223, 55, 214, 18, 19, 248,
    42, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 49, 107, 67, 108, 109,
    110, 111, 128, 129, 112, 113, 114, 115, 116, 126, 117, 44, 118, 119, 120, 121,
    139, 141, 143, 147, 146, 149, 151, 157, 165, 167, 169, 172, 181, 183, 186, 188,
    162, 199, 204, 206, 208, 211, 210, 122, 254, 230, 233, 235, 236, 246, 252, 225,
    140, 142, 144, 148, 145, 150, 152, 158, 166, 168, 170, 171, 182, 184, 185, 187,
    161, 200, 203, 205, 207, 212, 209, 123, 255, 231, 232, 234, 237, 247, 253, 249,
];

/// `msofd:2990bc33` — indice del byte nella tabella di ordinamento a 256
/// elementi.
pub fn fn_2990bc33(param_1: i8) -> i32 {
    ANSI_ORDER_2990BC33[param_1 as u8 as usize] as i32
}

/// `msofd:299249a0` — scala decimale associata al codice richiesto.
pub fn fn_299249a0(param_1: u32) -> u32 {
    match param_1 {
        0 => 10000,
        1 => 1000,
        2 => 100,
        3 => 10,
        0xffff_fffb => 1_000_000_000,
        0xffff_fffc => 100_000_000,
        0xffff_fffd => 10_000_000,
        0xffff_fffe => 1_000_000,
        0xffff_ffff => 100_000,
        _ => 1,
    }
}

/// `msofd:299046db` — incrementa il contatore associato alla chiave, con
/// saturazione a 499 e contatore sentinella a `+8`.
pub unsafe fn fn_299046db(param_1: *mut u8) {
    let mut index = 0i32;
    let table = rd32(param_1, 0x10) as usize;
    let key = rd32(param_1, 0x28);
    loop {
        let offset = (index as usize)
            .wrapping_mul(0xc)
            .wrapping_add(0x68);
        if rd32(table as *const u8, offset) == key {
            break;
        }
        index = index.wrapping_add(1);
        if index >= 0x1e {
            index = -1;
            break;
        }
    }
    let offset = index.wrapping_mul(4).wrapping_add(0xc) as u32 as usize;
    let base = rd32(param_1, 0x20) as usize;
    let value = rd32(base as *const u8, offset).wrapping_add(1);
    wr32(base as *mut u8, offset, value);
    if value > 499 {
        wr32(base as *mut u8, offset, 0);
    }
}

/// `msofd:298561e8` — scrive una word nello slot indicato da `+0x6c`.
pub unsafe fn fn_298561e8(this: *mut u8, param_1: u16) -> u32 {
    let offset = rd32(this, 0x6c)
        .wrapping_mul(0x10)
        .wrapping_add(0xc)
        .wrapping_add(rd32(this, 0x5c)) as usize;
    (this.add(offset) as *mut u16).write_unaligned(param_1);
    0
}

/// `msofd:29907ffd` — dword dello slot `param_1`, oppure 0 se fuori limite.
pub unsafe fn fn_29907ffd(this: *const u8, param_1: i32) -> u32 {
    let base = rd32(this, 8) as *const u16;
    if base.is_null() || (*base as i32) <= param_1 {
        return 0;
    }
    let offset = (param_1 as isize).wrapping_mul(4).wrapping_add(8);
    (base.offset(offset) as *const u32).read_unaligned()
}

/// `msofd:298e850e` — azzera prima `2*param_2` dword e poi `param_2` coppie
/// di dword.
pub unsafe fn fn_298e850e(param_1: *mut u32, param_2: u32) {
    let count = (param_2 & 0x1fff_ffff) << 1;
    for index in 0..count {
        param_1.add(index as usize).write_unaligned(0);
    }
    let mut remaining = param_2;
    let mut current = param_1;
    while remaining != 0 {
        if !current.is_null() {
            current.write_unaligned(0);
            current.add(1).write_unaligned(0);
        }
        current = current.add(2);
        remaining -= 1;
    }
}

/// `msofd:298e5bab` — cerca la chiave nella prima tabella a `+0x330`.
pub unsafe fn fn_298e5bab(
    this: *const u8,
    param_1: *const u8,
    param_2: *mut i32,
) -> u32 {
    *param_2 = -1;
    let count = rd32(this, 0x334) as i32;
    if count > 0 {
        let base = rd32(this, 0x330) as usize;
        let key = rd32(param_1, 0xf4);
        let mut index = 0i32;
        loop {
            let offset = (index as usize)
                .wrapping_mul(0x10)
                .wrapping_add(0xc);
            if rd32(base as *const u8, offset) == key {
                *param_2 = index;
                return 1;
            }
            index = index.wrapping_add(1);
            if index >= count {
                break;
            }
        }
    }
    0
}

/// `msofd:298e5bef` — cerca la chiave nella seconda tabella a `+0x340`.
pub unsafe fn fn_298e5bef(
    this: *const u8,
    param_1: *const u8,
    param_2: *mut i32,
) -> u32 {
    *param_2 = -1;
    let count = rd32(this, 0x344) as i32;
    if count > 0 {
        let base = rd32(this, 0x340) as usize;
        let key = rd32(param_1, 0xf4);
        let mut index = 0i32;
        loop {
            let offset = (index as usize)
                .wrapping_mul(0x10)
                .wrapping_add(0xc);
            if rd32(base as *const u8, offset) == key {
                *param_2 = index;
                return 1;
            }
            index = index.wrapping_add(1);
            if index >= count {
                break;
            }
        }
    }
    0
}

/// `msofd:298e700e` — cerca `param_1` nel campo `+4` della prima tabella.
pub unsafe fn fn_298e700e(
    this: *const u8,
    param_1: i32,
    param_2: *mut i32,
) -> u32 {
    *param_2 = -1;
    if param_1 != -1 {
        let count = rd32(this, 0x334) as i32;
        if count > 0 {
            let base = rd32(this, 0x330) as usize;
            let mut index = 0i32;
            loop {
                let offset = (index as usize)
                    .wrapping_mul(0x10)
                    .wrapping_add(4);
                if rd32(base as *const u8, offset) == param_1 as u32 {
                    *param_2 = index;
                    return 0;
                }
                index = index.wrapping_add(1);
                if index >= count {
                    break;
                }
            }
        }
    }
    0
}

/// `msofd:298e5237` — cerca la chiave a `+0xf4` e accetta un output nullo.
pub unsafe fn fn_298e5237(
    this: *const u8,
    param_1: *const u8,
    param_2: *mut i32,
) -> u32 {
    if !param_2.is_null() {
        *param_2 = -1;
    }
    if rd32(param_1, 0xf4) != 0xffff_ffff {
        let count = rd32(this, 0x334) as i32;
        if count > 0 {
            let base = rd32(this, 0x330) as usize;
            let key = rd32(param_1, 0xf4);
            let mut index = 0i32;
            loop {
                let offset = (index as usize)
                    .wrapping_mul(0x10)
                    .wrapping_add(0xc);
                if rd32(base as *const u8, offset) == key {
                    if !param_2.is_null() {
                        *param_2 = index;
                    }
                    return 1;
                }
                index = index.wrapping_add(1);
                if index >= count {
                    break;
                }
            }
        }
    }
    0
}

/// `msofd:298e528c` — cerca la chiave nella seconda tabella, con due campi
/// obbligatori e output opzionale.
pub unsafe fn fn_298e528c(
    this: *const u8,
    param_1: *const u8,
    param_2: *mut i32,
) -> u32 {
    if rd32(param_1, 0x6c) == 0xffff_ffff || rd32(param_1, 0xf4) == 0xffff_ffff {
        if !param_2.is_null() {
            *param_2 = -1;
        }
        return 0;
    }
    if !param_2.is_null() {
        *param_2 = -1;
    }
    let count = rd32(this, 0x344) as i32;
    if count > 0 {
        let base = rd32(this, 0x340) as usize;
        let key = rd32(param_1, 0xf4);
        let mut index = 0i32;
        loop {
            let offset = (index as usize)
                .wrapping_mul(0x10)
                .wrapping_add(0xc);
            if rd32(base as *const u8, offset) == key {
                if !param_2.is_null() {
                    *param_2 = index;
                }
                return 1;
            }
            index = index.wrapping_add(1);
            if index >= count {
                break;
            }
        }
    }
    0
}

/// `msofd:2990d934` — accumula il rapporto degli slot attivi fino a quattro
/// voci della tabella a `+0x14`.
pub unsafe fn fn_2990d934(this: *const u8, param_1: i32, param_2: *mut i32) {
    *param_2 = param_1;
    let total = rd32(this, 4);
    *param_2.add(1) = 0;
    *param_2.add(2) = total as i32;
    if total == 0 {
        return;
    }
    let table_base = rd32(this, 0x14) as i32;
    let mut position = param_1
        .wrapping_mul(0x1c)
        .wrapping_add(4)
        .wrapping_add(table_base);
    let mut node = rd32(this, position as usize) as i32;
    if node == -1 {
        return;
    }
    loop {
        let bound = param_1
            .wrapping_mul(-0x1c)
            .wrapping_sub(table_base)
            .wrapping_sub(4)
            .wrapping_add(position) as u32
            & 0xffff_fffc;
        if (bound as i32) >= 0x10 {
            break;
        }
        node = node.wrapping_mul(0x58);
        if rd32(this, (node + 0x620) as usize) == 0 {
            break;
        }
        let factor = rd32(this, (node + 0x624) as usize) as i32;
        let divisor = rd32(this, 4);
        *param_2.add(1) = (*param_2.add(1)).wrapping_add(1);
        let product = factor.wrapping_mul(*param_2.add(2));
        *param_2.add(2) = ((product as u32) / divisor) as i32;
        if rd32(this, (node + 0x630) as usize) != 0 {
            return;
        }
        if rd32(this, (node + 0x634) as usize) != 0 {
            return;
        }
        node = rd32(this, (position + 4) as usize) as i32;
        position = position.wrapping_add(4);
        if node == -1 {
            return;
        }
    }
}

/// `msofd:298099d6` — estrae il valore da un nodo di testo, seguendo il campo
/// `+8` quando il tipo e' `0x400c`.
pub unsafe fn fn_298099d6(param_1: *const u8, param_2: *mut u32) {
    *param_2 = 0;
    let mut current = param_1;
    let kind = (current as *const i16).read_unaligned();
    if kind != 9 && kind != 0xd {
        if kind != 0x400c {
            return;
        }
        current = rd32(current, 8) as *const u8;
        let inner = (current as *const i16).read_unaligned();
        if inner != 0xd && inner != 9 {
            return;
        }
    }
    *param_2 = rd32(current, 8);
}

/// `msofd:29922704` — scorre la lista e restituisce nodo, valore a 64 bit e
/// quattro dword di coda.
pub unsafe fn fn_29922704(
    this: *const u8,
    param_1: *mut i32,
    param_2: *mut u64,
    param_3: *mut i32,
) {
    let mut node = *param_1 as usize;
    if node == 0xffff_ffff {
        let mut index = 0u32;
        let count = rd32(this, 4);
        if count != 0 {
            let mut slot = rd32(this, 0) as usize;
            loop {
                node = rd32(slot as *const u8, 0) as usize;
                if node != 0 {
                    break;
                }
                index = index.wrapping_add(1);
                slot = slot.wrapping_add(4);
                if index >= count {
                    break;
                }
            }
        }
    }
    let mut value = rd32(node as *const u8, 0) as i32;
    if value == 0 {
        let mut index = (rd32(node as *const u8, 4) as i32).wrapping_add(1) as u32;
        let count = rd32(this, 4);
        if index < count {
            let mut slot = rd32(this, 0).wrapping_add(index.wrapping_mul(4)) as usize;
            loop {
                value = rd32(slot as *const u8, 0) as i32;
                if value != 0 {
                    break;
                }
                index = index.wrapping_add(1);
                slot = slot.wrapping_add(4);
                if index >= count {
                    break;
                }
            }
        }
    }
    *param_1 = value;
    *param_2 = (node as *const u8)
        .add(8)
        .cast::<u64>()
        .read_unaligned();
    *param_3 = rd32(node as *const u8, 0x10) as i32;
    *param_3.add(1) = rd32(node as *const u8, 0x14) as i32;
    *param_3.add(2) = rd32(node as *const u8, 0x18) as i32;
    *param_3.add(3) = rd32(node as *const u8, 0x1c) as i32;
}

/// `msofd:29813f46` — scorre la lista e restituisce nodo e due dword.
pub unsafe fn fn_29813f46(
    this: *const u8,
    param_1: *mut i32,
    param_2: *mut i32,
    param_3: *mut i32,
) {
    let mut node = *param_1 as usize;
    if node == 0xffff_ffff {
        let mut index = 0u32;
        let count = rd32(this, 4);
        if count != 0 {
            let mut slot = rd32(this, 0) as usize;
            loop {
                node = rd32(slot as *const u8, 0) as usize;
                if node != 0 {
                    break;
                }
                index = index.wrapping_add(1);
                slot = slot.wrapping_add(4);
                if index >= count {
                    break;
                }
            }
        }
    }
    let mut value = rd32(node as *const u8, 0) as i32;
    if value == 0 {
        let mut index = (rd32(node as *const u8, 4) as i32).wrapping_add(1) as u32;
        let count = rd32(this, 4);
        if index < count {
            let mut slot = rd32(this, 0).wrapping_add(index.wrapping_mul(4)) as usize;
            loop {
                value = rd32(slot as *const u8, 0) as i32;
                if value != 0 {
                    break;
                }
                index = index.wrapping_add(1);
                slot = slot.wrapping_add(4);
                if index >= count {
                    break;
                }
            }
        }
    }
    *param_1 = value;
    *param_2 = rd32(node as *const u8, 8) as i32;
    *param_3 = rd32(node as *const u8, 0xc) as i32;
}

/// `msofd:29814230` — variante di `29813f46` con gli stessi due campi di
/// coda.
pub unsafe fn fn_29814230(
    this: *const u8,
    param_1: *mut i32,
    param_2: *mut i32,
    param_3: *mut i32,
) {
    let mut node = *param_1 as usize;
    if node == 0xffff_ffff {
        let mut index = 0u32;
        let count = rd32(this, 4);
        if count != 0 {
            let mut slot = rd32(this, 0) as usize;
            loop {
                node = rd32(slot as *const u8, 0) as usize;
                if node != 0 {
                    break;
                }
                index = index.wrapping_add(1);
                slot = slot.wrapping_add(4);
                if index >= count {
                    break;
                }
            }
        }
    }
    let mut value = rd32(node as *const u8, 0) as i32;
    if value == 0 {
        let mut index = (rd32(node as *const u8, 4) as i32).wrapping_add(1) as u32;
        let count = rd32(this, 4);
        if index < count {
            let mut slot = rd32(this, 0).wrapping_add(index.wrapping_mul(4)) as usize;
            loop {
                value = rd32(slot as *const u8, 0) as i32;
                if value != 0 {
                    break;
                }
                index = index.wrapping_add(1);
                slot = slot.wrapping_add(4);
                if index >= count {
                    break;
                }
            }
        }
    }
    *param_1 = value;
    *param_2 = rd32(node as *const u8, 8) as i32;
    *param_3 = rd32(node as *const u8, 0xc) as i32;
}

/// `msofd:298143af` — variante di `29813f46` con gli stessi due campi di
/// coda.
pub unsafe fn fn_298143af(
    this: *const u8,
    param_1: *mut i32,
    param_2: *mut i32,
    param_3: *mut i32,
) {
    let mut node = *param_1 as usize;
    if node == 0xffff_ffff {
        let mut index = 0u32;
        let count = rd32(this, 4);
        if count != 0 {
            let mut slot = rd32(this, 0) as usize;
            loop {
                node = rd32(slot as *const u8, 0) as usize;
                if node != 0 {
                    break;
                }
                index = index.wrapping_add(1);
                slot = slot.wrapping_add(4);
                if index >= count {
                    break;
                }
            }
        }
    }
    let mut value = rd32(node as *const u8, 0) as i32;
    if value == 0 {
        let mut index = (rd32(node as *const u8, 4) as i32).wrapping_add(1) as u32;
        let count = rd32(this, 4);
        if index < count {
            let mut slot = rd32(this, 0).wrapping_add(index.wrapping_mul(4)) as usize;
            loop {
                value = rd32(slot as *const u8, 0) as i32;
                if value != 0 {
                    break;
                }
                index = index.wrapping_add(1);
                slot = slot.wrapping_add(4);
                if index >= count {
                    break;
                }
            }
        }
    }
    *param_1 = value;
    *param_2 = rd32(node as *const u8, 8) as i32;
    *param_3 = rd32(node as *const u8, 0xc) as i32;
}

/// `msofd:298144ed` — variante di `29813f46` con gli stessi due campi di
/// coda.
pub unsafe fn fn_298144ed(
    this: *const u8,
    param_1: *mut i32,
    param_2: *mut i32,
    param_3: *mut i32,
) {
    let mut node = *param_1 as usize;
    if node == 0xffff_ffff {
        let mut index = 0u32;
        let count = rd32(this, 4);
        if count != 0 {
            let mut slot = rd32(this, 0) as usize;
            loop {
                node = rd32(slot as *const u8, 0) as usize;
                if node != 0 {
                    break;
                }
                index = index.wrapping_add(1);
                slot = slot.wrapping_add(4);
                if index >= count {
                    break;
                }
            }
        }
    }
    let mut value = rd32(node as *const u8, 0) as i32;
    if value == 0 {
        let mut index = (rd32(node as *const u8, 4) as i32).wrapping_add(1) as u32;
        let count = rd32(this, 4);
        if index < count {
            let mut slot = rd32(this, 0).wrapping_add(index.wrapping_mul(4)) as usize;
            loop {
                value = rd32(slot as *const u8, 0) as i32;
                if value != 0 {
                    break;
                }
                index = index.wrapping_add(1);
                slot = slot.wrapping_add(4);
                if index >= count {
                    break;
                }
            }
        }
    }
    *param_1 = value;
    *param_2 = rd32(node as *const u8, 8) as i32;
    *param_3 = rd32(node as *const u8, 0xc) as i32;
}

/// `msofd:299042f1` — inizializza l'oggetto a `+0x10` e i suoi trenta
/// contatori.
pub unsafe fn fn_299042f1(param_1: *mut u8) {
    let base = rd32(param_1, 0x10) as *mut u8;
    (base as *mut u16).write_unaligned(0);
    wr32(base, 0x54, 1);
    wr32(base, 0x58, 0);
    wr32(base, 0x5c, 0xffff_ffff);
    wr32(base, 0x60, 0xffff_ffff);
    let mut offset = 0usize;
    loop {
        wr32(base, offset.wrapping_add(0x68), 0);
        offset = offset.wrapping_add(0xc);
        if offset >= 0x168 {
            break;
        }
    }
}

/// `msofd:2990d011` — inizializza gli slot da `+0x620` con passo `0x58`.
pub unsafe fn fn_2990d011(param_1: *mut u8) {
    let mut current = param_1.add(0x620) as *mut u32;
    loop {
        let count = rd32(rd32(param_1, 0xc) as usize as *const u8, 0) as i32;
        let end = param_1.offset(
            count
                .wrapping_mul(0x58)
                .wrapping_add(0x620) as isize,
        ) as *mut u32;
        if (current as usize) >= (end as usize) {
            break;
        }
        *current.add(8) = 0xffff_ffff;
        *current.add(0x11) = 0xffff_ffff;
        *current = 0;
        *current.add(1) = 0;
        *current.add(3) = 0;
        *current.add(2) = 0;
        *current.add(4) = 0;
        *current.add(5) = 0;
        *current.add(6) = 0;
        *current.add(7) = 0;
        *current.add(0x10) = (*current.add(0x10) & 0xffff_fff6) | 6;
        current = current.add(0x16);
    }
}

/// `msofd:2990d8f5` — aggiorna il totale pesato degli slot attivi.
pub unsafe fn fn_2990d8f5(param_1: *mut u8) {
    if rd32(param_1, 4) == 0 {
        return;
    }
    let mut current = param_1.add(0x620) as *mut u32;
    loop {
        let count = rd32(rd32(param_1, 0xc) as usize as *const u8, 0) as i32;
        let end = param_1.offset(
            count
                .wrapping_mul(0x58)
                .wrapping_add(0x620) as isize,
        ) as *mut u32;
        if (current as usize) >= (end as usize) {
            break;
        }
        if *current != 0 {
            let factor = *current.add(1) as i32;
            let previous = rd32(param_1, 8) as i32;
            let product = factor.wrapping_mul(previous) as u32;
            let divisor = rd32(param_1, 4);
            wr32(param_1, 8, product / divisor);
        }
        current = current.add(0x16);
    }
}

/// `msofd:298d1cd7` — accessore composito: quattro campi principali e quattro
/// campi secondari con valori di default.
pub unsafe fn fn_298d1cd7(
    this: *const u8,
    param_1: *mut u32,
    param_2: *mut u32,
    param_3: *mut u32,
    param_4: *mut u32,
    param_5: *mut i32,
    param_6: *mut u32,
    param_7: *mut u32,
    param_8: *mut u32,
) -> u32 {
    if rd32(this, 0x10) == 0 {
        *param_1 = 0xffff_ffff;
        *param_2 = 0;
        *param_3 = 0;
        *param_4 = 0;
        *param_5 = -1;
        *param_6 = 0;
        *param_7 = 0;
        *param_8 = 0;
        return 0;
    }
    *param_1 = rd32(this, 0x14);
    *param_2 = rd32(this, 0xc);
    *param_3 = rd32(this, 0x10);
    *param_4 = rd32(this, 0x18);
    if rd32(this, 0x28) == 0xffff_ffff {
        *param_5 = -1;
        *param_6 = 0;
        *param_7 = 0;
        *param_8 = 0;
    } else {
        *param_5 = rd32(this, 0x28) as i32;
        *param_6 = rd32(this, 0x20);
        *param_7 = rd32(this, 0x24);
        *param_8 = rd32(this, 0x18);
    }
    1
}

/// `msofd:2990452c` — restituisce due campi dell'oggetto a `+0x10`, oppure due
/// zeri se l'indice non e' valido.
pub unsafe fn fn_2990452c(this: *const u8, param_1: *mut u32, param_2: *mut u32) {
    let base = rd32(this, 0x10) as usize;
    let index = rd32(base as *const u8, 0x5c) as i32;
    let count = rd32(base as *const u8, 0x60) as i32;
    if index == -1 || count == 0 || count == -1 {
        *param_1 = 0;
        *param_2 = 0;
    } else {
        let offset = index.wrapping_mul(0xc).wrapping_add(0x68) as usize;
        *param_1 = rd32(base as *const u8, offset);
        *param_2 = rd32(base as *const u8, 0x60);
    }
}

/// `msofd:2990e542` — vero se entrambi i puntatori a `+4`/`+8` hanno il campo
/// `+8` non nullo.
pub unsafe fn fn_2990e542(param_1: *const u8) -> u32 {
    let left = rd32(param_1, 4) as usize;
    let right = rd32(param_1, 8) as usize;
    if left != 0
        && right != 0
        && rd32(left as *const u8, 8) != 0
        && rd32(right as *const u8, 8) != 0
    {
        1
    } else {
        0
    }
}

// Tabelle e costanti del lotto 1B-46, estratte da `msofd.dll`.

const MSOFD_1B46_TABLE_2980C097: [u32; 19] = [
    0x00000000, 0x0000000d, 0x00000004, 0x00000002, 0x00000003, 0x00000001, 0x00000012, 0x00000011,
    0x00000005, 0x00000006, 0x0000000a, 0x0000000b, 0x0000000e, 0x0000000f, 0x00000007, 0x0000000c,
    0x00000014, 0x00000016, 0x00000015,
];

const MSOFD_1B46_TABLE_2980C0A3: [u32; 2] = [
    0x00000000, 0x00000001,
];

const MSOFD_1B46_TABLE_2981362C: [(u32, u32); 97] = [
    (0xf060fffa, 0x0000000d),
    (0xf060fff9, 0x00000003),
    (0xf060ffeb, 0x0000000e),
    (0xf060ffe7, 0x0000000c),
    (0xf060ffd6, 0x00000005),
    (0xf060ffd5, 0x00000006),
    (0xf060ffd4, 0x00000007),
    (0xf060ffd3, 0x00000008),
    (0xf060ffd2, 0x00000009),
    (0xf060ffcf, 0x0000000a),
    (0xf060ffce, 0x0000000b),
    (0xf060ff95, 0x000000b5),
    (0xf05efffe, 0x00000016),
    (0xf05bfffe, 0x0000001b),
    (0xf05bfffc, 0x0000001a),
    (0xf058fffc, 0x00000027),
    (0xf057fffe, 0x0000002d),
    (0xf057fff8, 0x0000002e),
    (0xf055ffff, 0x00000033),
    (0xf055fffe, 0x00000034),
    (0xf053fff1, 0x00000039),
    (0xf04fffe9, 0x0000003c),
    (0xf04fffd9, 0x0000003b),
    (0xf04efffe, 0x0000003f),
    (0xf04dfffe, 0x00000054),
    (0xf04dfffd, 0x00000055),
    (0xf04dfffb, 0x00000046),
    (0xf04dfffa, 0x00000053),
    (0xf04dfff6, 0x0000004c),
    (0xf04dfff1, 0x00000057),
    (0xf04dfff0, 0x00000056),
    (0xf04cfff7, 0x0000005b),
    (0xf04cfff5, 0x0000005c),
    (0xf04bffea, 0x00000063),
    (0xf04bffe9, 0x00000060),
    (0xf04bffdb, 0x0000005e),
    (0xf04bffda, 0x0000005f),
    (0xf04bffc6, 0x000000eb),
    (0xf049fffe, 0x00000067),
    (0xf049fffd, 0x00000069),
    (0xf048fffe, 0x0000006a),
    (0xf047ffe9, 0x0000006c),
    (0xf046ffea, 0x00000071),
    (0xf046ffe9, 0x00000070),
    (0xf046ffe6, 0x0000006f),
    (0xf045ffea, 0x00000079),
    (0xf045ffe9, 0x00000076),
    (0xf045ffe8, 0x00000075),
    (0xf045ffe7, 0x00000074),
    (0xf044ffe8, 0x0000007b),
    (0xf044ffe7, 0x0000007a),
    (0xf044ffe2, 0x0000007e),
    (0xf042fffe, 0x00000082),
    (0xf041fff8, 0x00000085),
    (0xf041ffe6, 0x00000086),
    (0xf03efffe, 0x00000088),
    (0xf03effe7, 0x00000089),
    (0xf03dfffe, 0x0000008c),
    (0xf03dfffd, 0x0000008e),
    (0xf03cfffe, 0x0000009c),
    (0xf03cfffd, 0x0000009b),
    (0xf03cfffc, 0x0000009d),
    (0xf03cfff6, 0x0000009e),
    (0xf03cfff3, 0x00000097),
    (0xf03cffe7, 0x00000095),
    (0xf03cffe6, 0x00000096),
    (0xf03cffdd, 0x000000a4),
    (0xf03cffdc, 0x000000a6),
    (0xf03cffd6, 0x000000a9),
    (0xf03cffce, 0x000000aa),
    (0xf03cffcd, 0x000000ab),
    (0xf03cffcb, 0x000000ae),
    (0xf03cffca, 0x000000af),
    (0xf03cffc0, 0x000000d2),
    (0xf03cffbb, 0x000000cb),
    (0xf03cffba, 0x000000cc),
    (0xf03cffb1, 0x000000d1),
    (0xf03cffa1, 0x000000ce),
    (0xf03cff9d, 0x000000cd),
    (0xf03cff97, 0x000000cf),
    (0xf037fffc, 0x000000b1),
    (0xf035fffe, 0x000000b7),
    (0xf035fffd, 0x000000ba),
    (0xf033fffe, 0x000000bd),
    (0xf033fffd, 0x000000c0),
    (0xf032fffd, 0x000000c2),
    (0xf031fffe, 0x000000c7),
    (0xf031fffd, 0x000000c9),
    (0xf031fffc, 0x000000ca),
    (0xf02efffe, 0x000000d8),
    (0xf02efffa, 0x000000d7),
    (0xf02afffe, 0x000000e3),
    (0xf029fffe, 0x000000e5),
    (0xf029fffd, 0x000000e6),
    (0xf027fffe, 0x000000ef),
    (0xf025fffe, 0x000000fa),
    (0xf025fffd, 0x000000f9),
];

const MSOFD_1B46_TABLE_298465A9: [u32; 25] = [
    0x00000000, 0x00000005, 0x00000003, 0x00000004, 0x00000002, 0x00000008, 0x00000009, 0x0000000e,
    0x00000008, 0x00000009, 0x0000000a, 0x0000000b, 0x0000000f, 0x00000001, 0x0000000c, 0x0000000d,
    0xffffffff, 0x00000007, 0x00000006, 0xffffffff, 0x00000010, 0x00000012, 0x00000011, 0xffffffff,
    0xffffffff,
];

const MSOFD_1B46_TABLE_298465B5: [u32; 2] = [
    0x00000000, 0x00000001,
];

const MSOFD_1B46_TABLE_29817B35: [u32; 256] = [
    0x00000060, 0x00000020, 0x00000020, 0x00000020, 0x00000020, 0x00000023, 0x00000003, 0x0000002b,
    0x00000001, 0x00000001, 0x00000027, 0x00000007, 0x0000002f, 0x00000000, 0x00000000, 0x00000000,
    0x00000060, 0x00000020, 0x00000000, 0x00000060, 0x00000010, 0x00000010, 0x00000010, 0x00000060,
    0x00000060, 0xfffff060, 0x00000000, 0xf060ff0c, 0x0000000d, 0x0000000b, 0xffffffff, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

const MSOFD_1B46_KEY_2990276F: [u8; 17] = [
    0x98, 0x76, 0x76, 0x5a, 0xef, 0x99, 0xd2, 0x34, 0xdc, 0xaa, 0x60, 0x8a, 0x30, 0x95, 0x83, 0x3f,
    0x29,
];

const MSOFD_1B46_TABLE_2990C5F0: [u8; 256] = [
    0x0f, 0x03, 0x0c, 0x01, 0x04, 0x0f, 0x00, 0x0f, 0x0f, 0x00, 0x0f, 0x00, 0x0f, 0x00, 0x03, 0x04,
    0x0f, 0x01, 0x00, 0x03, 0x00, 0x00, 0x00, 0x0f, 0x03, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00,
];

const MSOFD_1B46_TABLE_298EA22D: [u32; 256] = [
    0x00011e57, 0x00012d25, 0x000149c0, 0x0000dfd7, 0x00014980, 0x0000df97, 0x00014980, 0x00014980,
    0x00014980, 0x0000df97, 0x0000df97, 0x0000df97, 0x000149c0, 0x00014980, 0x00010880, 0x00010c57,
    0x00000025, 0x00002c19, 0x00001f6b, 0x00000c00, 0x000010d7, 0x00002da5, 0x00000081, 0x00012d25,
    0x00010925, 0x00000057, 0x00000025, 0x00000019, 0x0000002b, 0xffffffff, 0xffffffff, 0x00000000,
    0xfffff060, 0xf060ffff, 0xfffff05f, 0xf060ffa9, 0xfffff036, 0xf060ff95, 0xffffffff, 0x00000000,
    0xfffff05f, 0xf05fffff, 0xffffffff, 0x00000000, 0xfffff05e, 0xf05effff, 0xffffffff, 0x00000000,
    0xfffff05d, 0xf05dffff, 0xffffffff, 0x00000000, 0xfffff02c, 0xf02cffff, 0xffffffff, 0x00000000,
    0xfffff034, 0xf034ffff, 0xffffffff, 0x00000000, 0xfffff033, 0xf033ffff, 0xffffffff, 0x00000000,
    0xfffff05b, 0xf05bffff, 0xffffffff, 0x00000000, 0xfffff024, 0xf024ffff, 0xffffffff, 0x00000000,
    0xfffff05a, 0xf05affff, 0xfffff059, 0xf05afffd, 0xffffffff, 0x00000000, 0xfffff058, 0xf058ffff,
    0xffffffff, 0x00000000, 0xfffff057, 0xf057ffff, 0xffffffff, 0x00000000, 0xfffff056, 0xf056ffff,
    0xffffffff, 0x00000000, 0xfffff055, 0xf055ffff, 0xffffffff, 0x00000000, 0xfffff054, 0xf054ffff,
    0xffffffff, 0x00000000, 0xfffff053, 0xf053ffff, 0xffffffff, 0x00000000, 0xfffff052, 0xf052ffff,
    0xffffffff, 0x00000000, 0xfffff051, 0xf051ffff, 0xffffffff, 0x00000000, 0xfffff050, 0xf050ffff,
    0xffffffff, 0x00000000, 0xfffff04f, 0xf04fffeb, 0xfffff05f, 0xf04fffff, 0xffffffff, 0x00000000,
    0xfffff04e, 0xf04effff, 0xffffffff, 0x00000000, 0xfffff027, 0xf027ffff, 0xffffffff, 0x00000000,
    0xfffff04d, 0xf04dffff, 0xffffffff, 0x00000000, 0xfffff02e, 0xf02effff, 0xffffffff, 0x00000000,
    0xfffff04c, 0xf04cffff, 0xffffffff, 0x00000000, 0xfffff026, 0xf026ffff, 0xffffffff, 0x00000000,
    0xfffff04b, 0xf04bffeb, 0xfffff05f, 0xf04bffff, 0xfffff028, 0xf04bffc6, 0xffffffff, 0x00000000,
    0xfffff04a, 0xf04affff, 0xffffffff, 0x00000000, 0xfffff031, 0xf031ffff, 0xffffffff, 0x00000000,
    0xfffff049, 0xf049ffff, 0xffffffff, 0x00000000, 0xfffff048, 0xf048ffff, 0xffffffff, 0x00000000,
    0xfffff032, 0xf032ffff, 0xffffffff, 0x00000000, 0xfffff02b, 0xf02bffff, 0xffffffff, 0x00000000,
    0xfffff047, 0xf047ffeb, 0xfffff05f, 0xf047ffff, 0xffffffff, 0x00000000, 0xfffff046, 0xf046ffeb,
    0xfffff05f, 0xf046ffff, 0xffffffff, 0x00000000, 0xfffff045, 0xf045ffeb, 0xfffff05f, 0xf045ffff,
    0xffffffff, 0x00000000, 0xfffff044, 0xf044ffff, 0xffffffff, 0x00000000, 0xfffff042, 0xf042ffff,
    0xffffffff, 0x00000000, 0xfffff025, 0xf025ffff, 0xffffffff, 0x00000000, 0xfffff041, 0xf041fff9,
    0xfffff043, 0xf041ffff, 0xffffffff, 0x00000000, 0xfffff03f, 0xf03fffd9, 0xfffff040, 0xf03fffff,
    0xffffffff, 0x00000000, 0xfffff03e, 0xf03effff, 0xffffffff, 0x00000000, 0xfffff03d, 0xf03dffff,
    0xffffffff, 0x00000000, 0xfffff02d, 0xf02dffff, 0xffffffff, 0x00000000, 0xfffff029, 0xf029ffff,
    0xffffffff, 0x00000000, 0xfffff02a, 0xf02affff, 0xffffffff, 0x00000000, 0xfffff03c, 0xf03cffff,
    0xfffff03b, 0xf03cffdc, 0xfffff030, 0xf03cffc0, 0xfffff03a, 0xf03cffd6, 0xfffff039, 0xf03cffce,
    0xfffff038, 0xf03cffcb, 0xffffffff, 0x00000000, 0xfffff02f, 0xf02fffff, 0xffffffff, 0x00000000,
];

const MSOFD_1B46_LIST_2986579F: [u32; 2] = [
    0xf03cffaa, 0xf03cff9e,
];

const MSOFD_1B46_INIT_29945130: u64 = 0x4146925e00000000;

const MSOFD_1B46_TABLE_2980C541: [(i32, i32, i32); 7] = [
    (-4000, 0x35, -1),
    (-0xfa5, 0x1e7, 400),
    (-0xfaa, 0x59, 0x46),
    (-0xfac, 0xd, 10),
    (-0xfbc, 0x101, -1),
    (-0xfba, 0x43, 0x32),
    (-0xfbf, 0xfb, 200),
];

// ---------------------------------------------------------------------------
// Lotto 1B-46: mappature, inizializzatori e accessori diretti.
// ---------------------------------------------------------------------------

/// `msofd:2980c097` — valore della tabella dei codici a `0x29994444`.
pub fn fn_2980c097(param_1: i32) -> u32 {
    MSOFD_1B46_TABLE_2980C097[param_1 as usize]
}

/// `msofd:2980c0a3` — valore della tabella dei codici a `0x29994490`.
pub fn fn_2980c0a3(param_1: i32) -> u32 {
    MSOFD_1B46_TABLE_2980C0A3[param_1 as usize]
}

/// `msofd:298465a9` — valore della tabella dei codici a `0x299965ec`.
pub fn fn_298465a9(param_1: i32) -> u32 {
    MSOFD_1B46_TABLE_298465A9[param_1 as usize]
}

/// `msofd:298465b5` — valore della tabella dei codici a `0x29996650`.
pub fn fn_298465b5(param_1: i32) -> u32 {
    MSOFD_1B46_TABLE_298465B5[param_1 as usize]
}

/// `msofd:29817b35` — vero se i flag dello slot hanno il bit 1 e non il bit 2.
pub unsafe fn fn_29817b35(param_1: *const u8) -> u32 {
    let flags = MSOFD_1B46_TABLE_29817B35[rd32(param_1, 8) as usize];
    ((flags & 1) != 0 && (flags & 2) == 0) as u32
}

/// `msofd:298ea22d` — tipo 2/1 per i flag della tabella, altrimenti -1.
pub fn fn_298ea22d(param_1: i32) -> i32 {
    if param_1 == -1 {
        return -1;
    }
    let flags = MSOFD_1B46_TABLE_298EA22D[param_1 as usize];
    if (flags & 1) != 0 && (flags & 0x400) != 0 {
        return 2 - ((flags & 2) != 0) as i32;
    }
    -1
}

/// `msofd:2990c5f0` — bit 0 dei flag dello slot, oppure 1 per il codice -1.
pub unsafe fn fn_2990c5f0(this: *const u8, param_1: i32) -> u8 {
    let offset = (param_1 as isize)
        .wrapping_mul(0x38)
        .wrapping_add(0x1e4);
    let code = rd32(this, offset as usize) as i32;
    if code == -1 {
        1
    } else {
        MSOFD_1B46_TABLE_2990C5F0[code as usize] & 1
    }
}

/// `msofd:2990c615` — bit 2 dei flag dello slot, oppure 1 per il codice -1.
pub unsafe fn fn_2990c615(this: *const u8, param_1: i32) -> u32 {
    let offset = (param_1 as isize)
        .wrapping_mul(0x38)
        .wrapping_add(0x1e4);
    let code = rd32(this, offset as usize) as i32;
    if code == -1 {
        1
    } else {
        ((MSOFD_1B46_TABLE_2990C5F0[code as usize] & 4) >> 2) as u32
    }
}

/// `msofd:2990c63d` — bit 1 dei flag dello slot o del campo `+0x1e0`.
pub unsafe fn fn_2990c63d(this: *const u8, param_1: i32) -> u32 {
    let base = (param_1 as isize).wrapping_mul(0x38);
    let code = rd32(this, base.wrapping_add(0x1e4) as usize) as i32;
    if code == -1 {
        (rd32(this, base.wrapping_add(0x1e0) as usize) >> 1) & 1
    } else {
        ((MSOFD_1B46_TABLE_2990C5F0[code as usize] >> 1) & 1) as u32
    }
}

/// `msofd:2990c6ab` — bit 2 dei flag dello slot o del campo `+0x1e0`.
pub unsafe fn fn_2990c6ab(this: *const u8, param_1: i32) -> u32 {
    let base = (param_1 as isize).wrapping_mul(0x38);
    let code = rd32(this, base.wrapping_add(0x1e4) as usize) as i32;
    if code == -1 {
        (rd32(this, base.wrapping_add(0x1e0) as usize) >> 2) & 1
    } else {
        ((MSOFD_1B46_TABLE_2990C5F0[code as usize] >> 3) & 1) as u32
    }
}

/// `msofd:2990276f` — XOR in loco con la chiave ciclica di 17 byte.
pub unsafe fn fn_2990276f(param_1: *mut u8, param_2: u32) {
    let mut offset = 0u32;
    while offset < param_2 {
        let index = (offset as usize) % MSOFD_1B46_KEY_2990276F.len();
        *param_1.add(offset as usize) ^= MSOFD_1B46_KEY_2990276F[index];
        offset = offset.wrapping_add(1);
    }
}

/// `msofd:2990279d` — variante identica della XOR con chiave di 17 byte.
pub unsafe fn fn_2990279d(param_1: *mut u8, param_2: u32) {
    let mut offset = 0u32;
    while offset < param_2 {
        let index = (offset as usize) % MSOFD_1B46_KEY_2990276F.len();
        *param_1.add(offset as usize) ^= MSOFD_1B46_KEY_2990276F[index];
        offset = offset.wrapping_add(1);
    }
}

/// `msofd:2981362c` — cerca il codice nella tabella a 97 coppie.
pub fn fn_2981362c(param_1: i32) -> u32 {
    for &(key, value) in &MSOFD_1B46_TABLE_2981362C {
        if key == param_1 as u32 {
            return value;
        }
    }
    0xffff_ffff
}

/// `msofd:2980c541` — cerca il codice nella tabella locale a sette entry.
pub unsafe fn fn_2980c541(param_1: i32, param_2: *mut i32, param_3: *mut i32) -> u32 {
    for &(key, first, second) in &MSOFD_1B46_TABLE_2980C541 {
        if key == param_1 {
            if !param_2.is_null() {
                *param_2 = first;
            }
            if !param_3.is_null() {
                *param_3 = second;
            }
            return 1;
        }
    }
    0
}

/// `msofd:29897939` — inizializza il blocco con i due qword costanti.
pub unsafe fn fn_29897939(param_1: *mut u8) {
    (param_1.add(0x18) as *mut u64).write_unaligned(0);
    wr32(param_1, 0, 0);
    wr32(param_1, 4, 0xffff_ffff);
    wr32(param_1, 8, 0xffff_ffff);
    wr32(param_1, 0xc, 0xffff_ffff);
    wr32(param_1, 0x10, 0xffff_ffff);
    wr32(param_1, 0x20, 0);
    wr32(param_1, 0x24, 0);
    (param_1.add(0x28) as *mut u64).write_unaligned(MSOFD_1B46_INIT_29945130);
    wr32(param_1, 0x38, 0xffff_ffff);
    (param_1.add(0x30) as *mut u64).write_unaligned(MSOFD_1B46_INIT_29945130);
}

/// `msofd:2986579f` — indice della chiave nella lista a due elementi.
pub fn fn_2986579f(param_1: i32) -> i32 {
    for (index, &key) in MSOFD_1B46_LIST_2986579F.iter().enumerate() {
        if key == param_1 as u32 {
            return index as i32;
        }
    }
    -1
}

/// `msofd:2981699b` — cerca `param_1` negli slot da 0x28 byte e ne scrive
/// l'indirizzo in `param_2`.
pub unsafe fn fn_2981699b(this: *const u8, param_1: i32, param_2: *mut i32) -> bool {
    let count = rd32(this, 0x30) as i32;
    *param_2 = 0;
    let mut index = 0i32;
    if count > 0 {
        let base = rd32(this, 0x20) as usize;
        while index < count {
            let offset = (index as usize).wrapping_mul(0x28);
            let slot = base.wrapping_add(offset);
            if rd32(slot as *const u8, 4) == param_1 as u32 {
                *param_2 = slot as i32;
                break;
            }
            index = index.wrapping_add(1);
        }
    }
    index < count
}

/// `msofd:2990949e` — restituisce il campo `+0x1c` o l'errore `0x800a138f`.
pub unsafe fn fn_2990949e(this: *const u8, param_1: *mut u32) -> u32 {
    *param_1 = 0xffff_ffff;
    if rd32(this, 8) == 0 {
        return 0x800a_138f;
    }
    *param_1 = rd32(this, 0x1c);
    0
}

/// `msofd:299066f5` — tre uscite con complemento e flag di normalizzazione.
pub unsafe fn fn_299066f5(this: *const u8, param_1: *mut i32) {
    let low = rd32(this, 0) as i32;
    let high = rd32(this, 4);
    if rd32(this, 8) == 0 {
        let mut complement = !high;
        if low == 0 {
            complement = complement.wrapping_add(1);
        }
        *param_1 = low.wrapping_neg();
        *param_1.add(1) = complement as i32;
        *param_1.add(2) = if high == 0x8000_0000 && low == 0 {
            1
        } else {
            0
        };
    } else {
        *param_1 = low;
        *param_1.add(1) = high as i32;
        *param_1.add(2) = rd32(this, 8) as i32;
    }
}

/// `msofd:29907524` — salva quattro dword e azzera la word iniziale.
pub unsafe fn fn_29907524(this: *mut u8, param_1: *mut u32) {
    let first = rd32(this, 0);
    let second = rd32(this, 4);
    let third = rd32(this, 8);
    let fourth = rd32(this, 0xc);
    (this as *mut u16).write_unaligned(0);
    *param_1 = first;
    *param_1.add(1) = second;
    *param_1.add(2) = third;
    *param_1.add(3) = fourth;
}

/// `msofd:2986bfe8` — accessore composito a otto uscite.
pub unsafe fn fn_2986bfe8(
    this: *const u8,
    param_1: *mut u32,
    param_2: *mut u32,
    param_3: *mut u32,
    param_4: *mut u32,
    param_5: *mut u32,
    param_6: *mut u32,
    param_7: *mut u32,
    param_8: *mut u32,
) -> bool {
    *param_5 = 0xffff_ffff;
    *param_6 = 0;
    *param_7 = 0;
    *param_8 = 0;
    let empty = rd32(this, 0x10) == 0;
    if empty {
        *param_1 = 0xffff_ffff;
        *param_2 = 0;
        *param_3 = 0;
        *param_4 = 0;
    } else {
        *param_1 = rd32(this, 0x14);
        *param_2 = rd32(this, 0xc);
        *param_3 = rd32(this, 0x10);
        *param_4 = rd32(this, 0x18);
    }
    !empty
}

/// `msofd:29856130` — -1 se il campo `+0x6c` vale -1, altrimenti 0.
pub unsafe fn fn_29856130(this: *const u8, param_1: *mut i16) -> u32 {
    let value: i16 = if rd32(this, 0x6c) != 0xffff_ffff {
        0
    } else {
        -1
    };
    *param_1 = value;
    *param_1 = if value != 0 { -1 } else { 0 };
    0
}

/// `msofd:298e6f0a` — -1 se il campo `+0x354` vale -1, altrimenti 0.
pub unsafe fn fn_298e6f0a(this: *const u8, param_1: *mut i16) -> u32 {
    let value: i16 = if rd32(this, 0x354) != 0xffff_ffff {
        0
    } else {
        -1
    };
    *param_1 = value;
    *param_1 = if value != 0 { -1 } else { 0 };
    0
}

/// `msofd:2985614e` — -1 se `+0x6c` coincide con `+0x60`, altrimenti 0.
pub unsafe fn fn_2985614e(this: *const u8, param_1: *mut i16) -> u32 {
    let value: i16 = if rd32(this, 0x6c) != rd32(this, 0x60) {
        0
    } else {
        -1
    };
    *param_1 = value;
    *param_1 = if value != 0 { -1 } else { 0 };
    0
}

/// `msofd:298e6f2b` — -1 se `+0x354` coincide con `+0x334`, altrimenti 0.
pub unsafe fn fn_298e6f2b(this: *const u8, param_1: *mut i16) -> u32 {
    let value: i16 = if rd32(this, 0x354) != rd32(this, 0x334) {
        0
    } else {
        -1
    };
    *param_1 = value;
    *param_1 = if value != 0 { -1 } else { 0 };
    0
}

/// `msofd:298560f7` — copia `+0x6c` in uscita.
pub unsafe fn fn_298560f7(this: *const u8, param_1: *mut u32) -> u32 {
    *param_1 = rd32(this, 0x6c);
    0
}

/// `msofd:29856122` — copia `+0x60` in uscita.
pub unsafe fn fn_29856122(this: *const u8, param_1: *mut u32) -> u32 {
    *param_1 = rd32(this, 0x60);
    0
}

/// `msofd:29802545` — copia `+0x8c` in uscita.
pub unsafe fn fn_29802545(this: *const u8, param_1: *mut u32) -> u32 {
    *param_1 = rd32(this, 0x8c);
    0
}

/// `msofd:298e6ec5` — copia `+0x354` in uscita.
pub unsafe fn fn_298e6ec5(this: *const u8, param_1: *mut u32) -> u32 {
    *param_1 = rd32(this, 0x354);
    0
}

/// `msofd:298561ce` — word dello slot indicizzato da `+0x6c`.
pub unsafe fn fn_298561ce(this: *const u8, param_1: *mut u16) -> u32 {
    let index = rd32(this, 0x6c) as i32;
    let base = rd32(this, 0x5c) as i32;
    let offset = index
        .wrapping_mul(0x10)
        .wrapping_add(0xc)
        .wrapping_add(base);
    *param_1 = (this.offset(offset as isize) as *const u16).read_unaligned();
    0
}

/// `msofd:29840936` — copia sei dword da `param_1` a `this`.
pub unsafe fn fn_29840936(this: *mut u8, param_1: *const u8) {
    wr32(this, 8, rd32(param_1, 8));
    wr32(this, 0xc, rd32(param_1, 0xc));
    wr32(this, 0x10, rd32(param_1, 0x10));
    wr32(this, 0x14, rd32(param_1, 0x14));
    wr32(this, 0, rd32(param_1, 0));
    wr32(this, 4, rd32(param_1, 4));
}

/// `msofd:298e2698` — copia tre dword da `param_1` a `this`.
pub unsafe fn fn_298e2698(this: *mut u8, param_1: *const u8) {
    wr32(this, 0, rd32(param_1, 0));
    wr32(this, 4, rd32(param_1, 4));
    wr32(this, 8, rd32(param_1, 8));
}

/// `msofd:29906451` — copia due dword e azzera la terza.
pub unsafe fn fn_29906451(this: *mut u8, param_1: *const u8) {
    wr32(this, 0, rd32(param_1, 0));
    let second = rd32(param_1, 4);
    wr32(this, 8, 0);
    wr32(this, 4, second);
}

/// `msofd:29906468` — copia tre dword da `param_1` a `this`.
pub unsafe fn fn_29906468(this: *mut u8, param_1: *const u8) {
    wr32(this, 0, rd32(param_1, 0));
    wr32(this, 4, rd32(param_1, 4));
    wr32(this, 8, rd32(param_1, 8));
}

/// `msofd:2981a759` — copia 0x86 dword consecutive.
pub unsafe fn fn_2981a759(this: *mut u8, param_1: *const u8) {
    for index in 0..0x86usize {
        wr32(this, index * 4, rd32(param_1, index * 4));
    }
}

/// `msofd:298fc46d` — copia la prima dword solo se `param_2` non e' zero e
/// salva la lunghezza a `+4`.
pub unsafe fn fn_298fc46d(this: *mut u8, param_1: *const u8, param_2: i32) {
    if param_2 != 0 {
        wr32(this, 0, rd32(param_1, 0));
    }
    wr32(this, 4, param_2 as u32);
}

/// `msofd:29911c2e` — copia la prima e la terza dword.
pub unsafe fn fn_29911c2e(this: *mut u8, param_1: *const u8) {
    wr32(this, 0, rd32(param_1, 0));
    wr32(this, 8, rd32(param_1, 8));
}

/// `msofd:298e6ef9` — copia `+0x334` nell'uscita e restituisce 0.
pub unsafe fn fn_298e6ef9(this: *const u8, param_1: *mut u32) -> u32 {
    *param_1 = rd32(this, 0x334);
    0
}

/// `msofd:29908a98` — copia otto dword, con la coppia iniziale in coda.
pub unsafe fn fn_29908a98(this: *mut u8, param_1: *const u8) {
    wr32(this, 8, rd32(param_1, 8));
    wr32(this, 0xc, rd32(param_1, 0xc));
    wr32(this, 0x10, rd32(param_1, 0x10));
    wr32(this, 0x14, rd32(param_1, 0x14));
    wr32(this, 0x18, rd32(param_1, 0x18));
    wr32(this, 0x1c, rd32(param_1, 0x1c));
    wr32(this, 0, rd32(param_1, 0));
    wr32(this, 4, rd32(param_1, 4));
}

/// `msofd:2988fd99` — inizializza otto uscite e copia i campi solo se
/// `+0x10` e' valorizzato.
pub unsafe fn fn_2988fd99(
    this: *const u8,
    param_1: *mut u32,
    param_2: *mut u32,
    param_3: *mut u32,
    param_4: *mut u32,
    param_5: *mut u32,
    param_6: *mut u32,
    param_7: *mut u32,
    param_8: *mut u32,
) -> bool {
    *param_5 = 0xffff_ffff;
    *param_6 = 0;
    *param_7 = 0;
    *param_8 = 0;
    let empty = rd32(this, 0x10) == 0;
    if empty {
        *param_1 = 0xffff_ffff;
        *param_2 = 0;
        *param_3 = 0;
        *param_4 = 0;
    } else {
        *param_1 = rd32(this, 0x14);
        *param_2 = rd32(this, 0xc);
        *param_3 = rd32(this, 0x10);
        *param_4 = rd32(this, 0x18);
    }
    !empty
}

/// `msofd:298092b0` — copia otto dword dallo slot `param_2*0x20`.
pub unsafe fn fn_298092b0(this: *const u8, param_1: *mut u32, param_2: i32) {
    let src = (rd32(this, 0) as usize)
        .wrapping_add((param_2 as u32).wrapping_mul(0x20) as usize);
    for index in 0..8usize {
        *(param_1.add(index)) = rd32(src as *const u8, index * 4);
    }
}

/// `msofd:298d8630` — mappa lo stato a `+0x60` e i due flag su un codice.
pub unsafe fn fn_298d8630(this: *const u8, param_1: i32, param_2: i32) -> i32 {
    let state = rd32(this, 0x60) as i32;
    match state {
        0 => {
            if param_1 == 0 {
                (param_2 == 0) as i32 + 1
            } else {
                0
            }
        }
        1 => {
            let value: u32 = if param_1 != 0 { 0xffff_fffd } else { 0 };
            value.wrapping_add(3) as i32
        }
        2 => {
            if param_1 == 0 && param_2 != 0 {
                1
            } else {
                4
            }
        }
        _ => -1,
    }
}

/// `msofd:2990cfe2` — ricerca binaria nella tabella di coppie a `+0x10`.
pub unsafe fn fn_2990cfe2(this: *const u8, param_1: i32) -> i32 {
    let base = rd32(this, 0x10) as usize;
    let count = rd32(rd32(this, 0xc) as usize as *const u8, 0) as i32;
    let end = base.wrapping_add((count as u32).wrapping_mul(8) as usize);
    let mut cursor = base;
    loop {
        if end <= cursor {
            return -1;
        }
        let value = rd32(cursor as *const u8, 0) as i32;
        if value == param_1 {
            return ((cursor.wrapping_sub(base)) >> 3) as i32;
        }
        if param_1 <= value {
            return -1;
        }
        cursor = cursor.wrapping_add(8);
    }
}

/// `msofd:29840a35` — azzera il campo `+4` tramite `fn_29840adc`.
pub unsafe fn fn_29840a35(param_1: *mut u8) {
    fn_29840adc(param_1, 0);
}

/// `msofd:2981510d` — inizializza tramite `fn_29815151` e restituisce
/// l'oggetto.
pub unsafe fn fn_2981510d(param_1: *mut u8) -> *mut u8 {
    fn_29815151(param_1);
    param_1
}

/// `msofd:2981b2b7` — azzera tre campi tramite `fn_2981bc8d` e restituisce
/// l'oggetto.
pub unsafe fn fn_2981b2b7(param_1: *mut u8) -> *mut u8 {
    fn_2981bc8d(param_1);
    param_1
}

/// `msofd:2992229e` — inoltra l'indice al sotto-oggetto a `+0x54`.
pub unsafe fn fn_2992229e(this: *mut u8, param_1: i32) {
    fn_299114dd(this.add(0x54), param_1);
}

/// `msofd:29906d8b` — azzera il qword e il campo `+8`.
pub unsafe fn fn_29906d8b(param_1: *mut u8) -> *mut u8 {
    (param_1 as *mut u64).write_unaligned(0);
    fn_29906e01(param_1, 0);
    param_1
}

/// `msofd:29906d9d` — salva il qword e azzera il campo `+8`.
pub unsafe fn fn_29906d9d(this: *mut u8, param_1: u64) -> *mut u8 {
    (this as *mut u64).write_unaligned(param_1);
    fn_29906e01(this, 0);
    this
}

/// `msofd:29906e0b` — salva il qword e azzera il campo `+8`.
pub unsafe fn fn_29906e0b(this: *mut u8, param_1: u64) -> *mut u8 {
    (this as *mut u64).write_unaligned(param_1);
    fn_29906e01(this, 0);
    this
}

/// `msofd:298139f0` — inizializza i campi a `+0x14` e l'oggetto.
pub unsafe fn fn_298139f0(param_1: *mut u8) -> *mut u8 {
    fn_298fc44c(param_1.add(0x14));
    fn_298084a4(param_1);
    param_1
}

/// `msofd:298085ee` — inizializza i campi a `+0x14`, l'oggetto e `+0x20`.
pub unsafe fn fn_298085ee(param_1: *mut u8) -> *mut u8 {
    fn_298fc44c(param_1.add(0x14));
    fn_298084a4(param_1);
    fn_298084a4(param_1);
    wr32(param_1, 0x20, 0);
    param_1
}

/// `msofd:29840915` — azzera due dword e imposta i tre valori -1/0.
pub unsafe fn fn_29840915(param_1: *mut u8) -> *mut u8 {
    fn_298fc44c(param_1);
    wr32(param_1, 8, 0xffff_ffff);
    wr32(param_1, 0xc, 0xffff_ffff);
    wr32(param_1, 0x10, 0);
    wr32(param_1, 0x14, 0xffff_ffff);
    param_1
}

/// `msofd:2990c5a3` — azzera i campi e imposta le cinque dword a -1.
pub unsafe fn fn_2990c5a3(param_1: *mut u8) -> *mut u8 {
    fn_298fc44c(param_1);
    wr32(param_1, 0x20, 0);
    wr32(param_1, 0x1c, 0);
    wr32(param_1, 0x18, 0);
    wr32(param_1, 0, 0);
    wr32(param_1, 4, 0);
    wr32(param_1, 8, 0xffff_ffff);
    wr32(param_1, 0x14, 0xffff_ffff);
    wr32(param_1, 0x10, 0xffff_ffff);
    wr32(param_1, 0xc, 0xffff_ffff);
    param_1
}

/// `msofd:298e854f` — inizializza `param_2` elementi distanziati di 0x10
/// byte.
pub unsafe fn fn_298e854f(param_1: *mut u8, mut param_2: i32) {
    let mut cursor = param_1;
    while param_2 != 0 {
        fn_298e47fd(cursor);
        cursor = cursor.add(0x10);
        param_2 = param_2.wrapping_sub(1);
    }
}

/// `msofd:29902c5b` — chiama `param_2` volte la routine vuota
/// `fn_298fc46c`.
pub unsafe fn fn_29902c5b(_param_1: u32, mut param_2: i32) {
    while param_2 != 0 {
        fn_298fc46c();
        param_2 = param_2.wrapping_sub(1);
    }
}

/// `msofd:29911993` — copia la dword del sotto-oggetto a `+8` nell'uscita.
pub unsafe fn fn_29911993(this: *mut u8, param_1: *mut u32) -> u32 {
    let base = rd32(this, 8) as usize;
    let value = fn_298f9cfb(base.wrapping_add(0x10) as *const u8);
    *param_1 = value;
    0
}

/// `msofd:29910186` — vero se il controllo a `+4` passa `fn_299097f1`.
pub unsafe fn fn_29910186(param_1: *const u8) -> bool {
    let target = rd32(param_1, 4) as usize as *const u8;
    fn_299097f1(target) == 0
}

/// `msofd:29812e86` — vero se uno slot ha un oggetto con `+8` valorizzato e
/// flag in `fn_29909d90`.
pub unsafe fn fn_29812e86(param_1: *const u8) -> u32 {
    let count = rd32(param_1, 0x1c) as i32;
    let mut index = 0i32;
    if count > 0 {
        loop {
            let item = rd32(param_1, 0x28 + index as usize * 0x10) as usize;
            if item != 0
                && rd32(item as *const u8, 8) != 0
                && fn_29909d90(item as *const u8) != 0
            {
                return 1;
            }
            index = index.wrapping_add(1);
            if index >= count {
                break;
            }
        }
    }
    0
}

/// `msofd:2983f23b` — inoltra quattro dword all'oggetto selezionato a
/// `+0x6c`/`+0x70`.
pub unsafe fn fn_2983f23b(
    this: *mut u8,
    param_1: u32,
    param_2: u32,
    param_3: u32,
    param_4: u32,
) {
    let mut base = rd32(this, 0x70);
    if base == 0 {
        base = rd32(this, 0x6c);
    }
    let target = rd32(base as *const u8, 0x68) as *mut u8;
    fn_298163cb(target, param_1, param_2, param_3, param_4);
}

/// `msofd:29807e26` — wrapper della routine vuota `fn_298fc46c`.
pub fn fn_29807e26() {
    fn_298fc46c();
}

/// `msofd:2980860f` — wrapper della routine vuota `fn_298fc46c`.
pub fn fn_2980860f() {
    fn_298fc46c();
}

/// `msofd:2980885d` — wrapper della routine vuota `fn_298fc46c`.
pub fn fn_2980885d() {
    fn_298fc46c();
}

/// `msofd:29808a61` — wrapper della routine vuota `fn_298fc46c`.
pub fn fn_29808a61() {
    fn_298fc46c();
}

/// `msofd:29808bab` — wrapper della routine vuota `fn_298fc46c`.
pub fn fn_29808bab() {
    fn_298fc46c();
}

/// `msofd:29808c97` — wrapper della routine vuota `fn_298fc46c`.
pub fn fn_29808c97() {
    fn_298fc46c();
}

/// `msofd:29808d82` — wrapper della routine vuota `fn_298fc46c`.
pub fn fn_29808d82() {
    fn_298fc46c();
}

/// `msofd:298092f4` — wrapper della routine vuota `fn_298fc46c`.
pub fn fn_298092f4() {
    fn_298fc46c();
}

/// `msofd:298d2c7f` — inoltra l'oggetto a `+0x2f8` e restituisce 0.
pub unsafe fn fn_298d2c7f(this: *mut u8, param_1: *const u8) -> u32 {
    fn_29906468(this.add(0x2f8), param_1);
    0
}

/// `msofd:298fc456` — inoltra i tre argomenti e restituisce l'oggetto.
pub unsafe fn fn_298fc456(this: *mut u8, param_1: *const u8, param_2: i32) -> *mut u8 {
    fn_298fc46d(this, param_1, param_2);
    this
}

/// `msofd:29809091` — copia lo slot `param_2*0x20` e restituisce l'uscita.
pub unsafe fn fn_29809091(this: *const u8, param_1: *mut u32, param_2: i32) -> *mut u32 {
    fn_298092b0(this, param_1, param_2);
    param_1
}

/// `msofd:29840aa2` — decrementa il contatore e copia l'elemento corrente.
pub unsafe fn fn_29840aa2(this: *mut u8, param_1: *mut u8) -> bool {
    let count = rd32(this, 4) as i32;
    if count > 0 {
        wr32(this, 4, count.wrapping_sub(1) as u32);
        let base = rd32(this, 8) as usize;
        let offset = base.wrapping_add(
            (count.wrapping_sub(1) as u32).wrapping_mul(0x18) as usize,
        );
        fn_29840936(param_1, offset as *const u8);
    }
    count > 0
}

/// `msofd:298d2c93` — inoltra l'oggetto a `+0x2e8` se il flag a `+0x308` e'
/// attivo.
pub unsafe fn fn_298d2c93(this: *const u8, param_1: *mut u8) -> u32 {
    if (*this.add(0x308) & 3) == 0 {
        return 0x800a_13d6;
    }
    fn_29906468(param_1, this.add(0x2e8));
    0
}

/// `msofd:29856d09` — azzera e inizializza elementi da quattro dword.
pub unsafe fn fn_29856d09(param_1: *mut u32, mut param_2: u32) {
    let mut cursor = param_1;
    let zeros = (param_2 & 0x0fff_ffff).wrapping_shl(2);
    for _ in 0..zeros {
        *cursor = 0;
        cursor = cursor.add(1);
    }
    let mut element = param_1;
    while param_2 != 0 {
        if !element.is_null() {
            fn_29855763(element as *mut u8);
        }
        element = element.add(4);
        param_2 = param_2.wrapping_sub(1);
    }
}

/// `msofd:298e8571` — azzera e inizializza elementi da quattro dword.
pub unsafe fn fn_298e8571(param_1: *mut u32, mut param_2: u32) {
    let mut cursor = param_1;
    let zeros = (param_2 & 0x0fff_ffff).wrapping_shl(2);
    for _ in 0..zeros {
        *cursor = 0;
        cursor = cursor.add(1);
    }
    let mut element = param_1;
    while param_2 != 0 {
        if !element.is_null() {
            fn_298e47eb(element as *mut u8);
        }
        element = element.add(4);
        param_2 = param_2.wrapping_sub(1);
    }
}

/// `msofd:29902f53` — azzera e inizializza elementi da due dword.
pub unsafe fn fn_29902f53(param_1: *mut u32, mut param_2: u32) {
    let mut cursor = param_1;
    let zeros = (param_2 & 0x1fff_ffff).wrapping_shl(1);
    for _ in 0..zeros {
        *cursor = 0;
        cursor = cursor.add(1);
    }
    let mut element = param_1;
    while param_2 != 0 {
        if !element.is_null() {
            fn_298fc44c(element as *mut u8);
        }
        element = element.add(2);
        param_2 = param_2.wrapping_sub(1);
    }
}

/// `msofd:298fafbd` — azzera e inizializza elementi da 0xa0 byte.
pub unsafe fn fn_298fafbd(param_1: *mut u32, mut param_2: i32) {
    let mut cursor = param_1;
    let zeros = ((param_2.wrapping_mul(5) as u32) & 0x07ff_ffff).wrapping_shl(3);
    for _ in 0..zeros {
        *cursor = 0;
        cursor = cursor.add(1);
    }
    let mut element = param_1;
    while param_2 != 0 {
        if !element.is_null() {
            fn_298fae2d(element as *mut u8);
        }
        element = element.add(0x28);
        param_2 = param_2.wrapping_sub(1);
    }
}

/// `msofd:298faf1d` — azzera e inizializza elementi da 0x11c byte.
pub unsafe fn fn_298faf1d(param_1: *mut u32, mut param_2: i32) {
    let mut cursor = param_1;
    let zeros = (param_2.wrapping_mul(0x11c) as u32) >> 2;
    for _ in 0..zeros {
        *cursor = 0;
        cursor = cursor.add(1);
    }
    let mut element = param_1;
    while param_2 != 0 {
        if !element.is_null() {
            fn_298facc4(element as *mut u8);
        }
        element = element.add(0x47);
        param_2 = param_2.wrapping_sub(1);
    }
}

/// `msofd:298fb002` — azzera e inizializza elementi da 0x148 byte.
pub unsafe fn fn_298fb002(param_1: *mut u32, mut param_2: i32) {
    let mut cursor = param_1;
    let zeros = (param_2.wrapping_mul(0x148) as u32) >> 2;
    for _ in 0..zeros {
        *cursor = 0;
        cursor = cursor.add(1);
    }
    let mut element = param_1;
    while param_2 != 0 {
        if !element.is_null() {
            fn_298fae5c(element as *mut u8);
        }
        element = element.add(0x52);
        param_2 = param_2.wrapping_sub(1);
    }
}

/// `msofd:2990468d` — cerca la chiave a `+0x28` e restituisce lo slot
/// selezionato nella tabella a `+0x20`.
pub unsafe fn fn_2990468d(param_1: *const u8) -> *mut u8 {
    let table = rd32(param_1, 0x20) as usize;
    if table == 0 {
        return std::ptr::null_mut();
    }
    let key = rd32(param_1, 0x28) as i32;
    let base = rd32(param_1, 0x10) as usize;
    let mut cursor = base.wrapping_add(0x68);
    let mut index = 0i32;
    loop {
        if rd32(cursor as *const u8, 0) as i32 == key {
            break;
        }
        index = index.wrapping_add(1);
        cursor = cursor.wrapping_add(0xc);
        if index >= 0x1e {
            index = -1;
            break;
        }
    }
    if rd32(table as *const u8, 0) == 0 {
        return std::ptr::null_mut();
    }
    let selected = rd32(
        table as *const u8,
        (index.wrapping_add(3) as u32 as usize).wrapping_mul(4),
    ) as i32;
    if selected == -1 || selected == rd32(table as *const u8, 4) as i32 {
        return std::ptr::null_mut();
    }
    (table as *mut u8).offset(
        (selected.wrapping_mul(0x7f).wrapping_add(0x21) as isize).wrapping_mul(4),
    )
}

/// `msofd:298c5545` — inizializza otto uscite e copia quattro campi se
/// `+0x10` e' valorizzato.
pub unsafe fn fn_298c5545(
    this: *const u8,
    param_1: *mut u32,
    param_2: *mut u32,
    param_3: *mut u32,
    param_4: *mut u32,
    param_5: *mut u32,
    param_6: *mut u32,
    param_7: *mut u32,
    param_8: *mut u32,
) -> bool {
    *param_5 = 0xffff_ffff;
    *param_6 = 0;
    *param_7 = 0;
    *param_8 = 0;
    let empty = rd32(this, 0x10) == 0;
    if empty {
        *param_1 = 0xffff_ffff;
        *param_2 = 0;
        *param_3 = 0;
        *param_4 = 0;
    } else {
        *param_1 = rd32(this, 0x14);
        *param_2 = rd32(this, 0xc);
        *param_3 = rd32(this, 0x10);
        *param_4 = rd32(this, 0x18);
    }
    !empty
}

/// `msofd:2990666a` — sottrae due interi a 64 bit e segnala l'overflow.
pub unsafe fn fn_2990666a(this: *const u8, param_1: *mut u32, param_2: *const u8) {
    let this_kind = rd32(this, 8) as i32;
    let other_kind = rd32(param_2, 8) as i32;
    if this_kind == 2 || other_kind == 2 {
        *param_1 = 0;
        *(param_1.add(1)) = 0;
        *(param_1.add(2)) = 2;
    } else if this_kind == 1 || other_kind == 1 {
        *param_1 = 0;
        *(param_1.add(1)) = 0;
        *(param_1.add(2)) = 1;
    } else {
        let high = rd32(this, 4);
        let low = rd32(this, 0).wrapping_sub(rd32(param_2, 0));
        let mut result_high = high.wrapping_sub(rd32(param_2, 4));
        if rd32(this, 0) < low {
            result_high = result_high.wrapping_sub(1);
        }
        let overflow = if ((rd32(param_2, 4) ^ high) & 0x8000_0000) == 0
            || ((high ^ result_high) & 0x8000_0000) == 0
        {
            0
        } else {
            1
        };
        *param_1 = low;
        *(param_1.add(1)) = result_high;
        *(param_1.add(2)) = overflow;
    }
}

/// `msofd:299065de` — somma due interi a 64 bit e segnala l'overflow.
pub unsafe fn fn_299065de(this: *const u8, param_1: *mut u32, param_2: *const u8) -> *mut u32 {
    let this_kind = rd32(this, 8) as i32;
    let other_kind = rd32(param_2, 8) as i32;
    if this_kind == 2 || other_kind == 2 {
        *param_1 = 0;
        *(param_1.add(1)) = 0;
        *(param_1.add(2)) = 2;
    } else if this_kind == 1 || other_kind == 1 {
        *param_1 = 0;
        *(param_1.add(1)) = 0;
        *(param_1.add(2)) = 1;
    } else {
        let high = rd32(this, 4);
        let low = rd32(param_2, 0).wrapping_add(rd32(this, 0));
        let mut result_high = high.wrapping_add(rd32(param_2, 4));
        if low < rd32(this, 0) {
            result_high = result_high.wrapping_add(1);
        }
        let overflow = if ((high ^ rd32(param_2, 4)) & 0x8000_0000) == 0
            && ((high ^ result_high) & 0x8000_0000) != 0
        {
            1
        } else {
            0
        };
        *param_1 = low;
        *(param_1.add(1)) = result_high;
        *(param_1.add(2)) = overflow;
    }
    param_1
}

/// `msofd:298376b8` — mappa il codice sui due valori e sul flag di uscita.
pub unsafe fn fn_298376b8(
    param_1: i32,
    param_2: *mut u32,
    param_3: *mut u32,
    param_4: *mut u32,
) {
    if param_1 == -10 {
        *param_2 = 0xffff_ffff;
    } else if param_1 == -9 {
        *param_2 = 0;
    } else {
        if param_1 == -8 {
            *param_2 = 0;
            *param_3 = 0xf05b_fffe;
            *param_4 = 0x82;
            return;
        }
        if param_1 == -7 {
            *param_2 = 0;
            *param_3 = 0xf05b_fffe;
            *param_4 = 0x83;
            return;
        }
        if param_1 == -5 || param_1 == -4 {
            *param_2 = 1;
        } else {
            if param_1 != -3 {
                return;
            }
            *param_2 = 2;
        }
    }
    *param_3 = 0xf05b_fffe;
    if !param_4.is_null() {
        *param_4 = 0xffff_ffff;
    }
}

/// `msofd:29807ebf` — confronto lessicografico di due stringhe con lunghezza
/// a `+0x200`.
pub unsafe fn fn_29807ebf(this: *const u8, param_1: *const u8) -> bool {
    let this_len = rd32(this, 0x200);
    let param_len = rd32(param_1, 0x200);
    let count = this_len.min(param_len) as usize;
    for index in 0..count {
        let left = *this.add(index);
        let right = *param_1.add(index);
        if left != right {
            return left < right;
        }
    }
    this_len <= param_len
}

/// `msofd:298df5ce` — risolve lo slot con `*param_1` e copia otto dword.
pub unsafe fn fn_298df5ce(
    this: *const u8,
    param_1: *mut u32,
    param_2: *mut u32,
    param_3: *mut u32,
) {
    let mut item = *param_1 as usize;
    if item == 0xffff_ffff {
        let count = rd32(this, 4);
        let mut index = 0u32;
        if count != 0 {
            let base = rd32(this, 0) as usize;
            loop {
                let slot = base.wrapping_add((index as usize).wrapping_mul(4));
                item = rd32(slot as *const u8, 0) as usize;
                if item != 0 {
                    break;
                }
                index = index.wrapping_add(1);
                if index >= count {
                    break;
                }
            }
        }
    }
    let mut value = rd32(item as *const u8, 0) as i32;
    if value == 0 {
        let count = rd32(this, 4);
        let mut index = (rd32(item as *const u8, 4) as i32).wrapping_add(1) as u32;
        if index < count {
            let base = rd32(this, 0) as usize;
            loop {
                let slot = base.wrapping_add((index as usize).wrapping_mul(4));
                value = rd32(slot as *const u8, 0) as i32;
                if value != 0 {
                    break;
                }
                index = index.wrapping_add(1);
                if index >= count {
                    break;
                }
            }
        }
    }
    *param_1 = value as u32;
    *param_2 = rd32(item as *const u8, 8);
    let mut src = item.wrapping_add(0x10);
    for index in 0..8usize {
        *(param_3.add(index)) = rd32(src as *const u8, 0);
        src = src.wrapping_add(4);
    }
}

/// `msofd:2990a60f` — applica i flag di `param_1` alla dword in uscita.
pub unsafe fn fn_2990a60f(param_1: u32, param_2: *mut u32) {
    let mut value = *param_2;
    let mut bit = 1u32;
    loop {
        let selected = bit & param_1;
        match selected {
            0x10 => value |= 0x80,
            1 => value |= 1,
            2 => value |= 2,
            4 => value |= 4,
            8 => value |= 8,
            0x20 => value &= 0xffff_ff7f,
            0x40 => value |= 0x800,
            0x80 => value |= 0x4000,
            0x200 => value &= 0xfffd_ffff,
            _ => {}
        }
        bit = bit.wrapping_shl(1);
        if bit == 0 {
            break;
        }
    }
    *param_2 = value;
}

/// `msofd:2980bd4f` — doppia dereferenza del campo a `+0x68`.
pub unsafe fn fn_2980bd4f(param_1: *const u8) -> u32 {
    let inner = rd32(param_1, 0x68) as usize as *const u8;
    rd32(inner, 0)
}

/// `msofd:2981bce7` — vero se la short a `+0x10` vale `-0xd05`.
pub unsafe fn fn_2981bce7(param_1: *const u8) -> bool {
    let inner = rd32(param_1, 0x10) as usize as *const i16;
    inner.read_unaligned() == -0xd05
}

/// `msofd:298d1967` — mappa il codice sui tre valori fissi.
pub unsafe fn fn_298d1967(
    param_1: i32,
    param_2: *mut u32,
    param_3: *mut u32,
    param_4: *mut u32,
) {
    let (first, second, third) = match param_1 {
        3..=7 => (0xffff_f060, 0xf060_ffff, 0xf03c_fffe),
        8 => (0xffff_f04b, 0xf04b_ffeb, 0xf03c_fffc),
        9..=11 | 19 => (0xffff_f05b, 0xf05b_ffff, 0xf03c_fff3),
        12 => (0xffff_f05b, 0xf05b_ffff, 0xf03c_ffe7),
        13 => (0xffff_f05b, 0xf05b_ffff, 0xf03c_ffe6),
        14 | 15 => (0xffff_f044, 0xf044_ffff, 0xf03c_fff6),
        17 => (0xffff_f060, 0xf060_ffff, 0xf03c_fffe),
        24 => (0xffff_f032, 0xf032_ffff, 0xf03c_ffb1),
        _ => (0xffff_ffff, 0xffff_ffff, 0xffff_ffff),
    };
    *param_2 = first;
    *param_3 = second;
    *param_4 = third;
}

// ---------------------------------------------------------------------------
// Lotto 1B-49: getter double, accessori, copiatori, ricerche e shift diretti.
// ---------------------------------------------------------------------------

/// `msofd:298019cd` — dword a `+0xc18` dell'oggetto puntato da `+0x60`.
pub unsafe fn fn_298019cd(param_1: *const u8) -> u32 {
    let inner = rd32(param_1, 0x60) as usize as *const u8;
    rd32(inner, 0xc18)
}

/// `msofd:298073da` — predicato su `+0x64`, sul tipo `-0xfc4` e sui flag a
/// `+0x308`.
pub unsafe fn fn_298073da(param_1: *const u8) -> u32 {
    let owner = rd32(param_1, 0x64);
    if owner == 0 {
        return 0;
    }
    let inner = rd32(owner as usize as *const u8, 0x28) as usize as *const u8;
    if (rd32(inner, 0x10) as i32) == -0xfc4
        && (*param_1.add(0x308) as u32 & 3) != 0
    {
        1
    } else {
        0
    }
}

/// `msofd:29807408` — dword a `+0x20` dell'oggetto puntato da `+0x64`.
pub unsafe fn fn_29807408(param_1: *const u8) -> u32 {
    let inner = rd32(param_1, 0x64) as usize as *const u8;
    rd32(inner, 0x20)
}

/// `msofd:29807769` — predicato sui contatori e sui flag di conto.
pub unsafe fn fn_29807769(this: *const u8, param_1: u32) -> u32 {
    let inner = rd32(this, 0x64) as usize as *const u8;
    let base = rd32(inner, 0x28) as usize as *const u8;
    let count = rd32(base, 0x338) as i32;
    let field = rd32(base, 0x1b0) as i32;
    let account = rd32(this, 0xb8) as i32;
    let flags = rd32(this, 0x80) | param_1;
    if (count < 1 || field == -1) && account != -1 && flags != 1 {
        1
    } else {
        0
    }
}

/// `msofd:298097dc` — dword a `+0xc18` dell'oggetto puntato da `+0x80`.
pub unsafe fn fn_298097dc(param_1: *const u8) -> u32 {
    let inner = rd32(param_1, 0x80) as usize as *const u8;
    rd32(inner, 0xc18)
}

/// `msofd:2980b8c6` — vero se l'intero a `+0x10 + param_1 * 0x40` e' positivo.
pub unsafe fn fn_2980b8c6(this: *const u8, param_1: i32) -> bool {
    let table = rd32(this, 0xcc) as usize as *const u8;
    let offset = (param_1 as u32)
        .wrapping_mul(0x40)
        .wrapping_add(0x10) as usize;
    (rd32(table, offset) as i32) > 0
}

/// `msofd:2980bb30` — ricerca hash: indice `(param_1 >> 4) % +4`, chiave a
/// `+8` del nodo.
pub unsafe fn fn_2980bb30(
    this: *const u8,
    param_1: u32,
    param_2: *mut u32,
) -> *mut u32 {
    let index = (param_1 >> 4) % rd32(this, 4);
    *param_2 = index;
    let table = rd32(this, 0);
    let mut node = if table == 0 {
        0usize
    } else {
        rd32(
            table as usize as *const u8,
            (index as usize).wrapping_mul(4),
        ) as usize
    };
    while node != 0 {
        if rd32(node as *const u8, 8) == param_1 {
            return node as *mut u32;
        }
        node = rd32(node as *const u8, 0) as usize;
    }
    std::ptr::null_mut()
}

/// `msofd:2980bd94` — dword a `+0x18` dell'oggetto a `+0x68`, oppure 0.
pub unsafe fn fn_2980bd94(param_1: *const u8) -> u32 {
    let inner = rd32(param_1, 0x68);
    if inner == 0 {
        0
    } else {
        rd32(inner as usize as *const u8, 0x18)
    }
}

/// `msofd:29813b0b` — sposta gli elementi di 4 byte dopo `param_1 + param_2`
/// su `param_1`.
pub unsafe fn fn_29813b0b(this: *mut u8, param_1: i32, param_2: i32) {
    let count = rd32(this, 4) as i32;
    let mut remaining = count.wrapping_sub(param_1).wrapping_sub(param_2);
    if remaining != 0 {
        let base = rd32(this, 0) as usize;
        let mut src = base.wrapping_add(
            (param_1.wrapping_add(param_2) as u32 as usize).wrapping_mul(4),
        ) as *mut u32;
        let mut dst = base.wrapping_add(
            (param_1 as u32 as usize).wrapping_mul(4),
        ) as *mut u32;
        while remaining != 0 {
            dst.write_unaligned(src.read_unaligned());
            src = src.add(1);
            dst = dst.add(1);
            remaining = remaining.wrapping_sub(1);
        }
    }
    wr32(this, 4, count.wrapping_sub(param_2) as u32);
}

/// `msofd:2981412d` — variante di `29813b0b` con lo stesso spostamento.
pub unsafe fn fn_2981412d(this: *mut u8, param_1: i32, param_2: i32) {
    let count = rd32(this, 4) as i32;
    let mut remaining = count.wrapping_sub(param_1).wrapping_sub(param_2);
    if remaining != 0 {
        let base = rd32(this, 0) as usize;
        let mut src = base.wrapping_add(
            (param_1.wrapping_add(param_2) as u32 as usize).wrapping_mul(4),
        ) as *mut u32;
        let mut dst = base.wrapping_add(
            (param_1 as u32 as usize).wrapping_mul(4),
        ) as *mut u32;
        while remaining != 0 {
            dst.write_unaligned(src.read_unaligned());
            src = src.add(1);
            dst = dst.add(1);
            remaining = remaining.wrapping_sub(1);
        }
    }
    wr32(this, 4, count.wrapping_sub(param_2) as u32);
}

/// `msofd:298146d4` — variante di `29813b0b` con lo stesso spostamento.
pub unsafe fn fn_298146d4(this: *mut u8, param_1: i32, param_2: i32) {
    let count = rd32(this, 4) as i32;
    let mut remaining = count.wrapping_sub(param_1).wrapping_sub(param_2);
    if remaining != 0 {
        let base = rd32(this, 0) as usize;
        let mut src = base.wrapping_add(
            (param_1.wrapping_add(param_2) as u32 as usize).wrapping_mul(4),
        ) as *mut u32;
        let mut dst = base.wrapping_add(
            (param_1 as u32 as usize).wrapping_mul(4),
        ) as *mut u32;
        while remaining != 0 {
            dst.write_unaligned(src.read_unaligned());
            src = src.add(1);
            dst = dst.add(1);
            remaining = remaining.wrapping_sub(1);
        }
    }
    wr32(this, 4, count.wrapping_sub(param_2) as u32);
}

/// `msofd:29814ba1` — ricerca hash: indice `(param_1 >> 4) % +4`, chiave a
/// `+8` del nodo.
pub unsafe fn fn_29814ba1(
    this: *const u8,
    param_1: u32,
    param_2: *mut u32,
) -> *mut u32 {
    let index = (param_1 >> 4) % rd32(this, 4);
    *param_2 = index;
    let table = rd32(this, 0);
    let mut node = if table == 0 {
        0usize
    } else {
        rd32(
            table as usize as *const u8,
            (index as usize).wrapping_mul(4),
        ) as usize
    };
    while node != 0 {
        if rd32(node as *const u8, 8) == param_1 {
            return node as *mut u32;
        }
        node = rd32(node as *const u8, 0) as usize;
    }
    std::ptr::null_mut()
}

/// `msofd:2981bd0a` — legge la word puntata da `+0x10` e avanza il cursore di
/// 2 byte.
pub unsafe fn fn_2981bd0a(param_1: *mut u8) -> u16 {
    let cursor = rd32(param_1, 0x10) as usize;
    let value = (cursor as *const u16).read_unaligned();
    wr32(param_1, 0x10, cursor.wrapping_add(2) as u32);
    value
}

/// `msofd:298225fb` — aggiunge `0x02000000` ai flag se i campi a `+0x80` o
/// `+0xa0` sono valorizzati.
pub unsafe fn fn_298225fb(this: *const u8, param_1: *mut u32) -> u32 {
    let first = rd32(this, 0xcc) as usize as *const u8;
    let inner = rd32(first, 0x14) as usize as *const u8;
    let mut extra = 0u32;
    if rd32(inner, 0x80) != 0 || rd32(inner, 0xa0) != 0 {
        extra = 0x0200_0000;
    }
    *param_1 |= extra;
    0
}

/// `msofd:29840d08` — vero per i tipi 2..6 a due dereferenze.
pub unsafe fn fn_29840d08(param_1: *const u8) -> u32 {
    let first = rd32(param_1, 8) as usize as *const u8;
    let second = rd32(first, 0x6c) as usize as *const u8;
    let field = rd32(second, 0x6c) as i32;
    if (2..=6).contains(&field) {
        1
    } else {
        0
    }
}

/// `msofd:298d9bff` — ricerca hash: indice `(param_1 >> 4) % +4`, chiave a
/// `+8` del nodo.
pub unsafe fn fn_298d9bff(
    this: *const u8,
    param_1: u32,
    param_2: *mut u32,
) -> *mut u32 {
    let index = (param_1 >> 4) % rd32(this, 4);
    *param_2 = index;
    let table = rd32(this, 0);
    let mut node = if table == 0 {
        0usize
    } else {
        rd32(
            table as usize as *const u8,
            (index as usize).wrapping_mul(4),
        ) as usize
    };
    while node != 0 {
        if rd32(node as *const u8, 8) == param_1 {
            return node as *mut u32;
        }
        node = rd32(node as *const u8, 0) as usize;
    }
    std::ptr::null_mut()
}

/// `msofd:298df413` — copia tre dword, tre qword e la dword finale.
pub unsafe fn fn_298df413(this: *mut u8, param_1: *const u8) {
    wr32(this, 8, rd32(param_1, 8));
    wr32(this, 0xc, rd32(param_1, 0xc));
    wr32(this, 0x10, rd32(param_1, 0x10));
    (this.add(0x18) as *mut u64)
        .write_unaligned((param_1.add(0x18) as *const u64).read_unaligned());
    (this.add(0x20) as *mut u64)
        .write_unaligned((param_1.add(0x20) as *const u64).read_unaligned());
    (this.add(0x28) as *mut u64)
        .write_unaligned((param_1.add(0x28) as *const u64).read_unaligned());
    wr32(this, 0x30, rd32(param_1, 0x30));
}

/// `msofd:298df8ff` — ricerca hash con chiave letta da `param_1`.
pub unsafe fn fn_298df8ff(
    this: *const u8,
    param_1: *const u32,
    param_2: *mut u32,
) -> *mut u32 {
    let index = (param_1.read_unaligned() >> 4) % rd32(this, 4);
    *param_2 = index;
    let table = rd32(this, 0);
    let mut node = if table == 0 {
        0usize
    } else {
        rd32(
            table as usize as *const u8,
            (index as usize).wrapping_mul(4),
        ) as usize
    };
    while node != 0 {
        if rd32(node as *const u8, 8) == param_1.read_unaligned() {
            return node as *mut u32;
        }
        node = rd32(node as *const u8, 0) as usize;
    }
    std::ptr::null_mut()
}

/// `msofd:298e824e` — sposta elementi di 8 byte; la coda byte e' sempre vuota.
pub unsafe fn fn_298e824e(this: *mut u8, param_1: i32, param_2: i32) {
    let count = rd32(this, 4) as i32;
    let remaining = count.wrapping_sub(param_1).wrapping_sub(param_2);
    if remaining != 0 {
        let base = rd32(this, 0) as usize;
        let mut src = base.wrapping_add(
            (param_1.wrapping_add(param_2) as u32 as usize).wrapping_mul(8),
        ) as *mut u32;
        let mut dst = base.wrapping_add(
            (param_1 as u32 as usize).wrapping_mul(8),
        ) as *mut u32;
        let mut words = ((remaining as u32) & 0x1fff_ffff) << 1;
        while words != 0 {
            dst.write_unaligned(src.read_unaligned());
            src = src.add(1);
            dst = dst.add(1);
            words -= 1;
        }
    }
    wr32(this, 4, count.wrapping_sub(param_2) as u32);
}

/// `msofd:298fa620` — sposta elementi di 0x11c byte; la coda byte e' sempre
/// vuota.
pub unsafe fn fn_298fa620(this: *mut u8, param_1: i32, param_2: i32) {
    let count = rd32(this, 4) as i32;
    let remaining = count.wrapping_sub(param_1).wrapping_sub(param_2);
    if remaining != 0 {
        let base = rd32(this, 0) as usize;
        let mut src = base.wrapping_add(
            (param_1.wrapping_add(param_2) as u32 as usize).wrapping_mul(0x11c),
        ) as *mut u32;
        let mut dst = base.wrapping_add(
            (param_1 as u32 as usize).wrapping_mul(0x11c),
        ) as *mut u32;
        let mut words = (remaining.wrapping_mul(0x11c) as u32) >> 2;
        while words != 0 {
            dst.write_unaligned(src.read_unaligned());
            src = src.add(1);
            dst = dst.add(1);
            words -= 1;
        }
    }
    wr32(this, 4, count.wrapping_sub(param_2) as u32);
}

/// `msofd:298fa66b` — sposta elementi di 0x82 byte e la coda residua.
pub unsafe fn fn_298fa66b(this: *mut u8, param_1: i32, param_2: i32) {
    let count = rd32(this, 4) as i32;
    let remaining = count.wrapping_sub(param_1).wrapping_sub(param_2);
    if remaining != 0 {
        let base = rd32(this, 0) as usize;
        let mut src = base.wrapping_add(
            (param_1.wrapping_add(param_2) as u32 as usize).wrapping_mul(0x82),
        ) as *mut u32;
        let mut dst = base.wrapping_add(
            (param_1 as u32 as usize).wrapping_mul(0x82),
        ) as *mut u32;
        let bytes = remaining.wrapping_mul(0x82) as u32;
        let mut words = bytes >> 2;
        while words != 0 {
            dst.write_unaligned(src.read_unaligned());
            src = src.add(1);
            dst = dst.add(1);
            words -= 1;
        }
        let mut tail = bytes & 3;
        let mut src_bytes = src as *mut u8;
        let mut dst_bytes = dst as *mut u8;
        while tail != 0 {
            *dst_bytes = *src_bytes;
            src_bytes = src_bytes.add(1);
            dst_bytes = dst_bytes.add(1);
            tail -= 1;
        }
    }
    wr32(this, 4, count.wrapping_sub(param_2) as u32);
}

/// `msofd:299042a0` — inizializza la tabella puntata da `+0x20`.
pub unsafe fn fn_299042a0(param_1: *const u8) {
    let base = rd32(param_1, 0x20);
    if base == 0 {
        return;
    }
    let base = base as usize as *mut u8;
    wr32(base, 0, 0);
    wr32(base, 8, 0);
    wr32(base, 4, 0);
    let mut offset = 0xc;
    loop {
        wr32(base, offset, 0xffff_ffff);
        offset = offset.wrapping_add(4);
        if offset >= 0x84 {
            break;
        }
    }
    let mut offset = 0usize;
    loop {
        let next = offset.wrapping_add(0x1fc);
        wr32(base, offset.wrapping_add(0x90), 0);
        wr32(base, offset.wrapping_add(0x8c), 0xffff_ffff);
        offset = next;
        if next >= 0x3e030 {
            break;
        }
    }
}

/// `msofd:29904925` — copia cinque dword da `+4` a `+0x14`.
pub unsafe fn fn_29904925(this: *mut u8, param_1: *const u8) {
    wr32(this, 4, rd32(param_1, 4));
    wr32(this, 8, rd32(param_1, 8));
    wr32(this, 0xc, rd32(param_1, 0xc));
    wr32(this, 0x10, rd32(param_1, 0x10));
    wr32(this, 0x14, rd32(param_1, 0x14));
}

/// `msofd:29906e74` — double puntato da `param_1`.
pub unsafe fn fn_29906e74(param_1: *const u8) -> f64 {
    rdf64(param_1, 0)
}

/// `msofd:2990d7b1` — cerca `param_1` in un array di elementi da 0x1c byte.
pub unsafe fn fn_2990d7b1(this: *const u8, param_1: i32) -> i32 {
    let table = rd32(this, 0xc) as usize as *const u8;
    let count = rd32(table, 8) as i32;
    let base = rd32(this, 0x14) as usize;
    let end = base.wrapping_add(count.wrapping_mul(0x1c) as u32 as usize);
    let mut cursor = base;
    loop {
        if cursor >= end {
            return -1;
        }
        if (cursor as *const i32).read_unaligned() == param_1 {
            break;
        }
        cursor = cursor.wrapping_add(0x1c);
    }
    (cursor.wrapping_sub(base) / 0x1c) as i32
}

/// `msofd:299111ec` — scrive `param_1` a `+0x67c` dell'oggetto a due
/// dereferenze.
pub unsafe fn fn_299111ec(this: *const u8, param_1: u32) {
    let first = rd32(this, 0) as usize as *const u8;
    let second = rd32(first, 0x4c) as usize as *mut u8;
    wr32(second, 0x67c, param_1);
}

/// `msofd:2992226a` — double a `+0xd8`.
pub unsafe fn fn_2992226a(param_1: *const u8) -> f64 {
    rdf64(param_1, 0xd8)
}

/// `msofd:29922271` — double a `+0xe0`.
pub unsafe fn fn_29922271(param_1: *const u8) -> f64 {
    rdf64(param_1, 0xe0)
}

/// `msofd:299222ad` — copia i campi 64/32 bit dell'oggetto sorgente.
pub unsafe fn fn_299222ad(this: *mut u8, param_1: *const u8) {
    (this as *mut u64)
        .write_unaligned((param_1 as *const u64).read_unaligned());
    wr32(this, 8, rd32(param_1, 8));
    wr32(this, 0xc, rd32(param_1, 0xc));
    (this.add(0x10) as *mut u64)
        .write_unaligned((param_1.add(0x10) as *const u64).read_unaligned());
    wr32(this, 0x18, rd32(param_1, 0x18));
    (this.add(0x20) as *mut u64)
        .write_unaligned((param_1.add(0x20) as *const u64).read_unaligned());
    (this.add(0x28) as *mut u64)
        .write_unaligned((param_1.add(0x28) as *const u64).read_unaligned());
    wr32(this, 0x30, rd32(param_1, 0x30));
    wr32(this, 0x34, rd32(param_1, 0x34));
    wr32(this, 0x38, rd32(param_1, 0x38));
    wr32(this, 0x40, rd32(param_1, 0x40));
    wr32(this, 0x44, rd32(param_1, 0x44));
    wr32(this, 0x48, rd32(param_1, 0x48));
}

/// `msofd:299223d7` — copia i campi dell'oggetto sorgente, inclusi due blocchi
/// a 64 bit.
pub unsafe fn fn_299223d7(this: *mut u8, param_1: *const u32) {
    wr32(this, 0, param_1.read_unaligned());
    wr32(this, 4, param_1.add(1).read_unaligned());
    (this.add(8) as *mut u64)
        .write_unaligned((param_1.add(2) as *const u64).read_unaligned());
    wr32(this, 0x10, param_1.add(4).read_unaligned());
    wr32(this, 0x18, param_1.add(6).read_unaligned());
    wr32(this, 0x1c, param_1.add(7).read_unaligned());
    wr32(this, 0x20, param_1.add(8).read_unaligned());
    (this.add(0x28) as *mut u64)
        .write_unaligned((param_1.add(10) as *const u64).read_unaligned());
}

// ---------------------------------------------------------------------------
// Lotto 1B-50: wrapper interni, accessori con array locali, copiatori e
// ricerche dirette.
// ---------------------------------------------------------------------------

/// `msofd:29801b4d` — chiama `2990bbc6` sull'oggetto a due dereferenze.
pub unsafe fn fn_29801b4d(param_1: *const u8) -> u32 {
    let inner = rd32(param_1, 0x64) as usize as *const u8;
    let value = rd32(inner, 0x28);
    fn_2990bbc6(value as usize as *const u8)
}

/// `msofd:29801b58` — chiama `2990bb92` sull'oggetto a due dereferenze.
pub unsafe fn fn_29801b58(param_1: *const u8) -> u32 {
    let inner = rd32(param_1, 0x64) as usize as *const u8;
    let value = rd32(inner, 0x28);
    fn_2990bb92(value as usize as *const u8)
}

/// `msofd:29808142` — scambia la dword a `+0x10` e copia l'array di 0x81
/// dword tramite un buffer locale.
pub unsafe fn fn_29808142(this: *mut u8, param_1: *mut u8) {
    let mut left = rd32(this, 0x10);
    let mut right = rd32(param_1, 0x10);
    left ^= right;
    right ^= left;
    left ^= right;
    wr32(this, 0x10, left);
    wr32(param_1, 0x10, right);

    let mut local = [0u32; 0x81];
    for index in 0..0x81usize {
        local[index] = rd32(param_1, 0x14 + index * 4);
    }
    for index in 0..0x81usize {
        wr32(param_1, 0x14 + index * 4, rd32(this, 0x14 + index * 4));
    }
    for index in 0..0x81usize {
        wr32(this, 0x14 + index * 4, local[index]);
    }
    fn_298081fe(this.add(8), param_1.add(8));
    fn_298081b5(this.add(0x218), param_1.add(0x218));
}

/// `msofd:29808344` — copia tre dword, 0x81 dword e i campi finali.
pub unsafe fn fn_29808344(this: *mut u8, param_1: *const u8) -> i32 {
    wr32(this, 8, rd32(param_1, 8));
    wr32(this, 0xc, rd32(param_1, 0xc));
    wr32(this, 0x10, rd32(param_1, 0x10));
    for index in 0..0x81usize {
        let offset = 0x14 + index * 4;
        wr32(this, offset, rd32(param_1, offset));
    }
    fn_29906468(this.add(0x218), param_1.add(0x218));
    wr32(this, 0x228, rd32(param_1, 0x228));
    this as usize as u32 as i32
}

/// `msofd:29809222` — ripete `29807e26` per `param_2` elementi.
pub unsafe fn fn_29809222(_param_1: u32, mut param_2: i32) {
    while param_2 != 0 {
        fn_29807e26();
        param_2 = param_2.wrapping_sub(1);
    }
}

/// `msofd:298092d2` — ripete `298092f4` per `param_2` elementi.
pub unsafe fn fn_298092d2(_param_1: u32, mut param_2: i32) {
    while param_2 != 0 {
        fn_298092f4();
        param_2 = param_2.wrapping_sub(1);
    }
}

/// `msofd:2980bdc5` — scrive il codice a `+0x6c` e aggiorna lo stato.
pub unsafe fn fn_2980bdc5(this: *mut u8, param_1: u32, param_2: u32) {
    wr32(this, 0x6c, param_1);
    let owner = rd32(this, 0x68) as usize as *mut u8;
    wr32(owner, 0x14, param_1);
    let status = fn_298163ea(owner, param_2) as i32;
    if status >= 0 {
        wr32(this, 0x60, 1);
    }
}

/// `msofd:2980df25` — rimuove un elemento dalla lista e azzera i riferimenti.
pub unsafe fn fn_2980df25(this: *mut u8, param_1: i32, param_2: i32) {
    let count = rd32(this, 0x98) as i32;
    if count > 0 {
        let base = rd32(this, 0x94) as usize;
        let mut index = 0i32;
        loop {
            let value = (base
                .wrapping_add((index as usize).wrapping_mul(4))
                as *const i32)
                .read_unaligned();
            if value == param_1 {
                break;
            }
            index = index.wrapping_add(1);
            if index >= count {
                break;
            }
        }
        if index < count {
            fn_298146d4(this.add(0x94), index, 1);
        }
    }

    if param_2 != 0 {
        let count_2 = rd32(this, 0x1dc) as i32;
        if count_2 > 0 {
            let base = rd32(this, 0x1d8) as usize;
            let mut index = 0i32;
            loop {
                let offset = (index as usize).wrapping_mul(0x28);
                let slot = base.wrapping_add(offset).wrapping_add(8);
                if (slot as *const i32).read_unaligned() == param_2 {
                    (slot as *mut u32).write_unaligned(0);
                }
                index = index.wrapping_add(1);
                if index >= count_2 {
                    break;
                }
            }
        }
    }
}

/// `msofd:2980df97` — cerca `param_1` e rimuove l'elemento trovato.
pub unsafe fn fn_2980df97(this: *mut u8, param_1: i32) {
    let count = rd32(this, 0xa8) as i32;
    if count > 0 {
        let base = rd32(this, 0xa4) as usize;
        let mut index = 0i32;
        loop {
            let value = (base
                .wrapping_add((index as usize).wrapping_mul(4))
                as *const i32)
                .read_unaligned();
            if value == param_1 {
                break;
            }
            index = index.wrapping_add(1);
            if index >= count {
                break;
            }
        }
        if index < count {
            fn_2981412d(this.add(0xa4), index, 1);
        }
    }
}

/// `msofd:29811d68` — legge il campo `+0xc` tramite un array locale.
pub unsafe fn fn_29811d68(this: *const u8, param_1: i32) -> u32 {
    let mut local = [0u32; 8];
    let item = fn_29809091(this.add(0x18), local.as_mut_ptr(), param_1);
    let value = item.add(3).read_unaligned();
    fn_298fc46c();
    value
}

/// `msofd:29811e96` — copia due campi tramite un array locale.
pub unsafe fn fn_29811e96(this: *const u8, param_1: i32, param_2: *mut u32) {
    if param_1 < rd32(this, 0x1c) as i32 {
        let mut local = [0u32; 8];
        let item = fn_29809091(this.add(0x18), local.as_mut_ptr(), param_1);
        *param_2 = item.add(5).read_unaligned();
        param_2.add(1).write_unaligned(item.add(6).read_unaligned());
        fn_298fc46c();
    }
}

/// `msofd:298136cb` — cerca `param_1` e rimuove l'elemento trovato.
pub unsafe fn fn_298136cb(this: *mut u8, param_1: i32) {
    let count = rd32(this, 0x224) as i32;
    if count > 0 {
        let base = rd32(this, 0x220) as usize;
        let mut index = 0i32;
        loop {
            let value = (base
                .wrapping_add((index as usize).wrapping_mul(4))
                as *const i32)
                .read_unaligned();
            if value == param_1 {
                break;
            }
            index = index.wrapping_add(1);
            if index >= count {
                break;
            }
        }
        if index < count {
            fn_29813b0b(this.add(0x220), index, 1);
        }
    }
}

/// `msofd:29813788` — copia `param_1` nella struttura a `+0x9c` e lo
/// restituisce.
pub unsafe fn fn_29813788(this: *const u8, param_1: *mut u8) -> *mut u8 {
    fn_298fc456(param_1, this.add(0x9c), rd32(this, 0x98) as i32);
    param_1
}

/// `msofd:29813977` — scambia sei dword e copia il blocco a `+0x14`.
pub unsafe fn fn_29813977(this: *mut u8, param_1: *mut u32) {
    let mut left = rd32(this, 8);
    let mut right = param_1.add(2).read_unaligned();
    left ^= right;
    right ^= left;
    left ^= right;
    wr32(this, 8, left);
    param_1.add(2).write_unaligned(right);

    let mut left = rd32(this, 0);
    let mut right = param_1.read_unaligned();
    left ^= right;
    right ^= left;
    left ^= right;
    wr32(this, 0, left);
    param_1.write_unaligned(right);

    let mut left = rd32(this, 4);
    let mut right = param_1.add(1).read_unaligned();
    left ^= right;
    right ^= left;
    left ^= right;
    wr32(this, 4, left);
    param_1.add(1).write_unaligned(right);

    let mut left = rd32(this, 0xc);
    let mut right = param_1.add(3).read_unaligned();
    left ^= right;
    right ^= left;
    left ^= right;
    wr32(this, 0xc, left);
    param_1.add(3).write_unaligned(right);

    let mut left = rd32(this, 0x10);
    let mut right = param_1.add(4).read_unaligned();
    left ^= right;
    right ^= left;
    left ^= right;
    wr32(this, 0x10, left);
    param_1.add(4).write_unaligned(right);

    let mut left = rd32(this, 0x1c);
    let mut right = param_1.add(7).read_unaligned();
    left ^= right;
    right ^= left;
    left ^= right;
    wr32(this, 0x1c, left);
    param_1.add(7).write_unaligned(right);

    fn_298081fe(this.add(0x14), param_1.add(5) as *mut u8);
}

/// `msofd:2981bd17` — legge una word e la restituisce come intero.
pub unsafe fn fn_2981bd17(param_1: *mut u8) -> i32 {
    fn_2981bd0a(param_1) as i16 as i32
}

/// `msofd:2984279c` — ripete `29808bab` per `param_2` elementi.
pub unsafe fn fn_2984279c(_param_1: u32, mut param_2: i32) {
    while param_2 != 0 {
        fn_29808bab();
        param_2 = param_2.wrapping_sub(1);
    }
}

/// `msofd:2986bbd3` — legge il primo campo tramite un array locale.
pub unsafe fn fn_2986bbd3(this: *const u8, param_1: i32) -> u32 {
    let mut local = [0u32; 8];
    let item = fn_29809091(this.add(0x18), local.as_mut_ptr(), param_1);
    let value = item.read_unaligned();
    fn_298fc46c();
    value
}

/// `msofd:2986bbfa` — legge il campo `+4` tramite un array locale.
pub unsafe fn fn_2986bbfa(this: *const u8, param_1: i32) -> u32 {
    let mut local = [0u32; 8];
    let item = fn_29809091(this.add(0x18), local.as_mut_ptr(), param_1);
    let value = item.add(1).read_unaligned();
    fn_298fc46c();
    value
}

/// `msofd:298775c5` — ripete `2980885d` per `param_2` elementi.
pub unsafe fn fn_298775c5(_param_1: u32, mut param_2: i32) {
    while param_2 != 0 {
        fn_2980885d();
        param_2 = param_2.wrapping_sub(1);
    }
}

/// `msofd:298d2d16` — copia gli ultimi campi dell'oggetto.
pub unsafe fn fn_298d2d16(this: *mut u8, param_1: *const u8) {
    fn_29906468(this.add(0x2e8), param_1.add(0x2e8));
    fn_29906468(this.add(0x2f8), param_1.add(0x2f8));
    wr32(this, 0x308, rd32(param_1, 0x308));
    wr32(this, 0x30c, rd32(param_1, 0x30c));
    wr32(this, 0x310, rd32(param_1, 0x310));
}

/// `msofd:298d8a94` — predicato basato su `298073da` e sul campo `+0x14`.
pub unsafe fn fn_298d8a94(param_1: *const u8) -> u32 {
    let inner = rd32(param_1, 8) as usize as *const u8;
    let value = fn_298073da(inner);
    if value != 0 && (rd32(param_1, 0x14) as i32) != -1 {
        0
    } else {
        1
    }
}

/// `msofd:298d9c6d` — ripete `29808d82` per `param_2` elementi.
pub unsafe fn fn_298d9c6d(_param_1: u32, mut param_2: i32) {
    while param_2 != 0 {
        fn_29808d82();
        param_2 = param_2.wrapping_sub(1);
    }
}

/// `msofd:298d9d44` — ripete `29808c97` per `param_2` elementi.
pub unsafe fn fn_298d9d44(_param_1: u32, mut param_2: i32) {
    while param_2 != 0 {
        fn_29808c97();
        param_2 = param_2.wrapping_sub(1);
    }
}

/// `msofd:298d9dde` — ripete `29808a61` per `param_2` elementi.
pub unsafe fn fn_298d9dde(_param_1: u32, mut param_2: i32) {
    while param_2 != 0 {
        fn_29808a61();
        param_2 = param_2.wrapping_sub(1);
    }
}

/// `msofd:298e8496` — sposta elementi di 0x10 byte dopo averli azzerati.
pub unsafe fn fn_298e8496(this: *mut u8, param_1: i32, param_2: i32) {
    let count = rd32(this, 4) as i32;
    let remaining = count.wrapping_sub(param_1).wrapping_sub(param_2) as u32;
    let base = rd32(this, 0) as usize;
    let first = base.wrapping_add(
        (param_1 as u32 as usize).wrapping_mul(0x10),
    );
    fn_298e854f(first as *mut u8, param_2);
    if remaining != 0 {
        let mut src = base.wrapping_add(
            (param_1.wrapping_add(param_2) as u32 as usize).wrapping_mul(0x10),
        ) as *mut u32;
        let mut dst = first as *mut u32;
        let mut words = (remaining & 0x0fff_ffff) << 2;
        while words != 0 {
            dst.write_unaligned(src.read_unaligned());
            src = src.add(1);
            dst = dst.add(1);
            words -= 1;
        }
    }
    wr32(this, 4, count.wrapping_sub(param_2) as u32);
}

/// `msofd:299048ec` — copia cinque dword e quindici blocchi da otto dword.
pub unsafe fn fn_299048ec(this: *mut u8, param_1: *const u8) -> *mut u8 {
    fn_29904925(this, param_1);
    wr32(this, 0x18, rd32(param_1, 0x18));
    for block in 0..0x0fusize {
        for word in 0..8usize {
            let offset = 0x1c + block * 0x20 + word * 4;
            wr32(this, offset, rd32(param_1, offset));
        }
    }
    this
}

/// `msofd:29922302` — copia i campi 64/32 bit dell'oggetto sorgente.
pub unsafe fn fn_29922302(this: *mut u8, param_1: *const u8) -> *mut u8 {
    (this as *mut u64)
        .write_unaligned((param_1 as *const u64).read_unaligned());
    wr32(this, 8, rd32(param_1, 8));
    wr32(this, 0xc, rd32(param_1, 0xc));
    (this.add(0x10) as *mut u64)
        .write_unaligned((param_1.add(0x10) as *const u64).read_unaligned());
    wr32(this, 0x18, rd32(param_1, 0x18));
    (this.add(0x20) as *mut u64)
        .write_unaligned((param_1.add(0x20) as *const u64).read_unaligned());
    (this.add(0x28) as *mut u64)
        .write_unaligned((param_1.add(0x28) as *const u64).read_unaligned());
    fn_29906468(this.add(0x30), param_1.add(0x30));
    wr32(this, 0x40, rd32(param_1, 0x40));
    wr32(this, 0x44, rd32(param_1, 0x44));
    wr32(this, 0x48, rd32(param_1, 0x48));
    this
}

/// `msofd:29922a18` — copia i campi e i cinque blocchi gestiti da
/// `29906468`.
pub unsafe fn fn_29922a18(this: *mut u8, param_1: *const u8) -> i32 {
    wr32(this, 8, rd32(param_1, 8));
    for offset in [0x10usize, 0x18, 0x20, 0x28] {
        (this.add(offset) as *mut u64)
            .write_unaligned((param_1.add(offset) as *const u64).read_unaligned());
    }
    wr32(this, 0x30, rd32(param_1, 0x30));
    for offset in [0x38usize, 0x48, 0x58, 0x68, 0x78] {
        fn_29906468(this.add(offset), param_1.add(offset));
    }
    for offset in [0x88usize, 0x90] {
        (this.add(offset) as *mut u64)
            .write_unaligned((param_1.add(offset) as *const u64).read_unaligned());
    }
    fn_29906468(this.add(0x98), param_1.add(0x98));
    fn_29906468(this.add(0xa8), param_1.add(0xa8));
    this as usize as u32 as i32
}

/// `msofd:29922ac3` — copia i campi e il blocco gestito da `29906468`.
pub unsafe fn fn_29922ac3(this: *mut u8, param_1: *const u8) -> *mut u8 {
    wr32(this, 0, rd32(param_1, 0));
    wr32(this, 4, rd32(param_1, 4));
    (this.add(8) as *mut u64)
        .write_unaligned((param_1.add(8) as *const u64).read_unaligned());
    wr32(this, 0x10, rd32(param_1, 0x10));
    fn_29906468(this.add(0x18), param_1.add(0x18));
    (this.add(0x28) as *mut u64)
        .write_unaligned((param_1.add(0x28) as *const u64).read_unaligned());
    this
}

/// `msofd:2992260a` — copia l'elemento `param_2` e restituisce `param_1`.
pub unsafe fn fn_2992260a(this: *const u8, param_1: *mut u8, param_2: i32) -> *mut u8 {
    let base = rd32(this, 0) as usize;
    let source = base.wrapping_add(
        (param_2 as u32 as usize).wrapping_mul(0x50),
    );
    fn_299222ad(param_1, source as *const u8);
    param_1
}

// ---------------------------------------------------------------------------
// Lotto 1B-51: accessori, copiatori con spostamento, stringhe e conversioni.
// ---------------------------------------------------------------------------

/// `msofd:2980762e` — aggiorna lo stato e l'uscita del puntatore short.
pub unsafe fn fn_2980762e(this: *mut u8, param_1: *mut i16) -> i32 {
    let mut result;
    if rd32(this, 0x90) == 1 || rd32(this, 0x80) != 0 {
        result = fn_29801b4d(this as *const u8) as i32;
        if result == 0 {
            if rd32(this, 0x80) != 0 {
                wr32(this, 0x8c, 0xffff_ffff);
            }
            *param_1 = 1;
        } else if result == 1 {
            if rd32(this, 0x80) != 0 && (rd32(this, 0x8c) as i32) < 1 {
                wr32(this, 0x8c, 1);
            }
            result = 0;
            *param_1 = 0;
        }
    } else {
        *param_1 = ((rd32(this, 0x8c) as i32) != -1) as i16 - 1;
        result = 0;
    }
    result
}

/// `msofd:29808818` — copia il corpo e i campi finali dell'oggetto.
pub unsafe fn fn_29808818(this: *mut u8, param_1: *const u8) -> *mut u8 {
    fn_29808344(this, param_1);
    (this.add(0x230) as *mut u64)
        .write_unaligned((param_1.add(0x230) as *const u64).read_unaligned());
    (this.add(0x238) as *mut u64)
        .write_unaligned((param_1.add(0x238) as *const u64).read_unaligned());
    wr32(this, 0x240, rd32(param_1, 0x240));
    wr32(this, 0x244, rd32(param_1, 0x244));
    this
}

/// `msofd:29808a1c` — copia il corpo e i campi finali dell'oggetto.
pub unsafe fn fn_29808a1c(this: *mut u8, param_1: *const u8) -> *mut u8 {
    fn_29808344(this, param_1);
    (this.add(0x230) as *mut u64)
        .write_unaligned((param_1.add(0x230) as *const u64).read_unaligned());
    (this.add(0x238) as *mut u64)
        .write_unaligned((param_1.add(0x238) as *const u64).read_unaligned());
    wr32(this, 0x240, rd32(param_1, 0x240));
    wr32(this, 0x244, rd32(param_1, 0x244));
    this
}

/// `msofd:29809010` — elimina `param_2` elementi da `param_1` e compatta.
pub unsafe fn fn_29809010(this: *mut u8, param_1: i32, param_2: i32) {
    let count = rd32(this, 4) as i32;
    let remaining = count.wrapping_sub(param_1).wrapping_sub(param_2);
    let base = rd32(this, 0) as usize;
    fn_29809222(
        (base.wrapping_add((param_1 as u32 as usize).wrapping_mul(0x230))) as u32,
        param_2,
    );
    if remaining > 0 {
        let src = base.wrapping_add(
            (param_1.wrapping_add(param_2) as u32 as usize).wrapping_mul(0x230),
        );
        let dst = base.wrapping_add((param_1 as u32 as usize).wrapping_mul(0x230));
        std::ptr::copy(src as *const u8, dst as *mut u8, remaining as usize * 0x230);
    }
    wr32(this, 4, count.wrapping_sub(param_2) as u32);
}

/// `msofd:29811d90` — scorre gli elementi e scambia quelli con flag 4.
pub unsafe fn fn_29811d90(param_1: *mut u8) {
    let count = rd32(param_1, 0x1c) as i32;
    if count > 1 {
        let base = rd32(param_1, 0x18) as usize;
        let mut offset = 0x20usize;
        let mut index = 0usize;
        for _ in 1..count {
            let flag = (base.wrapping_add(offset) as *const u8).read();
            if flag & 4 != 0 {
                fn_29813977(
                    base.wrapping_add(index) as *mut u8,
                    base.wrapping_add(offset) as *mut u32,
                );
                index = index.wrapping_add(0x20);
            }
            offset = offset.wrapping_add(0x20);
        }
    }
}

/// `msofd:298169e1` — restituisce il valore dello slot 5 o 0, oppure -1.
pub unsafe fn fn_298169e1(this: *const u8, param_1: i32) -> u32 {
    if fn_29816a42(this, param_1) == 1 {
        let mut slot = param_1;
        fn_2981699b(this, param_1, &mut slot);
        let addr = slot as u32 as usize as *const u8;
        let kind = rd32(addr, 8);
        if (kind == 5 || kind == 0)
            && (addr.add(0x10) as *const i16).read_unaligned() == 3
        {
            return rd32(addr, 0x18);
        }
    }
    0xffff_ffff
}

/// `msofd:2981abd3` — copia la stringa wide se il buffer e' sufficiente.
pub unsafe fn fn_2981abd3(this: *const u8, param_1: u32, param_2: *mut u16) -> u32 {
    if param_1 < 0x104 {
        return 0x800a_13a3;
    }
    let mut index = 0usize;
    loop {
        let value = (this.add(0x14 + index * 2) as *const u16).read_unaligned();
        param_2.add(index).write_unaligned(value);
        if value == 0 {
            break;
        }
        index = index.wrapping_add(1);
    }
    0
}

/// `msofd:2981bc4f` — copia una stringa wide e fa avanzare il cursore.
pub unsafe fn fn_2981bc4f(this: *mut u8, param_1: *mut u16, param_2: u32) -> *mut u16 {
    let source = rd32(this, 0x10) as usize as *const u16;
    let mut len = 0usize;
    while source.add(len).read_unaligned() != 0 {
        len = len.wrapping_add(1);
    }
    if param_2 < len as u32 {
        return std::ptr::null_mut();
    }
    wr32(
        this,
        0x10,
        (source as usize).wrapping_add(len.wrapping_mul(2).wrapping_add(2)) as u32,
    );
    let mut index = 0usize;
    loop {
        let value = source.add(index).read_unaligned();
        param_1.add(index).write_unaligned(value);
        if value == 0 {
            break;
        }
        index = index.wrapping_add(1);
    }
    param_1
}

/// `msofd:298c15c5` — vero se il callee non restituisce 1.
pub unsafe fn fn_298c15c5(param_1: *const u8) -> bool {
    fn_29801b58(rd32(param_1, 8) as usize as *const u8) != 1
}

/// `msofd:298d9510` — elimina elementi e compatta con passo 0x238.
pub unsafe fn fn_298d9510(this: *mut u8, param_1: i32, param_2: i32) {
    compact_elements(this, param_1, param_2, 0x238, fn_298d9c6d);
}

/// `msofd:298d980d` — elimina elementi e compatta con passo 0x238.
pub unsafe fn fn_298d980d(this: *mut u8, param_1: i32, param_2: i32) {
    compact_elements(this, param_1, param_2, 0x238, fn_298d9d44);
}

/// `msofd:298d9b14` — elimina elementi e compatta con passo 0x248.
pub unsafe fn fn_298d9b14(this: *mut u8, param_1: i32, param_2: i32) {
    compact_elements(this, param_1, param_2, 0x248, fn_298d9dde);
}

/// `msofd:298e6fd8` — cerca una chiave e ne valida il valore.
pub unsafe fn fn_298e6fd8(this: *mut u8, param_1: i32) -> u32 {
    let mut index = param_1;
    let found = fn_298e5237(this, param_1 as usize as *const u8, &mut index);
    if found != 0 && index != -1 {
        fn_298e6ed6(this, index)
    } else {
        0x800a_13f0
    }
}

/// `msofd:298426f7` — elimina elementi e compatta con passo 0x238.
pub unsafe fn fn_298426f7(this: *mut u8, param_1: i32, param_2: i32) {
    compact_elements(this, param_1, param_2, 0x238, fn_2984279c);
}

/// `msofd:29877544` — elimina elementi e compatta con passo 0x248.
pub unsafe fn fn_29877544(this: *mut u8, param_1: i32, param_2: i32) {
    compact_elements(this, param_1, param_2, 0x248, fn_298775c5);
}

/// `msofd:298420c6` — copia l'oggetto e due campi finali.
pub unsafe fn fn_298420c6(this: *mut u8, param_1: *const u8) -> *mut u8 {
    fn_29808344(this, param_1);
    wr32(this, 0x230, rd32(param_1, 0x230));
    wr32(this, 0x234, rd32(param_1, 0x234));
    this
}

/// `msofd:29922498` — copia l'elemento `param_1` con passo 0xb8.
pub unsafe fn fn_29922498(this: *const u8, param_1: i32, param_2: *const u8) {
    let base = rd32(this, 0) as usize;
    let target = base.wrapping_add((param_1 as u32 as usize).wrapping_mul(0xb8));
    fn_29922a18(target as *mut u8, param_2);
}

/// `msofd:2990b270` — avanza l'indice dello slot e aggiorna lo stato.
pub unsafe fn fn_2990b270(this: *mut u8, param_1: i32) -> u32 {
    wr32(this, 0x34c, 0);
    if rd32(this, 0x344) == rd32(this, 0x348).wrapping_sub(1) {
        let current = rd32(this, 0x340);
        wr32(this, 0x1c4 + current as usize * 0x38, 0);
        let mut index = current as i32 - 1;
        if index >= 0 {
            let mut offset = index as usize * 0x38 + 0x1c8;
            loop {
                if fn_2990c6da(this, index) != 0 {
                    wr32(this, 0x340, index as u32);
                    wr32(this, 0x344, rd32(this, offset - 4));
                    wr32(this, 0x348, rd32(this, offset));
                    let result = fn_2990b270(this, 0);
                    if result == 0xa12c2 {
                        return 0xa12c2;
                    }
                }
                index -= 1;
                if index < 0 {
                    break;
                }
                offset = offset.wrapping_sub(0x38);
            }
        }
        let mut index = rd32(this, 0x1bc) as i32;
        loop {
            index -= 1;
            if index <= rd32(this, 0x340) as i32 {
                wr32(this, 0x340, 0);
                wr32(this, 0x33c, rd32(this, 0x338));
                wr32(this, 0x344, 0);
                wr32(this, 0x348, 1);
                return 0xa12c2;
            }
            if fn_2990c6da(this, index) != 0 {
                break;
            }
        }
        wr32(this, 0x340, index as u32);
        wr32(this, 0x344, 0);
        wr32(this, 0x1c4 + index as usize * 0x38, 0);
        let value = rd32(this, 0x1c8 + index as usize * 0x38);
        wr32(this, 0x33c, rd32(this, 0x33c).wrapping_add(1));
        wr32(this, 0x348, value);
    } else {
        let index = rd32(this, 0x344).wrapping_add(1);
        wr32(this, 0x344, index);
        wr32(this, 0x1c4 + rd32(this, 0x340) as usize * 0x38, index);
        if param_1 != 0 {
            wr32(this, 0x33c, rd32(this, 0x33c).wrapping_add(1));
        }
        if rd32(this, 0x33c) == rd32(this, 0x338) {
            return 0xa12c2;
        }
    }
    0
}

/// `msofd:2990b3a2` — arretra l'indice dello slot e aggiorna lo stato.
pub unsafe fn fn_2990b3a2(this: *mut u8, param_1: i32) -> u32 {
    wr32(this, 0x34c, 1);
    if rd32(this, 0x344) == 0 {
        let current = rd32(this, 0x340) as usize;
        wr32(
            this,
            0x1c4 + current * 0x38,
            rd32(this, 0x1c8 + current * 0x38).wrapping_sub(1),
        );
        let mut index = current as i32 - 1;
        if index >= 0 {
            let mut offset = index as usize * 0x38 + 0x1c8;
            loop {
                if fn_2990c6da(this, index) != 0 {
                    wr32(this, 0x340, index as u32);
                    wr32(this, 0x344, rd32(this, offset - 4));
                    wr32(this, 0x348, rd32(this, offset));
                    let result = fn_2990b3a2(this, 0);
                    if result == 0xa12c3 {
                        return 0xa12c3;
                    }
                }
                index -= 1;
                if index < 0 {
                    break;
                }
                offset = offset.wrapping_sub(0x38);
            }
        }
        let mut index = rd32(this, 0x1bc) as i32;
        loop {
            index -= 1;
            if index <= rd32(this, 0x340) as i32 {
                wr32(this, 0x33c, 0xffff_ffff);
                wr32(this, 0x340, 0);
                wr32(this, 0x344, 0);
                wr32(this, 0x348, 1);
                return 0xa12c3;
            }
            if fn_2990c6da(this, index) != 0 {
                break;
            }
        }
        wr32(this, 0x340, index as u32);
        let count = rd32(this, 0x1c8 + index as usize * 0x38);
        wr32(this, 0x348, count);
        let inner = count.wrapping_sub(1);
        wr32(this, 0x344, inner);
        wr32(this, 0x1c4 + index as usize * 0x38, inner);
        wr32(this, 0x33c, rd32(this, 0x33c).wrapping_sub(1));
    } else {
        let index = rd32(this, 0x344).wrapping_sub(1);
        wr32(this, 0x344, index);
        wr32(this, 0x1c4 + rd32(this, 0x340) as usize * 0x38, index);
        if param_1 != 0 {
            wr32(this, 0x33c, rd32(this, 0x33c).wrapping_sub(1));
        }
        if rd32(this, 0x33c) == 0xffff_ffff {
            return 0xa12c3;
        }
    }
    0
}

/// `msofd:29922187` — somma due valori e copia il risultato.
pub unsafe fn fn_29922187(this: *mut u8, param_1: *const u8) -> *mut u8 {
    let mut local = [0u32; 4];
    let result = fn_299065de(this, local.as_mut_ptr(), param_1);
    fn_29906468(this, result as *const u8);
    this
}

/// `msofd:2991db14` — arrotonda un double al valore intero piu' vicino.
pub fn fn_2991db14(param_1: f64) -> f64 {
    param_1.round_ties_even()
}

/// `msofd:29922d64` — cerca un double nella tabella hash.
pub unsafe fn fn_29922d64(
    this: *const u8,
    param_1: *const f64,
    param_2: *mut u32,
) -> *mut u8 {
    let mut bucket = ((*param_1).round_ties_even() as i32 as u32) >> 4;
    bucket %= rd32(this, 4);
    *param_2 = bucket;
    let base = rd32(this, 0) as usize;
    if base == 0 {
        return std::ptr::null_mut();
    }
    let mut node = rd32(
        base as *const u8,
        (bucket as usize).wrapping_mul(4),
    ) as usize as *const u8;
    while !node.is_null() {
        if (node.add(8) as *const f64).read_unaligned() == *param_1 {
            return node as *mut u8;
        }
        node = rd32(node, 0) as usize as *const u8;
    }
    std::ptr::null_mut()
}

/// `msofd:299063fb` — converte un double in valuta CY.
pub unsafe fn fn_299063fb(this: *mut u8, param_1: f64) -> *mut u8 {
    let scaled = (param_1 * 10000.0).round_ties_even();
    if param_1.is_finite() && scaled >= i64::MIN as f64 && scaled <= i64::MAX as f64 {
        (this as *mut i64).write_unaligned(scaled as i64);
        wr32(this, 8, 0);
    } else {
        wr32(this, 0, 0);
        wr32(this, 4, 0);
        wr32(this, 8, 1);
    }
    this
}

/// `msofd:29906517` — converte un double in valuta CY.
pub unsafe fn fn_29906517(this: *mut u8, param_1: f64) -> *mut u8 {
    let scaled = (param_1 * 10000.0).round_ties_even();
    if param_1.is_finite() && scaled >= i64::MIN as f64 && scaled <= i64::MAX as f64 {
        (this as *mut i64).write_unaligned(scaled as i64);
        wr32(this, 8, 0);
    } else {
        wr32(this, 0, 0);
        wr32(this, 4, 0);
        wr32(this, 8, 1);
    }
    this
}

/// `msofd:29904b56` — alloca un blocco e ne restituisce il puntatore (0 se fallisce).
pub unsafe fn fn_29904b56(param_1: usize) -> u32 {
    if param_1 == 0 {
        return 0;
    }
    let layout = std::alloc::Layout::from_size_align_unchecked(param_1, 8);
    std::alloc::alloc(layout) as usize as u32
}

/// `msofd:29924631` — copia una stringa wide con riempimento a zero.
pub unsafe fn fn_29924631(param_1: *mut u16, param_2: *const u16, param_3: i32) {
    let count = param_3.wrapping_sub(1);
    if count <= 0 {
        return;
    }
    let mut copied = 0usize;
    while copied < count as usize {
        let value = param_2.add(copied).read_unaligned();
        param_1.add(copied).write_unaligned(value);
        copied = copied.wrapping_add(1);
        if value == 0 {
            while copied < count as usize {
                param_1.add(copied).write_unaligned(0);
                copied = copied.wrapping_add(1);
            }
            break;
        }
    }
    param_1.add(count as usize).write_unaligned(0);
}

/// `msofd:29802933` — aggiorna il puntatore short e restituisce lo stato.
pub unsafe fn fn_29802933(this: *mut u8, param_1: *mut i16) -> i32 {
    let mut result = 0;
    if rd32(this, 0x90) == 1 || rd32(this, 0x90) == 2 {
        result = fn_2980762e(this, param_1);
    } else {
        *param_1 = ((rd32(this, 0x8c) as i32) != -1) as i16 - 1;
    }
    *param_1 = -((*param_1 != 0) as i16);
    result
}

/// `msofd:298086dd` — inoltra la copia dell'oggetto.
pub unsafe fn fn_298086dd(this: *mut u8, param_1: *mut u8) {
    fn_29808818(param_1, this as *const u8);
}

/// `msofd:298088e1` — inoltra la copia dell'oggetto.
pub unsafe fn fn_298088e1(this: *mut u8, param_1: *mut u8) {
    fn_29808a1c(param_1, this as *const u8);
}

/// `msofd:2980bd55` — esegue la ricerca solo per il tipo `0xfffff03c`.
pub unsafe fn fn_2980bd55(param_1: *const u8) -> u32 {
    let inner = rd32(param_1, 0x68) as usize as *const u8;
    if rd32(inner, 0) == 0xffff_f03c {
        fn_298169e1(inner, -0x0fc3_0002)
    } else {
        0xffff_ffff
    }
}

/// Copia `remaining` elementi con passo `stride`; il callee azzera i campi.
unsafe fn compact_elements(
    this: *mut u8,
    param_1: i32,
    param_2: i32,
    stride: usize,
    clear: unsafe fn(u32, i32),
) {
    let count = rd32(this, 4) as i32;
    let remaining = count.wrapping_sub(param_1).wrapping_sub(param_2);
    let base = rd32(this, 0) as usize;
    clear(
        base.wrapping_add((param_1 as u32 as usize).wrapping_mul(stride)) as u32,
        param_2,
    );
    if remaining > 0 {
        let src = base.wrapping_add(
            (param_1.wrapping_add(param_2) as u32 as usize).wrapping_mul(stride),
        );
        let dst = base.wrapping_add((param_1 as u32 as usize).wrapping_mul(stride));
        std::ptr::copy(
            src as *const u8,
            dst as *mut u8,
            remaining as usize * stride,
        );
    }
    wr32(this, 4, count.wrapping_sub(param_2) as u32);
}
// ---------------------------------------------------------------------------
// Lotto 1B-52: tabelle 298f9/298fa e free/vector della famiglia 298d/2990.
// Le primitive CRT (`free`, `malloc`, `wcscmp`) sono shim locali: free/malloc
// sono le funzioni CRT originali, wcscmp replica il confronto UTF-16. Il resize
// azzera gli elementi nuovi, come i resize POD gia' tradotti; i distruttori
// annidati non presenti restano fuori da questo lotto.
// ---------------------------------------------------------------------------

extern "C" {
    #[link_name = "free"]
    fn local_1b52_crt_free(ptr: *mut core::ffi::c_void);

    #[link_name = "malloc"]
    fn local_1b52_crt_malloc(size: usize) -> *mut core::ffi::c_void;
}

/// Shim di `free`: usa lo stesso allocatore CRT dei puntatori originali.
unsafe fn local_1b52_free(ptr: *mut u8) {
    if !ptr.is_null() {
        local_1b52_crt_free(ptr.cast());
    }
}

/// Shim di `wcscmp`: confronto lessicografico UTF-16, con differenza grezza.
unsafe fn local_1b52_wcscmp(mut left: *const u16, mut right: *const u16) -> i32 {
    loop {
        let a = *left;
        let b = *right;
        if a != b {
            return a as i32 - b as i32;
        }
        if a == 0 {
            return 0;
        }
        left = left.add(1);
        right = right.add(1);
    }
}

/// Azzera `bytes` byte da `base`.
unsafe fn local_1b52_zero(base: *mut u8, bytes: usize) {
    if !base.is_null() && bytes != 0 {
        std::ptr::write_bytes(base, 0, bytes);
    }
}

/// Libera il vettore `{ptr, len, cap, grow}` e ne azzera i campi.
unsafe fn local_1b52_clear_vec(vec: *mut u8) {
    let base = rd32(vec, 0) as *mut u8;
    if !base.is_null() {
        local_1b52_free(base);
        wr32(vec, 0, 0);
    }
    wr32(vec, 4, 0);
    wr32(vec, 8, 0);
}

/// Cresce/riduce un vettore POD con la politica di capacita' del decompilato.
unsafe fn local_1b52_resize_zero(vec: *mut u8, new_len: usize, stride: usize) {
    if new_len == 0 {
        local_1b52_clear_vec(vec);
        return;
    }
    let mut base = rd32(vec, 0) as *mut u8;
    let old_len = rd32(vec, 4) as usize;
    let old_cap = rd32(vec, 8) as usize;
    if base.is_null() {
        let bytes = new_len.wrapping_mul(stride);
        let p = local_1b52_crt_malloc(bytes) as *mut u8;
        if p.is_null() {
            return;
        }
        local_1b52_zero(p, bytes);
        wr32(vec, 0, p as u32);
        wr32(vec, 4, new_len as u32);
        wr32(vec, 8, new_len as u32);
        return;
    }
    if old_cap < new_len {
        let grow = rd32(vec, 0xc) as usize;
        let mut step = grow;
        if step == 0 || step == usize::MAX {
            step = old_len / 8;
            if step < 4 {
                step = 4;
            } else if step > 0x400 {
                step = 0x400;
            }
        }
        let mut cap = old_cap.wrapping_add(step);
        if cap < new_len {
            cap = new_len;
        }
        let bytes = cap.wrapping_mul(stride);
        let p = local_1b52_crt_malloc(bytes) as *mut u8;
        if p.is_null() {
            return;
        }
        let used = old_len.wrapping_mul(stride);
        if used != 0 {
            std::ptr::copy_nonoverlapping(base as *const u8, p, used);
        }
        local_1b52_free(base);
        base = p;
        wr32(vec, 0, base as u32);
        wr32(vec, 8, cap as u32);
    }
    if new_len > old_len {
        let from = old_len.wrapping_mul(stride);
        let bytes = new_len.wrapping_sub(old_len).wrapping_mul(stride);
        local_1b52_zero(base.add(from), bytes);
    }
    wr32(vec, 4, new_len as u32);
}

/// `msofd:298f9d1a` — ricerca per nome nella tabella 0x11c.
pub unsafe fn fn_298f9d1a(this: *mut u8, param_1: *const u16, param_2: *mut i32) -> i32 {
    if !param_2.is_null() {
        *param_2 = -1;
    }
    let count = rd32(this, 0) as i32;
    let mut index = 0;
    while index < count {
        let item = fn_298f9cfe(this, index);
        if local_1b52_wcscmp(param_1, (item as usize + 0x1c) as *const u16) == 0 {
            if param_2.is_null() {
                return item;
            }
            *param_2 = index;
            return item;
        }
        index += 1;
    }
    0
}

/// `msofd:298f9ee3` — ricerca per nome nella tabella 0x82.
pub unsafe fn fn_298f9ee3(this: *mut u8, param_1: *const u16, param_2: *mut i32) -> i32 {
    if !param_2.is_null() {
        *param_2 = -1;
    }
    let count = rd32(this, 0) as i32;
    let mut index = 0;
    while index < count {
        let item = fn_298f9ec7(this, index);
        if local_1b52_wcscmp(param_1, (item as usize + 2) as *const u16) == 0 {
            if param_2.is_null() {
                return item;
            }
            *param_2 = index;
            return item;
        }
        index += 1;
    }
    0
}

/// `msofd:298fa0a5` — ricerca per nome nella tabella 0xa0.
pub unsafe fn fn_298fa0a5(this: *mut u8, param_1: *const u16, param_2: *mut i32) -> i32 {
    if !param_2.is_null() {
        *param_2 = -1;
    }
    let count = rd32(this, 0) as i32;
    let mut index = 0;
    while index < count {
        let item = fn_298fa089(this, index);
        if local_1b52_wcscmp(param_1, (item as usize + 0x20) as *const u16) == 0 {
            if param_2.is_null() {
                return item;
            }
            *param_2 = index;
            return item;
        }
        index += 1;
    }
    0
}

/// `msofd:298fa26e` — ricerca per nome nella tabella 0x148.
pub unsafe fn fn_298fa26e(this: *mut u8, param_1: *const u16, param_2: *mut i32) -> i32 {
    if !param_2.is_null() {
        *param_2 = -1;
    }
    let count = rd32(this, 0) as i32;
    let mut index = 0;
    while index < count {
        let item = fn_298fa252(this, index);
        if local_1b52_wcscmp(param_1, (item as usize + 0x44) as *const u16) == 0 {
            if param_2.is_null() {
                return item;
            }
            *param_2 = index;
            return item;
        }
        index += 1;
    }
    0
}

/// `msofd:298fa43a` — ricerca per nome nella tabella 0x1a4.
pub unsafe fn fn_298fa43a(this: *mut u8, param_1: *const u16, param_2: *mut i32) -> i32 {
    if !param_2.is_null() {
        *param_2 = -1;
    }
    let count = rd32(this, 0) as i32;
    let mut index = 0;
    while index < count {
        let item = fn_298fa41e(this, index);
        if local_1b52_wcscmp(param_1, (item as usize + 0x24) as *const u16) == 0 {
            if param_2.is_null() {
                return item;
            }
            *param_2 = index;
            return item;
        }
        index += 1;
    }
    0
}

/// `msofd:298faeeb` — assegna un vettore 0x82 a partire da `{ptr, len}`.
pub unsafe fn fn_298faeeb(this: *mut u8, param_1: *mut u8) {
    let len = rd32(param_1, 4) as usize;
    local_1b52_resize_zero(this, len, 0x82);
    let src = rd32(param_1, 0) as *const u8;
    let dst = rd32(this, 0) as *mut u8;
    if len != 0 && !src.is_null() && !dst.is_null() {
        std::ptr::copy_nonoverlapping(src, dst, len.wrapping_mul(0x82));
    }
}

/// `msofd:298fae9f` — copia l'elemento 0xa0 e il suo vettore 0x82.
pub unsafe fn fn_298fae9f(this: *mut u8, param_1: *mut u8) -> *mut u8 {
    let mut off = 0usize;
    while off < 0x10 {
        wr32(this, off, rd32(param_1, off));
        off += 4;
    }
    fn_298faeeb(this.add(0x10), param_1.add(0x10));
    std::ptr::copy_nonoverlapping(param_1.add(0x20), this.add(0x20), 0x60);
    this
}

/// `msofd:298f9ea2` — clear del vettore 0x11c e azzeramento del contatore.
pub unsafe fn fn_298f9ea2(param_1: *mut u8) {
    local_1b52_clear_vec(param_1.add(8));
    wr32(param_1, 0, 0);
}

/// `msofd:298fa407` — clear del vettore 0x148 e azzeramento del contatore.
pub unsafe fn fn_298fa407(param_1: *mut u8) {
    local_1b52_clear_vec(param_1.add(4));
    wr32(param_1, 0, 0);
}

/// `msofd:298fa6b6` — accoda un elemento 0xa0 e restituisce l'indice.
pub unsafe fn fn_298fa6b6(this: *mut u8, param_1: *mut u8) -> i32 {
    let index = rd32(this, 4) as usize;
    local_1b52_resize_zero(this, index + 1, 0xa0);
    let dst = (rd32(this, 0) as *mut u8).add(index.wrapping_mul(0xa0));
    fn_298fae9f(dst, param_1);
    index as i32
}

/// `msofd:298d9242` — ricrea un array di dword azzerato.
pub unsafe fn fn_298d9242(this: *mut u8, param_1: u32, param_2: i32) {
    let old = rd32(this, 0) as *mut u8;
    if !old.is_null() {
        local_1b52_free(old);
        wr32(this, 0, 0);
    }
    if param_2 != 0 {
        let bytes = (param_1 as usize).wrapping_mul(4);
        let p = local_1b52_crt_malloc(bytes) as *mut u8;
        wr32(this, 0, p as u32);
        local_1b52_zero(p, bytes);
    }
    wr32(this, 4, param_1);
}

/// `msofd:298d93d5` — compatta il vettore 0x238 alla lunghezza corrente.
pub unsafe fn fn_298d93d5(param_1: *mut u8) {
    let len = rd32(param_1, 4) as usize;
    if len != rd32(param_1, 8) as usize {
        let old = rd32(param_1, 0) as *mut u8;
        let mut p = core::ptr::null_mut();
        if len != 0 {
            p = local_1b52_crt_malloc(len.wrapping_mul(0x238)) as *mut u8;
            if !p.is_null() && !old.is_null() {
                std::ptr::copy_nonoverlapping(old, p, len.wrapping_mul(0x238));
            }
        }
        local_1b52_free(old);
        wr32(param_1, 0, p as u32);
        wr32(param_1, 8, len as u32);
    }
}

/// `msofd:298d99cf` — compatta il vettore 0x248 alla lunghezza corrente.
pub unsafe fn fn_298d99cf(param_1: *mut u8) {
    let len = rd32(param_1, 4) as usize;
    if len != rd32(param_1, 8) as usize {
        let old = rd32(param_1, 0) as *mut u8;
        let mut p = core::ptr::null_mut();
        if len != 0 {
            p = local_1b52_crt_malloc(len.wrapping_mul(0x248)) as *mut u8;
            if !p.is_null() && !old.is_null() {
                std::ptr::copy_nonoverlapping(old, p, len.wrapping_mul(0x248));
            }
        }
        local_1b52_free(old);
        wr32(param_1, 0, p as u32);
        wr32(param_1, 8, len as u32);
    }
}

/// `msofd:29808407` — libera i due puntatori a +0x18 e +0x20.
pub unsafe fn fn_29808407(param_1: *mut u8) {
    local_1b52_free(rd32(param_1, 0x18) as *mut u8);
    local_1b52_free(rd32(param_1, 0x20) as *mut u8);
}

/// `msofd:29904b62` — wrapper CRT di `free`.
pub unsafe fn fn_29904b62(param_1: *mut u8) {
    local_1b52_free(param_1);
}

/// `msofd:29905281` — libera il buffer se non e' quello inline.
pub unsafe fn fn_29905281(param_1: *mut u8) {
    let memory = rd32(param_1, 0) as *mut u8;
    let inline = param_1.add(4);
    if memory != inline && ((memory as u32) >> 16) as u16 != 0 {
        local_1b52_free(memory);
    }
    wr32(param_1, 0, 0);
}

/// `msofd:29905257` — libera il secondo buffer se non e' inline e il primo
/// campo non vale -1.
pub unsafe fn fn_29905257(param_1: *mut u8) {
    let memory = rd32(param_1, 4) as *mut u8;
    let inline = param_1.add(8);
    if memory != inline
        && ((memory as u32) >> 16) as u16 != 0
        && rd32(param_1, 0) != 0xffff_ffff
    {
        local_1b52_free(memory);
    }
    wr32(param_1, 4, 0);
}

/// `msofd:298e2763` — libera il puntatore a +0 se presente.
pub unsafe fn fn_298e2763(param_1: *mut u8) {
    let ptr = rd32(param_1 as *const u8, 0) as *mut u8;
    if !ptr.is_null() {
        local_1b52_free(ptr);
    }
}

/// `msofd:29903ac1` — libera una lista singola di blocchi.
pub unsafe fn fn_29903ac1(param_1: *mut u8) {
    let mut current = param_1;
    while !current.is_null() {
        let next = rd32(current, 0) as *mut u8;
        local_1b52_free(current);
        current = next;
    }
}

/// `msofd:29903aa1` — alloca un blocco, lo premette alla lista e lo restituisce.
pub unsafe fn fn_29903aa1(param_1: *mut u8, param_2: i32, param_3: i32) -> *mut u8 {
    let bytes = (param_2 as u32)
        .wrapping_mul(param_3 as u32)
        .wrapping_add(4) as usize;
    let block = local_1b52_crt_malloc(bytes) as *mut u8;
    if block.is_null() {
        return block;
    }
    wr32(block, 0, rd32(param_1, 0));
    wr32(param_1, 0, block as u32);
    block
}

/// `msofd:299054b3` — inizializza un buffer con capacita' inline o allocata.
pub unsafe fn fn_299054b3(this: *mut u8, param_1: *mut u8, param_2: i32) -> *mut u8 {
    wr32(this, 0, 0);
    wr32(this, 4, 0);
    wr32(this, 0x210, param_1 as u32);
    wr32(this, 0x214, param_2 as u32);
    if param_1.is_null() {
        wr32(this, 0x214, 0);
        wr32(this, 4, 0);
    } else {
        *(this.add(8) as *mut u8) = 0;
        let bytes = (param_2 as u32).wrapping_mul(2) as usize;
        if bytes > 0x208 {
            let block = local_1b52_crt_malloc(bytes) as *mut u8;
            wr32(this, 4, block as u32);
            if !block.is_null() {
                *block = 0;
                return this;
            }
            *(param_1 as *mut u16) = 0;
            wr32(this, 0x214, 0);
        }
        wr32(this, 4, this.add(8) as u32);
    }
    this
}


/// `msofd:298d9e6b` — ricarica la freelist di nodi da 0x10 byte e ne estrae uno.
pub unsafe fn fn_298d9e6b(this: *mut u8) -> *mut u8 {
    let mut head = rd32(this, 0xc) as *mut u8;
    if head.is_null() {
        let count = rd32(this, 0x14) as i32;
        if count <= 0 {
            return core::ptr::null_mut();
        }
        let block = fn_29903aa1(this.add(0x10), count, 0x10);
        if block.is_null() {
            return block;
        }
        let mut node = block.add(4 + ((count - 1) as usize) * 0x10);
        let mut left = count;
        while left != 0 {
            wr32(node, 0, head as u32);
            wr32(this, 0xc, node as u32);
            node = node.wrapping_sub(0x10);
            left -= 1;
        }
        head = rd32(this, 0xc) as *mut u8;
    }
    if head.is_null() {
        return head;
    }
    let next = rd32(head, 0) as *mut u8;
    wr32(this, 8, rd32(this, 8).wrapping_add(1));
    wr32(this, 0xc, next as u32);
    wr32(head, 8, 0);
    wr32(head, 0xc, 0);
    head
}

/// `msofd:29809073` — distrugge gli elementi con `29809222` e libera il buffer.
pub unsafe fn fn_29809073(param_1: *mut u32) {
    let ptr = rd32(param_1 as *const u8, 0) as *mut u8;
    if !ptr.is_null() {
        fn_29809222(ptr as u32, rd32(param_1 as *const u8, 4) as i32);
        local_1b52_free(ptr);
    }
}

/// `msofd:298090ab` — distrugge gli elementi con `298092d2` e libera il buffer.
pub unsafe fn fn_298090ab(param_1: *mut u32) {
    let ptr = rd32(param_1 as *const u8, 0) as *mut u8;
    if !ptr.is_null() {
        fn_298092d2(ptr as u32, rd32(param_1 as *const u8, 4) as i32);
        local_1b52_free(ptr);
    }
}

/// `msofd:2984275a` — distrugge gli elementi con `2984279c` e libera il buffer.
pub unsafe fn fn_2984275a(param_1: *mut u32) {
    let ptr = rd32(param_1 as *const u8, 0) as *mut u8;
    if !ptr.is_null() {
        fn_2984279c(ptr as u32, rd32(param_1 as *const u8, 4) as i32);
        local_1b52_free(ptr);
    }
}

/// `msofd:298775a7` — distrugge gli elementi con `298775c5` e libera il buffer.
pub unsafe fn fn_298775a7(param_1: *mut u32) {
    let ptr = rd32(param_1 as *const u8, 0) as *mut u8;
    if !ptr.is_null() {
        fn_298775c5(ptr as u32, rd32(param_1 as *const u8, 4) as i32);
        local_1b52_free(ptr);
    }
}

/// `msofd:298d9573` — distrugge gli elementi con `298d9c6d` e libera il buffer.
pub unsafe fn fn_298d9573(param_1: *mut u32) {
    let ptr = rd32(param_1 as *const u8, 0) as *mut u8;
    if !ptr.is_null() {
        fn_298d9c6d(ptr as u32, rd32(param_1 as *const u8, 4) as i32);
        local_1b52_free(ptr);
    }
}

/// `msofd:298d9870` — distrugge gli elementi con `298d9d44` e libera il buffer.
pub unsafe fn fn_298d9870(param_1: *mut u32) {
    let ptr = rd32(param_1 as *const u8, 0) as *mut u8;
    if !ptr.is_null() {
        fn_298d9d44(ptr as u32, rd32(param_1 as *const u8, 4) as i32);
        local_1b52_free(ptr);
    }
}

/// `msofd:298d9b77` — distrugge gli elementi con `298d9dde` e libera il buffer.
pub unsafe fn fn_298d9b77(param_1: *mut u32) {
    let ptr = rd32(param_1 as *const u8, 0) as *mut u8;
    if !ptr.is_null() {
        fn_298d9dde(ptr as u32, rd32(param_1 as *const u8, 4) as i32);
        local_1b52_free(ptr);
    }
}

/// `msofd:298e84f0` — distrugge elementi da 0x10 con `298e854f` e libera il buffer.
pub unsafe fn fn_298e84f0(param_1: *mut u32) {
    let ptr = rd32(param_1 as *const u8, 0) as *mut u8;
    if !ptr.is_null() {
        fn_298e854f(ptr, rd32(param_1 as *const u8, 4) as i32);
        local_1b52_free(ptr);
    }
}

// ---------------------------------------------------------------------------
// Lotto 1B-53: costruttori con vtable, inizializzatori CURRENCY e routine
// floating della famiglia 2992. I qword sono costanti lette dal PE originale;
// le vtable sono marcatori statici, come nei moduli gia' tradotti.
// ---------------------------------------------------------------------------

static VTABLE_29940D10: u8 = 0;
static VTABLE_29940E34: u8 = 0;
static VTABLE_2994131C: u8 = 0;
static VTABLE_29941424: u8 = 0;
static VTABLE_29947834: u8 = 0;
static VTABLE_299495A8: u8 = 0;
static VTABLE_29941280: u8 = 0;
static VTABLE_299412CC: u8 = 0;

const MSOFD_1B53_QWORD_29949370: u64 = 0x4146_925e_0000_0000;
const MSOFD_1B53_QWORD_299BD2E8: u64 = 0x3b18_3b14_3b10_3b0c;
const MSOFD_1B53_QWORD_1E100: u64 = 0x54b2_49ad_2594_c37d;

/// Scrive il marcatore di vtable nella prima dword dell'oggetto.
unsafe fn local_1b53_vtable(this: *mut u8, vtable: *const u8) {
    wr32(this, 0, vtable as usize as u32);
}

/// Scrive un qword non allineato a un offset fisso.
unsafe fn local_1b53_qword(this: *mut u8, offset: usize, value: u64) {
    (this.add(offset) as *mut u64).write_unaligned(value);
}

/// `msofd:29808290` — installa il marcatore di vtable `29940d10`.
pub unsafe fn fn_29808290(this: *mut u8) {
    local_1b53_vtable(this, core::ptr::addr_of!(VTABLE_29940D10));
}

/// `msofd:2980854e` — installa il marcatore di vtable `29940e34`.
pub unsafe fn fn_2980854e(this: *mut u8) {
    local_1b53_vtable(this, core::ptr::addr_of!(VTABLE_29940E34));
}

/// `msofd:29817de8` — installa il marcatore di vtable `2994131c`.
pub unsafe fn fn_29817de8(this: *mut u8) {
    local_1b53_vtable(this, core::ptr::addr_of!(VTABLE_2994131C));
}

/// `msofd:2981b2b0` — installa il marcatore di vtable `29941424`.
pub unsafe fn fn_2981b2b0(this: *mut u8) {
    local_1b53_vtable(this, core::ptr::addr_of!(VTABLE_29941424));
}

/// `msofd:298df3ef` — installa il marcatore di vtable `29947834`.
pub unsafe fn fn_298df3ef(this: *mut u8) {
    local_1b53_vtable(this, core::ptr::addr_of!(VTABLE_29947834));
}

/// `msofd:299220eb` — installa il marcatore di vtable `299495a8`.
pub unsafe fn fn_299220eb(this: *mut u8) {
    local_1b53_vtable(this, core::ptr::addr_of!(VTABLE_299495A8));
}

/// `msofd:2981b080` — vtable `29941424` e flag `+4` a uno.
pub unsafe fn fn_2981b080(this: *mut u8) {
    local_1b53_vtable(this, core::ptr::addr_of!(VTABLE_29941424));
    wr32(this, 4, 1);
}

/// `msofd:2981b090` — vtable `29941424` e valore a `+4`.
pub unsafe fn fn_2981b090(this: *mut u8, param_1: u32) {
    local_1b53_vtable(this, core::ptr::addr_of!(VTABLE_29941424));
    wr32(this, 4, param_1);
}

/// `msofd:29817dd2` — vtable `2994131c`, `+4` a zero e valore a `+8`.
pub unsafe fn fn_29817dd2(this: *mut u8, param_1: u32) {
    wr32(this, 4, 0);
    local_1b53_vtable(this, core::ptr::addr_of!(VTABLE_2994131C));
    wr32(this, 8, param_1);
}

/// `msofd:298117fc` — vtable `29940e34` e cinque campi inizializzati.
pub unsafe fn fn_298117fc(this: *mut u8) {
    wr32(this, 8, 0xffff_ffff);
    local_1b53_vtable(this, core::ptr::addr_of!(VTABLE_29940E34));
    wr32(this, 4, 0);
    wr32(this, 0x10, 0);
    wr32(this, 0xc, 0);
    wr32(this, 0x14, 0);
}

/// `msofd:2980c2b9` — vtable `29941280` e sette campi inizializzati.
pub unsafe fn fn_2980c2b9(this: *mut u8) {
    wr32(this, 4, 0xffff_ffff);
    wr32(this, 8, 0xffff_ffff);
    wr32(this, 0xc, 0xffff_ffff);
    wr32(this, 0x10, 0xffff_ffff);
    local_1b53_vtable(this, core::ptr::addr_of!(VTABLE_29941280));
    wr32(this, 0x14, 0);
    wr32(this, 0x18, 0);
    wr32(this, 0x1c, 0);
}

/// `msofd:298df63b` — copia sei campi e installa la vtable `29947834`.
pub unsafe fn fn_298df63b(this: *mut u8, param_1: *const u8) {
    wr32(this, 8, rd32(param_1, 8));
    wr32(this, 0xc, rd32(param_1, 0xc));
    wr32(this, 0x10, rd32(param_1, 0x10));
    local_1b53_qword(
        this,
        0x18,
        (param_1.add(0x18) as *const u64).read_unaligned(),
    );
    local_1b53_qword(
        this,
        0x20,
        (param_1.add(0x20) as *const u64).read_unaligned(),
    );
    local_1b53_qword(
        this,
        0x28,
        (param_1.add(0x28) as *const u64).read_unaligned(),
    );
    let tail = rd32(param_1, 0x30);
    local_1b53_vtable(this, core::ptr::addr_of!(VTABLE_29947834));
    wr32(this, 0x30, tail);
}

/// `msofd:29904645` — copia l'oggetto, 0x78 dword e cambia vtable finale.
pub unsafe fn fn_29904645(this: *mut u8, param_1: *const u8) {
    wr32(this, 4, rd32(param_1, 4));
    wr32(this, 8, rd32(param_1, 8));
    wr32(this, 0xc, rd32(param_1, 0xc));
    wr32(this, 0x10, rd32(param_1, 0x10));
    wr32(this, 0x14, rd32(param_1, 0x14));
    local_1b53_vtable(this, core::ptr::addr_of!(VTABLE_29940E34));
    wr32(this, 0x18, rd32(param_1, 0x18));
    for index in 0..0x78usize {
        let offset = 0x1c + index * 4;
        wr32(this, offset, rd32(param_1, offset));
    }
    local_1b53_vtable(this, core::ptr::addr_of!(VTABLE_299412CC));
}

/// `msofd:2992240e` — inizializza una CURRENCY con 1e100.
pub unsafe fn fn_2992240e(this: *mut u8) -> *mut u8 {
    wr32(this, 0, 0xffff_ffff);
    wr32(this, 4, 0xffff_ffff);
    wr32(this, 8, 0);
    fn_299063fb(this.add(0x10), 0.0);
    local_1b53_qword(this, 0x20, MSOFD_1B53_QWORD_1E100);
    this
}

/// `msofd:299223a6` — inizializza una CURRENCY con 29949370 e 1e100.
pub unsafe fn fn_299223a6(this: *mut u8) {
    wr32(this, 0x10, 0xffff_ffff);
    wr32(this, 4, 0xffff_ffff);
    wr32(this, 0, 0xffff_ffff);
    local_1b53_qword(this, 8, MSOFD_1B53_QWORD_29949370);
    fn_29906517(this.add(0x18), 0.0);
    local_1b53_qword(this, 0x28, MSOFD_1B53_QWORD_1E100);
}

/// `msofd:29922373` — inizializza una CURRENCY e restituisce l'oggetto.
pub unsafe fn fn_29922373(this: *mut u8) -> *mut u8 {
    wr32(this, 0, 0xffff_ffff);
    wr32(this, 4, 0xffff_ffff);
    local_1b53_qword(this, 8, MSOFD_1B53_QWORD_29949370);
    wr32(this, 0x10, 0xffff_ffff);
    fn_299063fb(this.add(0x18), 0.0);
    local_1b53_qword(this, 0x28, MSOFD_1B53_QWORD_1E100);
    this
}

/// `msofd:29922225` — inizializza i campi CURRENCY e la vtable `299495a8`.
pub unsafe fn fn_29922225(this: *mut u8) -> *mut u8 {
    local_1b53_qword(this, 0, MSOFD_1B53_QWORD_299BD2E8);
    wr32(this, 8, 0xffff_ffff);
    wr32(this, 0xc, 0xffff_ffff);
    wr32(this, 0x18, 0xffff_ffff);
    local_1b53_qword(this, 0x10, MSOFD_1B53_QWORD_299BD2E8);
    wr32(this, 0x20, 0);
    wr32(this, 0x28, 0);
    fn_299063fb(this.add(0x30), 0.0);
    wr32(this, 0x44, 0xffff_ffff);
    wr32(this, 0x48, 0);
    this
}

/// `msofd:2992210f` — inizializza CURRENCY sparsi e restituisce l'oggetto.
pub unsafe fn fn_2992210f(this: *mut u8) -> *mut u8 {
    wr32(this, 0, 0xffff_ffff);
    fn_299063fb(this.add(8), 0.0);
    local_1b53_qword(this, 0x18, MSOFD_1B53_QWORD_1E100);
    fn_299063fb(this.add(0x20), 0.0);
    local_1b53_qword(this, 0x30, MSOFD_1B53_QWORD_1E100);
    local_1b53_qword(this, 0x38, MSOFD_1B53_QWORD_1E100);
    wr32(this, 0x48, 0xffff_ffff);
    wr32(this, 0x4c, 0xffff_ffff);
    local_1b53_qword(this, 0x40, MSOFD_1B53_QWORD_1E100);
    this
}

/// `msofd:2992202b` — inizializza il grande oggetto CURRENCY.
pub unsafe fn fn_2992202b(this: *mut u8) -> *mut u8 {
    wr32(this, 8, 0);
    local_1b53_qword(this, 0x10, MSOFD_1B53_QWORD_29949370);
    local_1b53_qword(this, 0x18, MSOFD_1B53_QWORD_1E100);
    local_1b53_qword(this, 0x20, MSOFD_1B53_QWORD_1E100);
    local_1b53_qword(this, 0x28, MSOFD_1B53_QWORD_1E100);
    wr32(this, 0x30, 0xffff_ffff);
    local_1b53_qword(this, 0x28, MSOFD_1B53_QWORD_1E100);
    fn_299063fb(this.add(0x38), 0.0);
    fn_299063fb(this.add(0x48), 0.0);
    fn_299063fb(this.add(0x58), 0.0);
    fn_299063fb(this.add(0x68), 0.0);
    fn_299063fb(this.add(0x78), 0.0);
    local_1b53_qword(this, 0x88, MSOFD_1B53_QWORD_1E100);
    local_1b53_qword(this, 0x90, MSOFD_1B53_QWORD_1E100);
    fn_299063fb(this.add(0x98), 0.0);
    fn_299063fb(this.add(0xa8), 0.0);
    local_1b53_vtable(this, core::ptr::addr_of!(VTABLE_299495A8));
    this
}

/// `msofd:2981bd29` — copia la stringa puntata da `+0x10` e avanza il cursore.
pub unsafe fn fn_2981bd29(
    this: *mut u8,
    param_1: *mut u8,
    param_2: u32,
) -> *mut u8 {
    let start = rd32(this, 0x10) as *mut u8;
    let mut len = 0usize;
    while *start.add(len) != 0 {
        len = len.wrapping_add(1);
    }
    if len > param_2 as usize {
        return core::ptr::null_mut();
    }
    std::ptr::copy_nonoverlapping(start, param_1, len.wrapping_add(1));
    wr32(this, 0x10, start.add(len.wrapping_add(1)) as usize as u32);
    start
}

/// `msofd:2981bd20` — inoltra a `2981bd0a` e allarga la word a int.
pub unsafe fn fn_2981bd20(param_1: u32) -> i32 {
    fn_2981bd0a(param_1 as usize as *mut u8) as i32
}

/// `msofd:2981415a` — libera il puntatore a `+0` se presente.
pub unsafe fn fn_2981415a(param_1: *mut u8) {
    let ptr = rd32(param_1, 0) as *mut u8;
    if !ptr.is_null() {
        fn_29904b62(ptr);
    }
}

/// `msofd:298141ea` — percorre le liste, libera il blocco e azzera i campi.
pub unsafe fn fn_298141ea(param_1: *mut u8) {
    let base = rd32(param_1, 0) as *mut u8;
    if !base.is_null() {
        let mut slot = base;
        let mut left = rd32(param_1, 4) as i32;
        while left != 0 {
            let mut node = rd32(slot, 0) as *mut u8;
            while !node.is_null() {
                node = rd32(node, 0) as *mut u8;
            }
            slot = slot.add(4);
            left = left.wrapping_sub(1);
        }
    }
    fn_29904b62(base);
    wr32(param_1, 0, 0);
    wr32(param_1, 8, 0);
    wr32(param_1, 0xc, 0);
    fn_29903ac1(rd32(param_1, 0x10) as *mut u8);
    wr32(param_1, 0x10, 0);
}

/// `msofd:29902bd3` — distruttore con chiamata al cleanup e free.
pub unsafe fn fn_29902bd3(param_1: *mut u32) {
    if *param_1 != 0 {
        fn_29902c5b(*param_1, *param_1.add(1) as i32);
        fn_29904b62(*param_1 as *mut u8);
    }
}

/// `msofd:298d9b95` — inserisce o trova una chiave nella tabella hash.
pub unsafe fn fn_298d9b95(this: *mut u8, param_1: u32) -> *mut u8 {
    let cap = rd32(this, 4);
    let bucket = (param_1 >> 4) % cap;
    let mut base = rd32(this, 0) as *mut u8;
    if !base.is_null() {
        let mut node = rd32(base, bucket as usize * 4) as *mut u8;
        while !node.is_null() {
            if rd32(node, 8) == param_1 {
                return node.add(0xc);
            }
            node = rd32(node, 0) as *mut u8;
        }
    } else {
        fn_298d9242(this, cap, 1);
        base = rd32(this, 0) as *mut u8;
    }
    let node = fn_298d9e6b(this);
    wr32(node, 4, bucket);
    wr32(node, 8, param_1);
    let head = rd32(base, bucket as usize * 4);
    wr32(node, 0, head);
    wr32(base, bucket as usize * 4, node as usize as u32);
    node.add(0xc)
}

/// `msofd:2990acbb` — cerca l'ultimo slot con i flag dei due predicati.
pub unsafe fn fn_2990acbb(param_1: *mut u8) {
    wr32(param_1, 0x2a4, 0xffff_ffff);
    wr32(param_1, 0x2f0, 0xffff_ffff);
    let count = rd32(param_1, 0x1bc) as i32;
    let mut index = 0i32;
    while index < count {
        if fn_2990c5f0(param_1 as *const u8, index) != 0 {
            wr32(param_1, 0x2a4, index as u32);
        }
        if fn_2990c615(param_1 as *const u8, index) != 0 {
            wr32(param_1, 0x2f0, index as u32);
        }
        index = index.wrapping_add(1);
    }
}

/// `msofd:298df7c8` — azzera e inizializza `param_2` record da 0x38 byte.
pub unsafe fn fn_298df7c8(param_1: *mut u8, param_2: i32) {
    let bytes = (param_2 as u32).wrapping_mul(0x38) as usize;
    if bytes != 0 {
        std::ptr::write_bytes(param_1, 0, bytes);
    }
    let mut record = param_1;
    let mut left = param_2;
    while left != 0 {
        if !record.is_null() {
            wr32(record, 8, 0xffff_ffff);
            wr32(record, 0xc, 0xffff_ffff);
            local_1b53_qword(record, 0x18, 0);
            wr32(record, 0x10, 0xffff_ffff);
            local_1b53_qword(record, 0x20, MSOFD_1B53_QWORD_29949370);
            wr32(record, 0x30, 0xffff_ffff);
            local_1b53_vtable(record, core::ptr::addr_of!(VTABLE_29947834));
            local_1b53_qword(record, 0x28, MSOFD_1B53_QWORD_29949370);
        }
        record = record.add(0x38);
        left = left.wrapping_sub(1);
    }
}

/// `msofd:2992489e` — moltiplica un intero a 64 bit per 0.0001.
pub fn fn_2992489e(param_1: i64) -> f64 {
    param_1 as f64 * 0.0001
}

/// `msofd:2991daf3` — valore assoluto floating.
pub fn fn_2991daf3(param_1: f64) -> f64 {
    if param_1 < 0.0 {
        -param_1
    } else {
        param_1
    }
}

/// `msofd:299246c5` — confronto con tolleranza `1e-8`.
pub fn fn_299246c5(param_1: f64, param_2: f64) -> u32 {
    if param_2 <= 1e-8 + param_1 {
        (1e-8 + param_2 < param_1) as u32
    } else {
        0xffff_ffff
    }
}


// ---------------------------------------------------------------------------
// Lotto 1B-54: costruttori/copie con vtable, inizializzatori di globali,
// clear, tabella con contatore, record e logaritmo. I dati iniziali sono letti
// dal PE originale; le vtable restano marcatori statici e `float10` e' reso
// come `f64`, come nel lotto 1B-53.
// ---------------------------------------------------------------------------

static VTABLE_29940DA4: u8 = 0;
static VTABLE_29940F10: u8 = 0;
static VTABLE_29940F90: u8 = 0;
static VTABLE_29941010: u8 = 0;
static VTABLE_29941090: u8 = 0;
static VTABLE_29941298: u8 = 0;
static VTABLE_299412B0: u8 = 0;
static VTABLE_29948B50: u8 = 0;
static VTABLE_299495E4: u8 = 0;
static mut MSOFD_1B54_GLOBAL_299AE418: [u32; 2] = [0x00000000, 0x00000000];
static mut MSOFD_1B54_GLOBAL_299B2B58: [u32; 2] = [0x3f973f32, 0x00085000];
static mut MSOFD_1B54_GLOBAL_299B3388: [u32; 2] = [0x3bcd3b10, 0x3d0d3c4b];
static mut MSOFD_1B54_GLOBAL_299B37A0: [u32; 2] = [0x3c183ba4, 0x3d533c94];
static mut MSOFD_1B54_GLOBAL_299B5010: [u32; 2] = [0x31f331ce, 0x3232320c];
static mut MSOFD_1B54_GLOBAL_299B65A8: [u32; 2] = [0x3d2d3d11, 0x3d593d47];
static mut MSOFD_1B54_GLOBAL_299B69C8: [u32; 2] = [0x3ef13edf, 0x3f153f03];
static mut MSOFD_1B54_GLOBAL_299B6DE0: [u32; 2] = [0x38673855, 0x388b3879];
static mut MSOFD_1B54_GLOBAL_299B8440: [u32; 2] = [0x32633251, 0x32873275];
static mut MSOFD_1B54_GLOBAL_299B8868: [u32; 2] = [0x34413417, 0x345d344b];
static mut MSOFD_1B54_GLOBAL_299B8A80: [u32; 2] = [0x3e173e05, 0x3e3b3e29];
static mut MSOFD_1B54_GLOBAL_299B9290: [u32; 2] = [0x39943990, 0x399c3998];
static mut MSOFD_1B54_GLOBAL_299B9D20: [u32; 2] = [0x3f483f44, 0x3f503f4c];
static mut MSOFD_1B54_GLOBAL_299BE388: [u32; 2] = [0x358c3584, 0x359c3594];

/// Global VARIANT `299bbf20`: il decompilato usa i campi a `+0`, `+2` e `+8`;
/// la finestra PE letta e' di 0x20 byte.
static mut MSOFD_1B54_GLOBAL_299BBF20: [u8; 0x20] = [
    0x3c, 0x35, 0x40, 0x35, 0x44, 0x35, 0x48, 0x35, 0x4c, 0x35, 0x50, 0x35, 0x54, 0x35, 0x58, 0x35, 0x5c, 0x35, 0x60, 0x35, 0x64, 0x35, 0x68, 0x35, 0x6c, 0x35, 0x70, 0x35, 0x74, 0x35, 0x78, 0x35,
];

/// Global `299bdb20`: la finestra letta dal PE e' di `0x100` byte; il codice
/// tradotto usa solo i contatori a `+8` e `+0xc`, entrambi dentro la finestra.
static mut MSOFD_1B54_GLOBAL_299BDB20: [u8; 0x100] = [
    0x84, 0x36, 0x94, 0x36, 0x98, 0x36, 0xa0, 0x36, 0xb8, 0x36, 0xcc, 0x36, 0xdc, 0x36, 0xe0, 0x36,
    0xf0, 0x36, 0x0c, 0x37, 0x14, 0x37, 0x20, 0x37, 0x3c, 0x37, 0x44, 0x37, 0x50, 0x37, 0x58, 0x37,
    0x88, 0x37, 0x94, 0x37, 0x9c, 0x37, 0xa8, 0x37, 0xb0, 0x37, 0xe0, 0x37, 0xec, 0x37, 0xf4, 0x37,
    0x00, 0x38, 0x08, 0x38, 0x38, 0x38, 0x44, 0x38, 0x4c, 0x38, 0x58, 0x38, 0x74, 0x38, 0x80, 0x38,
    0x88, 0x38, 0xb8, 0x38, 0xc4, 0x38, 0xcc, 0x38, 0xd8, 0x38, 0xe0, 0x38, 0xfc, 0x38, 0x18, 0x39,
    0x24, 0x39, 0x2c, 0x39, 0x38, 0x39, 0x54, 0x39, 0x60, 0x39, 0x68, 0x39, 0x7c, 0x39, 0x94, 0x39,
    0xa8, 0x39, 0xb4, 0x39, 0xbc, 0x39, 0xc8, 0x39, 0xd0, 0x39, 0x00, 0x3a, 0x0c, 0x3a, 0x14, 0x3a,
    0x20, 0x3a, 0x3c, 0x3a, 0x48, 0x3a, 0x64, 0x3a, 0x70, 0x3a, 0x8c, 0x3a, 0x98, 0x3a, 0xb4, 0x3a,
    0xbc, 0x3a, 0xc8, 0x3a, 0xe4, 0x3a, 0xec, 0x3a, 0xf4, 0x3a, 0xfc, 0x3a, 0x04, 0x3b, 0x10, 0x3b,
    0x2c, 0x3b, 0x34, 0x3b, 0x3c, 0x3b, 0x48, 0x3b, 0x64, 0x3b, 0x70, 0x3b, 0x8c, 0x3b, 0x98, 0x3b,
    0xb4, 0x3b, 0xc0, 0x3b, 0xdc, 0x3b, 0xe4, 0x3b, 0xec, 0x3b, 0xf8, 0x3b, 0x00, 0x3c, 0x14, 0x3c,
    0x1c, 0x3c, 0x24, 0x3c, 0x48, 0x3c, 0x54, 0x3c, 0x5c, 0x3c, 0x68, 0x3c, 0x84, 0x3c, 0x8c, 0x3c,
    0x98, 0x3c, 0xa0, 0x3c, 0xb4, 0x3c, 0xbc, 0x3c, 0xe0, 0x3c, 0xec, 0x3c, 0xf4, 0x3c, 0x00, 0x3d,
    0x08, 0x3d, 0x1c, 0x3d, 0x24, 0x3d, 0x2c, 0x3d, 0x50, 0x3d, 0x5c, 0x3d, 0x64, 0x3d, 0x70, 0x3d,
    0x8c, 0x3d, 0x94, 0x3d, 0xa0, 0x3d, 0xbc, 0x3d, 0xc8, 0x3d, 0xe4, 0x3d, 0xec, 0x3d, 0xf4, 0x3d,
    0xfc, 0x3d, 0x04, 0x3e, 0x0c, 0x3e, 0x14, 0x3e, 0x20, 0x3e, 0x3c, 0x3e, 0x48, 0x3e, 0x50, 0x3e,
];

static MSOFD_1B54_TEMPLATE_299AE210: [u8; 0x204] = [0; 0x204];

static MSOFD_1B54_RECORD_299496E0: [u8; 0x48] = [
    0x52, 0xf7, 0x41, 0x43, 0x43, 0x54, 0x00, 0x00, 0x00, 0x68, 0x61, 0x63, 0x63, 0x74, 0x00, 0x04,
    0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x61, 0x73, 0x74, 0x00, 0x04,
    0x00, 0x04, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x61, 0x74, 0x00, 0x04, 0x00,
    0x04, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0x00, 0x73, 0x7a, 0x41, 0x6c, 0x73, 0x00,
    0x0a, 0x00, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00,
];

static MSOFD_1B54_RECORD_2994E08C: [u8; 0x48] = [
    0x52, 0xf7, 0x41, 0x43, 0x43, 0x54, 0x00, 0x00, 0x00, 0x41, 0x73, 0x74, 0x54, 0x79, 0x70, 0x65,
    0x4e, 0x61, 0x6d, 0x65, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x03,
    0x00, 0x61, 0x73, 0x74, 0x00, 0x61, 0x74, 0x00, 0x73, 0x7a, 0x46, 0x75, 0x6c, 0x6c, 0x00, 0x00,
    0x00, 0x4e, 0x6f, 0x44, 0x75, 0x70, 0x65, 0x73, 0x4f, 0x6e, 0x41, 0x64, 0x64, 0x72, 0x00, 0x01,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];

static MSOFD_1B54_RECORD_2994E0D4: [u8; 0x48] = [
    0x00, 0x01, 0x00, 0x68, 0x61, 0x64, 0x64, 0x72, 0x00, 0x01, 0x00, 0x50, 0x72, 0x69, 0x6d, 0x61,
    0x72, 0x79, 0x4b, 0x65, 0x79, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x01, 0x00, 0x68, 0x61, 0x63, 0x63, 0x74, 0x00, 0x00, 0x00, 0x53, 0x75, 0x70, 0x65, 0x72, 0x54,
    0x79, 0x70, 0x65, 0x4e, 0x61, 0x6d, 0x65, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x02, 0x00, 0x61, 0x73, 0x74, 0x00,
];

static VTABLE_29940E90: u8 = 0;
static VTABLE_29949664: u8 = 0;
static VTABLE_29941334: u8 = 0;
static VTABLE_2994117C: u8 = 0;

/// Tabella PE `2999b150`: 61 record da tre dword (chiave, puntatore, flag).
const MSOFD_1B56_TABLE_2999B150: [u32; 183] = [
    0xffff_f060, 0x299a_5d70, 0x2999_aaf0, 0xffff_f05f, 0x299a_5d7c, 0x2999_ab10, 0xffff_f05e, 0x299a_5d88,
    0x2999_ab30, 0xffff_f05d, 0x299a_5d90, 0x2999_ab50, 0x0000_0000, 0x299b_dd6c, 0x0000_0000, 0xffff_f05b,
    0x299a_5da0, 0x2999_ab70, 0xffff_f05a, 0x299a_5da8, 0x2999_ab90, 0xffff_f059, 0x299a_5db0, 0x0000_0000,
    0xffff_f058, 0x299a_5dc0, 0x2999_abb0, 0xffff_f057, 0x299a_5dcc, 0x2999_abd0, 0xffff_f056, 0x299a_5dd8,
    0x2999_abf0, 0xffff_f055, 0x299a_5de4, 0x2999_ac10, 0xffff_f054, 0x299a_5dfc, 0x2999_ac30, 0xffff_f053,
    0x299a_5e04, 0x2999_ac50, 0xffff_f052, 0x299a_5e0c, 0x2999_ac70, 0xffff_f051, 0x299a_5e18, 0x2999_ac90,
    0xffff_f050, 0x299a_5e30, 0x2999_acb0, 0xffff_f04f, 0x299a_5e3c, 0x2999_acd0, 0xffff_f04e, 0x299a_5e44,
    0x2999_acf0, 0xffff_f04d, 0x299a_5e4c, 0x2999_ad10, 0xffff_f04c, 0x299a_5e54, 0x2999_ad30, 0xffff_f04b,
    0x299a_5e60, 0x2999_ad50, 0xffff_f04a, 0x299a_5e68, 0x2999_ad70, 0xffff_f049, 0x299a_5e74, 0x2999_ad90,
    0xffff_f048, 0x299a_5e88, 0x2999_adb0, 0xffff_f047, 0x299a_5e9c, 0x2999_add0, 0xffff_f046, 0x299a_5ea8,
    0x2999_adf0, 0xffff_f045, 0x299a_5eb8, 0x2999_ae10, 0xffff_f044, 0x299a_5ed0, 0x2999_ae30, 0xffff_f043,
    0x299a_5ed8, 0x0000_0000, 0xffff_f042, 0x299a_5eec, 0x2999_ae50, 0xffff_f041, 0x299a_5ef4, 0x2999_ae70,
    0xffff_f040, 0x299a_5efc, 0x0000_0000, 0xffff_f03f, 0x299a_5f04, 0x2999_ae90, 0xffff_f03e, 0x299a_5f10,
    0x2999_aeb0, 0xffff_f03d, 0x299a_5f1c, 0x2999_aed0, 0xffff_f03c, 0x299a_5f24, 0x2999_aef0, 0xffff_f03b,
    0x299a_5f2c, 0x0000_0000, 0xffff_f03a, 0x299a_5f3c, 0x0000_0000, 0xffff_f039, 0x299a_5f4c, 0x0000_0000,
    0xffff_f038, 0x299a_5f60, 0x0000_0000, 0xffff_f037, 0x299a_5f74, 0x2999_af10, 0xffff_f036, 0x299a_5f80,
    0x0000_0000, 0xffff_f035, 0x299a_5f8c, 0x2999_af30, 0xffff_f034, 0x299a_5fa0, 0x2999_af50, 0xffff_f033,
    0x299a_5fa8, 0x2999_af70, 0xffff_f032, 0x299a_5fb8, 0x2999_af90, 0xffff_f031, 0x299a_5fc8, 0x2999_afb0,
    0xffff_f030, 0x299a_5fd0, 0x0000_0000, 0xffff_f02f, 0x299a_5fe8, 0x2999_afd0, 0xffff_f02e, 0x299a_5ff4,
    0x2999_aff0, 0xffff_f02d, 0x299a_6000, 0x2999_b010, 0xffff_f02c, 0x299a_6010, 0x2999_b030, 0xffff_f02b,
    0x299a_601c, 0x2999_b050, 0xffff_f02a, 0x299a_6028, 0x2999_b070, 0xffff_f029, 0x299a_6034, 0x2999_b090,
    0xffff_f028, 0x299a_603c, 0x0000_0000, 0xffff_f027, 0x299a_6048, 0x2999_b0b0, 0xffff_f026, 0x299a_6054,
    0x2999_b0d0, 0xffff_f025, 0x299a_6060, 0x2999_b0f0, 0xffff_f024, 0x299a_6068, 0x2999_b110,
];
const MSOFD_1B55_QWORD_29949368: u64 = 0x54b249ad2594c37d;
static mut MSOFD_1B55_GLOBAL_299BD1D0: [u8; 0x40] = [
    0x40, 0x35, 0x44, 0x35, 0x48, 0x35, 0x4c, 0x35, 0x50, 0x35, 0x64, 0x35, 0x74, 0x35, 0x78, 0x35,
    0x80, 0x35, 0x98, 0x35, 0xb0, 0x35, 0xb4, 0x35, 0xb8, 0x35, 0xbc, 0x35, 0xc0, 0x35, 0xd4, 0x35,
    0xe4, 0x35, 0xe8, 0x35, 0xf0, 0x35, 0x08, 0x36, 0x0c, 0x36, 0x10, 0x36, 0x14, 0x36, 0x18, 0x36,
    0x2c, 0x36, 0x3c, 0x36, 0x40, 0x36, 0x48, 0x36, 0x60, 0x36, 0x78, 0x36, 0x7c, 0x36, 0x80, 0x36,
];
static mut MSOFD_1B55_GLOBAL_299BB7F0: [u8; 0x40] = [
    0x90, 0x36, 0x94, 0x36, 0x98, 0x36, 0x9c, 0x36, 0xa0, 0x36, 0xa4, 0x36, 0xa8, 0x36, 0xac, 0x36,
    0xb0, 0x36, 0xb4, 0x36, 0xb8, 0x36, 0xbc, 0x36, 0xc0, 0x36, 0xc4, 0x36, 0xc8, 0x36, 0xcc, 0x36,
    0xd0, 0x36, 0xd4, 0x36, 0xd8, 0x36, 0xdc, 0x36, 0xe0, 0x36, 0xe4, 0x36, 0xe8, 0x36, 0xec, 0x36,
    0xf0, 0x36, 0xf4, 0x36, 0xf8, 0x36, 0xfc, 0x36, 0x00, 0x37, 0x04, 0x37, 0x08, 0x37, 0x0c, 0x37,
];
static mut MSOFD_1B54_TABLE_29999AEC: [u32; 429] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff05f,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff05e,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff05d,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff05b,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff05a,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff059,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff058,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff057,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff056,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff055,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff054,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff053,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff052,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff051,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff050,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff04f,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff04e,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff04d,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff04c,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff04b,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff04a,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff049,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff048,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff047,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff046,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff045,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff044,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff043,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff042,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff041,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff040,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff03f,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff03e,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff03d,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff03c,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff03b,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff03a,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff039,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff038,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff037,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff036,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff035,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff034,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff033,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff032,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff031,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff030,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff02f,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff02e,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff02d,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff02c,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff02b,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff02a,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff029,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff028,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff027,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff026,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xfffff025,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xffffffff,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000001,
    0x00430041, 0x00540043,
];


/// Copia `count` dword da un offset all'altro.
unsafe fn local_1b54_copy_dwords(
    this: *mut u8,
    source: *const u8,
    dst_offset: usize,
    src_offset: usize,
    count: usize,
) {
    for index in 0..count {
        wr32(this, dst_offset + index * 4, rd32(source, src_offset + index * 4));
    }
}

/// `msofd:298080d4` — inizializza il template 299ae210 e la vtable 29940da4.
pub unsafe fn fn_298080d4(this: *mut u8) -> *mut u8 {
    fn_298fc44c(this.add(8));
    wr32(this, 0x214, 0);
    std::ptr::write_bytes(this.add(0x14), 0, 0x1fc);
    (this.add(0x210) as *mut u16).write_unaligned(0);
    *this.add(0x212) = 0;
    wr32(this, 0x21c, 0);
    wr32(this, 0x218, 0);
    wr32(this, 0x220, 0);
    local_1b53_vtable(this, core::ptr::addr_of!(VTABLE_29940DA4));
    wr32(this, 0x228, 0);
    std::ptr::copy_nonoverlapping(
        core::ptr::addr_of!(MSOFD_1B54_TEMPLATE_299AE210) as *const u8,
        this.add(0x14),
        0x204,
    );
    wr32(this, 0x10, 0xffff_ffff);
    wr32(this, 0x21c, 0);
    wr32(this, 0x218, 0);
    wr32(this, 0x220, 0);
    this
}

/// `msofd:2980867f` — copia l'oggetto e installa la vtable 29940da4.
pub unsafe fn fn_2980867f(this: *mut u8, param_1: *const u8) {
    wr32(this, 8, rd32(param_1, 8));
    wr32(this, 0xc, rd32(param_1, 0xc));
    wr32(this, 0x10, rd32(param_1, 0x10));
    local_1b54_copy_dwords(this, param_1, 0x14, 0x14, 0x81);
    wr32(this, 0x218, rd32(param_1, 0x218));
    wr32(this, 0x21c, rd32(param_1, 0x21c));
    wr32(this, 0x220, rd32(param_1, 0x220));
    wr32(this, 0x228, rd32(param_1, 0x228));
    local_1b53_vtable(this, core::ptr::addr_of!(VTABLE_29940DA4));
}

/// `msofd:29808865` — copia l'oggetto e installa la vtable 29940f10.
pub unsafe fn fn_29808865(this: *mut u8, param_1: *const u8) {
    wr32(this, 8, rd32(param_1, 8));
    wr32(this, 0xc, rd32(param_1, 0xc));
    wr32(this, 0x10, rd32(param_1, 0x10));
    local_1b54_copy_dwords(this, param_1, 0x14, 0x14, 0x81);
    wr32(this, 0x218, rd32(param_1, 0x218));
    wr32(this, 0x21c, rd32(param_1, 0x21c));
    wr32(this, 0x220, rd32(param_1, 0x220));
    let tail = rd32(param_1, 0x228);
    local_1b53_qword(this, 0x238, 0);
    wr32(this, 0x244, 0xffff_ffff);
    wr32(this, 0x240, 0xffff_ffff);
    wr32(this, 0x228, tail);
    local_1b53_qword(this, 0x230, 0);
    local_1b53_vtable(this, core::ptr::addr_of!(VTABLE_29940F10));
}

/// `msofd:29808a69` — copia l'oggetto e installa la vtable 29940f90.
pub unsafe fn fn_29808a69(this: *mut u8, param_1: *const u8) {
    wr32(this, 8, rd32(param_1, 8));
    wr32(this, 0xc, rd32(param_1, 0xc));
    wr32(this, 0x10, rd32(param_1, 0x10));
    local_1b54_copy_dwords(this, param_1, 0x14, 0x14, 0x81);
    wr32(this, 0x218, rd32(param_1, 0x218));
    wr32(this, 0x21c, rd32(param_1, 0x21c));
    wr32(this, 0x220, rd32(param_1, 0x220));
    let tail = rd32(param_1, 0x228);
    wr32(this, 0x230, 0xffff_ffff);
    wr32(this, 0x234, 0xffff_ffff);
    wr32(this, 0x228, tail);
    local_1b53_vtable(this, core::ptr::addr_of!(VTABLE_29940F90));
}

/// `msofd:29808bb3` — copia l'oggetto e installa la vtable 29941010.
pub unsafe fn fn_29808bb3(this: *mut u8, param_1: *const u8) {
    wr32(this, 8, rd32(param_1, 8));
    wr32(this, 0xc, rd32(param_1, 0xc));
    wr32(this, 0x10, rd32(param_1, 0x10));
    local_1b54_copy_dwords(this, param_1, 0x14, 0x14, 0x81);
    wr32(this, 0x218, rd32(param_1, 0x218));
    wr32(this, 0x21c, rd32(param_1, 0x21c));
    wr32(this, 0x220, rd32(param_1, 0x220));
    let tail = rd32(param_1, 0x228);
    wr32(this, 0x230, 0xffff_ffff);
    wr32(this, 0x228, tail);
    local_1b53_vtable(this, core::ptr::addr_of!(VTABLE_29941010));
}

/// `msofd:29808c9f` — copia l'oggetto e installa la vtable 29941090.
pub unsafe fn fn_29808c9f(this: *mut u8, param_1: *const u8) {
    wr32(this, 8, rd32(param_1, 8));
    wr32(this, 0xc, rd32(param_1, 0xc));
    wr32(this, 0x10, rd32(param_1, 0x10));
    local_1b54_copy_dwords(this, param_1, 0x14, 0x14, 0x81);
    wr32(this, 0x218, rd32(param_1, 0x218));
    wr32(this, 0x21c, rd32(param_1, 0x21c));
    wr32(this, 0x220, rd32(param_1, 0x220));
    let tail = rd32(param_1, 0x228);
    wr32(this, 0x230, 0);
    wr32(this, 0x228, tail);
    local_1b53_vtable(this, core::ptr::addr_of!(VTABLE_29941090));
}

/// `msofd:298137ac` — costruttore con vtable 29941298 e campi -1/0.
pub unsafe fn fn_298137ac(this: *mut u8) -> *mut u8 {
    fn_2980c2b9(this);
    wr32(this, 0x24, 0xffff_ffff);
    wr32(this, 0x30, 0xffff_ffff);
    wr32(this, 0x34, 0xffff_ffff);
    wr32(this, 0x20, 0);
    wr32(this, 0x2c, 0);
    wr32(this, 0x28, 0);
    local_1b53_vtable(this, core::ptr::addr_of!(VTABLE_29941298));
    this
}

/// `msofd:2981380b` — costruttore con vtable 299412b0 e qword 299411d0.
pub unsafe fn fn_2981380b(this: *mut u8) -> *mut u8 {
    fn_2980c2b9(this);
    wr32(this, 0x24, 0xffff_ffff);
    wr32(this, 0x30, 0xffff_ffff);
    wr32(this, 0x34, 0xffff_ffff);
    local_1b53_vtable(this, core::ptr::addr_of!(VTABLE_299412B0));
    wr32(this, 0x20, 0);
    wr32(this, 0x28, 0);
    wr32(this, 0x2c, 0);
    local_1b53_qword(this, 0x38, MSOFD_1B53_QWORD_29949370);
    wr32(this, 0x40, 0);
    this
}

/// `msofd:29904b8c` — costruttore con vtable 29948b50.
pub unsafe fn fn_29904b8c(this: *mut u8, param_1: u32) -> *mut u8 {
    fn_2981b090(this, param_1);
    wr32(this, 0xc, 0);
    wr32(this, 0x10, 0);
    local_1b53_vtable(this, core::ptr::addr_of!(VTABLE_29948B50));
    this
}

/// `msofd:29922438` — costruttore con vtable 299495e4.
pub unsafe fn fn_29922438(this: *mut u8) -> *mut u8 {
    fn_2981b080(this);
    wr32(this, 0xc, 0);
    wr32(this, 0x10, 0);
    local_1b53_vtable(this, core::ptr::addr_of!(VTABLE_299495E4));
    this
}

/// `msofd:29922935` — copia campi e installa la vtable 299495a8.
pub unsafe fn fn_29922935(this: *mut u8, param_1: *const u8) {
    wr32(this, 8, rd32(param_1, 8));
    local_1b53_qword(this, 0x10, (param_1.add(0x10) as *const u64).read_unaligned());
    local_1b53_qword(this, 0x18, (param_1.add(0x18) as *const u64).read_unaligned());
    local_1b53_qword(this, 0x20, (param_1.add(0x20) as *const u64).read_unaligned());
    local_1b53_qword(this, 0x28, (param_1.add(0x28) as *const u64).read_unaligned());
    wr32(this, 0x30, rd32(param_1, 0x30));
    wr32(this, 0x38, rd32(param_1, 0x38));
    wr32(this, 0x3c, rd32(param_1, 0x3c));
    wr32(this, 0x40, rd32(param_1, 0x40));
    wr32(this, 0x48, rd32(param_1, 0x48));
    wr32(this, 0x4c, rd32(param_1, 0x4c));
    wr32(this, 0x50, rd32(param_1, 0x50));
    wr32(this, 0x58, rd32(param_1, 0x58));
    wr32(this, 0x5c, rd32(param_1, 0x5c));
    wr32(this, 0x60, rd32(param_1, 0x60));
    wr32(this, 0x68, rd32(param_1, 0x68));
    wr32(this, 0x6c, rd32(param_1, 0x6c));
    wr32(this, 0x70, rd32(param_1, 0x70));
    wr32(this, 0x78, rd32(param_1, 0x78));
    wr32(this, 0x7c, rd32(param_1, 0x7c));
    wr32(this, 0x80, rd32(param_1, 0x80));
    local_1b53_qword(this, 0x88, (param_1.add(0x88) as *const u64).read_unaligned());
    local_1b53_qword(this, 0x90, (param_1.add(0x90) as *const u64).read_unaligned());
    wr32(this, 0x98, rd32(param_1, 0x98));
    wr32(this, 0x9c, rd32(param_1, 0x9c));
    wr32(this, 0xa0, rd32(param_1, 0xa0));
    wr32(this, 0xa8, rd32(param_1, 0xa8));
    wr32(this, 0xac, rd32(param_1, 0xac));
    wr32(this, 0xb0, rd32(param_1, 0xb0));
    local_1b53_vtable(this, core::ptr::addr_of!(VTABLE_299495A8));
}
/// `msofd:2980a900` — azzera il global `299ae418`.
pub unsafe fn fn_2980a900() {
    fn_298fc44c(core::ptr::addr_of_mut!(MSOFD_1B54_GLOBAL_299AE418) as *mut u8);
}

/// `msofd:2981bdf6` — azzera il global `299b2b58`.
pub unsafe fn fn_2981bdf6() {
    fn_298fc44c(core::ptr::addr_of_mut!(MSOFD_1B54_GLOBAL_299B2B58) as *mut u8);
}

/// `msofd:2982f362` — azzera il global `299b3388`.
pub unsafe fn fn_2982f362() {
    fn_298fc44c(core::ptr::addr_of_mut!(MSOFD_1B54_GLOBAL_299B3388) as *mut u8);
}

/// `msofd:298384e0` — azzera il global `299b37a0`.
pub unsafe fn fn_298384e0() {
    fn_298fc44c(core::ptr::addr_of_mut!(MSOFD_1B54_GLOBAL_299B37A0) as *mut u8);
}

/// `msofd:298622fc` — azzera il global `299b5010`.
pub unsafe fn fn_298622fc() {
    fn_298fc44c(core::ptr::addr_of_mut!(MSOFD_1B54_GLOBAL_299B5010) as *mut u8);
}

/// `msofd:2988fa6c` — azzera il global `299b65a8`.
pub unsafe fn fn_2988fa6c() {
    fn_298fc44c(core::ptr::addr_of_mut!(MSOFD_1B54_GLOBAL_299B65A8) as *mut u8);
}

/// `msofd:2989ad23` — azzera il global `299b69c8`.
pub unsafe fn fn_2989ad23() {
    fn_298fc44c(core::ptr::addr_of_mut!(MSOFD_1B54_GLOBAL_299B69C8) as *mut u8);
}

/// `msofd:298a545d` — azzera il global `299b6de0`.
pub unsafe fn fn_298a545d() {
    fn_298fc44c(core::ptr::addr_of_mut!(MSOFD_1B54_GLOBAL_299B6DE0) as *mut u8);
}

/// `msofd:298c9aad` — azzera il global `299b8440`.
pub unsafe fn fn_298c9aad() {
    fn_298fc44c(core::ptr::addr_of_mut!(MSOFD_1B54_GLOBAL_299B8440) as *mut u8);
}

/// `msofd:298db06e` — azzera il global `299b8868`.
pub unsafe fn fn_298db06e() {
    fn_298fc44c(core::ptr::addr_of_mut!(MSOFD_1B54_GLOBAL_299B8868) as *mut u8);
}

/// `msofd:298e0f3d` — azzera il global `299b8a80`.
pub unsafe fn fn_298e0f3d() {
    fn_298fc44c(core::ptr::addr_of_mut!(MSOFD_1B54_GLOBAL_299B8A80) as *mut u8);
}

/// `msofd:298e85ce` — azzera il global `299b9290`.
pub unsafe fn fn_298e85ce() {
    fn_298fc44c(core::ptr::addr_of_mut!(MSOFD_1B54_GLOBAL_299B9290) as *mut u8);
}

/// `msofd:298f7ed3` — azzera il global `299b9d20`.
pub unsafe fn fn_298f7ed3() {
    fn_298fc44c(core::ptr::addr_of_mut!(MSOFD_1B54_GLOBAL_299B9D20) as *mut u8);
}

/// `msofd:29924c65` — azzera il global `299be388`.
pub unsafe fn fn_29924c65() {
    fn_298fc44c(core::ptr::addr_of_mut!(MSOFD_1B54_GLOBAL_299BE388) as *mut u8);
}


/// `msofd:2981bc9b` — seleziona il record per i codici 300, 301 e 302.
pub unsafe fn fn_2981bc9b(this: *mut u8, param_1: i32) -> u32 {
    let record = match param_1 {
        300 => core::ptr::addr_of!(MSOFD_1B54_RECORD_299496E0) as *const u8,
        0x12d => core::ptr::addr_of!(MSOFD_1B54_RECORD_2994E08C) as *const u8,
        0x12e => core::ptr::addr_of!(MSOFD_1B54_RECORD_2994E0D4) as *const u8,
        _ => return 0,
    };
    wr32(this, 0xc, record as usize as u32);
    wr32(this, 0, param_1 as u32);
    wr32(this, 0x10, record as usize as u32);
    1
}

/// `msofd:2990636c` — azzera due word e un dword nei globali 299bbf20/22/28.
pub unsafe fn fn_2990636c() {
    let base = core::ptr::addr_of_mut!(MSOFD_1B54_GLOBAL_299BBF20) as *mut u8;
    (base as *mut u16).write_unaligned(0);
    (base.add(2) as *mut u16).write_unaligned(0);
    (base.add(8) as *mut u32).write_unaligned(0);
}

/// `msofd:2990c34c` — decrementa il contatore della tabella 29999af4.
pub unsafe fn fn_2990c34c(param_1: i32) {
    if param_1 > -0xfdd && param_1 < -3999 {
        let index = (-4000i32).wrapping_sub(param_1) as usize * 7;
        let table = core::ptr::addr_of_mut!(MSOFD_1B54_TABLE_29999AEC) as *mut u32;
        let slot = table.add(2 + index);
        slot.write_unaligned(slot.read_unaligned().wrapping_sub(1));
    }
}

/// `msofd:2991db3f` — logaritmo naturale per argomenti positivi.
pub fn fn_2991db3f(param_1: f64) -> f64 {
    if 0.0 < param_1 {
        0.6931471805599453 * param_1.log2()
    } else {
        0.0
    }
}

/// `msofd:299245b1` — restituisce il puntatore al global 299bdb20.
pub unsafe fn fn_299245b1() -> *mut u8 {
    core::ptr::addr_of_mut!(MSOFD_1B54_GLOBAL_299BDB20) as *mut u8
}

// ---------------------------------------------------------------------------
// Lotto 1B-55: costruttori, distruttori, ricerche, allocatori, record e shim
// CRT. I dati PE sono incorporati; le vtable restano marcatori statici.
// ---------------------------------------------------------------------------

/// `msofd:2991d604` — inizializza il global `299bd1d0`.
pub unsafe fn fn_2991d604() {
    fn_29922438(core::ptr::addr_of_mut!(MSOFD_1B55_GLOBAL_299BD1D0) as *mut u8);
}

/// `msofd:29904ac3` — inizializza il global `299bb7f0` con valore zero.
pub unsafe fn fn_29904ac3() {
    fn_29904b8c(
        core::ptr::addr_of_mut!(MSOFD_1B55_GLOBAL_299BB7F0) as *mut u8,
        0,
    );
}

/// `msofd:299243cb` — installa la vtable `29949664` e decrementa il contatore
/// globale.
pub unsafe fn fn_299243cb(param_1: *mut u8) {
    local_1b53_vtable(param_1, core::ptr::addr_of!(VTABLE_29949664));
    let base = fn_299245b1();
    let count = rd32(base, 8).wrapping_sub(1);
    wr32(base, 8, count);
}

/// `msofd:29904d2c` — `S_FALSE` se entrambi i contatori globali sono zero,
/// altrimenti `S_OK`.
pub unsafe fn fn_29904d2c() -> u32 {
    let base = fn_299245b1();
    if rd32(base, 8) == 0 && rd32(base, 0xc) == 0 {
        0
    } else {
        1
    }
}

/// `msofd:29814a9b` — sposta il nodo in testa e libera la lista quando il
/// contatore arriva a zero.
pub unsafe fn fn_29814a9b(this: *mut u8, param_1: *mut u8) {
    wr32(param_1, 0, rd32(this, 0xc));
    let count = rd32(this, 8).wrapping_sub(1);
    wr32(this, 8, count);
    wr32(this, 0xc, param_1 as usize as u32);
    if count == 0 {
        fn_298141ea(this);
    }
}

/// `msofd:29813908` — inizializza il tipo 7 e il double passato sullo stack.
pub unsafe fn fn_29813908(param_1: *mut u8, param_2: f64) -> *mut u8 {
    (param_1 as *mut u16).write_unaligned(7);
    (param_1.add(8) as *mut f64).write_unaligned(param_2);
    param_1
}

/// `msofd:2981b294` — distruttore virtuale con vtable `29941424`.
pub unsafe fn fn_2981b294(this: *mut u8, param_1: u8) -> *mut u8 {
    fn_2981b2b0(this);
    if param_1 & 1 != 0 {
        fn_29904b62(this);
    }
    this
}

/// `msofd:2990432d` — reinizializza l'oggetto e copia una stringa wide di 41
/// caratteri.
pub unsafe fn fn_2990432d(this: *mut u8, param_1: *const u16) {
    fn_299042f1(this);
    fn_29924631(rd32(this, 0x10) as *mut u16, param_1, 0x29);
}

/// `msofd:298df446` — copia il record `param_2` con passo `0x38`.
pub unsafe fn fn_298df446(this: *mut u8, param_1: *mut u8, param_2: i32) -> *mut u8 {
    let source = (rd32(this, 0) as usize)
        .wrapping_add((param_2 as usize).wrapping_mul(0x38)) as *const u8;
    fn_298df63b(param_1, source);
    param_1
}

/// `msofd:29922475` — copia il record `param_2` con passo `0xb8`.
pub unsafe fn fn_29922475(this: *mut u8, param_1: *mut u8, param_2: i32) -> *mut u8 {
    let source = (rd32(this, 0) as usize)
        .wrapping_add((param_2 as usize).wrapping_mul(0xb8)) as *const u8;
    fn_29922935(param_1, source);
    param_1
}

/// `msofd:29817e49` — decrementa il riferimento e libera l'oggetto a zero.
pub unsafe fn fn_29817e49(param_1: *mut u8) -> u32 {
    let count = rd32(param_1, 4).wrapping_sub(1);
    wr32(param_1, 4, count);
    let mut result = rd32(param_1, 4);
    if count == 0 {
        fn_29817de8(param_1);
        fn_29904b62(param_1);
        result = 0;
    }
    result
}

/// `msofd:299119a9` — cerca un nome nella tabella a `+0x248`.
pub unsafe fn fn_299119a9(this: *mut u8, param_1: *const u16) -> u32 {
    let base = (rd32(this, 0) as usize).wrapping_add(0x248) as *mut u8;
    let found = fn_298fa26e(base, param_1, this.add(4) as *mut i32);
    wr32(this, 8, found as u32);
    (if found != 0 { 0x7ff5_ec70u32 } else { 0u32 }).wrapping_add(0x800a_1390u32)
}

/// `msofd:29911e69` — cerca un nome nella tabella a `+0x2c` dell'oggetto
/// secondario.
pub unsafe fn fn_29911e69(this: *mut u8, param_1: *const u16) -> u32 {
    let owner = rd32(this, 0) as *const u8;
    let base = (rd32(owner, 8) as usize).wrapping_add(0x2c) as *mut u8;
    let found = fn_298fa0a5(base, param_1, this.add(4) as *mut i32);
    wr32(this, 8, found as u32);
    (if found != 0 { 0x7ff5_ec70u32 } else { 0u32 }).wrapping_add(0x800a_1390u32)
}

/// `msofd:298770e0` — costruttore con vtable `29940e90`.
pub unsafe fn fn_298770e0(param_1: *mut u8) -> *mut u8 {
    fn_298080d4(param_1);
    wr32(param_1, 0x244, 0xffff_ffff);
    wr32(param_1, 0x240, 0xffff_ffff);
    local_1b53_qword(param_1, 0x238, 0);
    local_1b53_vtable(param_1, core::ptr::addr_of!(VTABLE_29940E90));
    local_1b53_qword(param_1, 0x230, 0);
    param_1
}

/// `msofd:298d900a` — costruttore con vtable `29940f10`.
pub unsafe fn fn_298d900a(param_1: *mut u8) -> *mut u8 {
    fn_298080d4(param_1);
    wr32(param_1, 0x244, 0xffff_ffff);
    wr32(param_1, 0x240, 0xffff_ffff);
    local_1b53_qword(param_1, 0x238, 0);
    local_1b53_vtable(param_1, core::ptr::addr_of!(VTABLE_29940F10));
    local_1b53_qword(param_1, 0x230, 0);
    param_1
}

/// `msofd:299044f8` — cerca un codice nei trenta slot e memorizza l'indice.
pub unsafe fn fn_299044f8(this: *mut u8, param_1: i32, param_2: u32) {
    let base = rd32(this, 0x10) as *mut u8;
    let mut index = -1i32;
    let mut slot = base.add(0x68) as *mut i32;
    for candidate in 0..0x1e {
        if slot.read_unaligned() == param_1 {
            index = candidate;
            break;
        }
        slot = slot.add(3);
    }
    wr32(base, 0x5c, index as u32);
    wr32(base, 0x60, param_2);
}

/// `msofd:29808649` — costruttore con vtable `29940e90` e campi finali.
pub unsafe fn fn_29808649(this: *mut u8, param_1: *const u8) -> *mut u8 {
    fn_2980867f(this, param_1);
    wr32(this, 0x244, 0xffff_ffff);
    wr32(this, 0x240, 0xffff_ffff);
    local_1b53_qword(this, 0x238, 0);
    local_1b53_vtable(this, core::ptr::addr_of!(VTABLE_29940E90));
    local_1b53_qword(this, 0x230, 0);
    this
}

/// `msofd:29900a62` — copia `param_2` byte nel buffer interno a `+0x278`.
pub unsafe fn fn_29900a62(this: *mut u8, param_1: *const u8, param_2: u32) -> u32 {
    let destination = if param_2.wrapping_add(2) < 0x401 {
        this.add(0x278)
    } else {
        core::ptr::null_mut()
    };
    if destination.is_null() {
        return 0;
    }
    for index in 0..param_2 as usize {
        *destination.add(index) = *param_1.add(index);
    }
    0
}

/// `msofd:29924393` — costruttore con vtable `29949664` e quattro record.
pub unsafe fn fn_29924393(param_1: *mut u8) -> *mut u8 {
    local_1b53_vtable(param_1, core::ptr::addr_of!(VTABLE_29949664));
    let base = fn_299245b1();
    wr32(base, 8, rd32(base, 8).wrapping_add(1));
    wr32(param_1, 4, 0);
    for record in 0..4usize {
        let slot = param_1.add(8 + record * 0x14);
        for field in 0..5usize {
            wr32(slot, field * 4, 0);
        }
    }
    param_1
}

/// `msofd:29813ec4` — ricerca hash nella tabella dell'oggetto.
pub unsafe fn fn_29813ec4(this: *mut u8, param_1: u32, param_2: *mut u32) -> u32 {
    let table = rd32(this, 0) as *mut u8;
    if table.is_null() {
        return 0;
    }
    let width = rd32(this, 4);
    let slot = (param_1 >> 4) % width;
    let mut node = rd32(table, slot as usize * 4) as *mut u32;
    while !node.is_null() {
        if node.add(2).read_unaligned() == param_1 {
            *param_2 = node.add(3).read_unaligned();
            return 1;
        }
        node = node.read_unaligned() as *mut u32;
    }
    0
}

/// `msofd:2990c301` — aggiorna il contatore della tabella `29999aec`.
pub unsafe fn fn_2990c301(param_1: i32, param_2: u32) {
    if param_1 > -0xfdd && param_1 < -3999 {
        let index = (-4000i32).wrapping_sub(param_1) as usize * 7;
        let table = core::ptr::addr_of_mut!(MSOFD_1B54_TABLE_29999AEC) as *mut u32;
        let slot = table.add(2 + index);
        slot.write_unaligned(param_2);
        let active = slot.add(2).read_unaligned().wrapping_add(1);
        slot.add(2).write_unaligned(active);
        let high = slot.add(3).read_unaligned();
        if high < active {
            slot.add(3).write_unaligned(active);
        }
    }
}

/// `msofd:298df981` — estrae un blocco da `0x30` byte dalla lista libera.
pub unsafe fn fn_298df981(param_1: *mut u8) -> *mut u8 {
    if rd32(param_1, 0xc) == 0 {
        let block = fn_29903aa1(
            param_1.add(0x10),
            rd32(param_1, 0x14) as i32,
            0x30,
        );
        if block.is_null() {
            return block;
        }
        let count = rd32(param_1, 0x14) as i32;
        let mut cursor = block.offset(count.wrapping_mul(0x30).wrapping_sub(0x2c) as isize) as *mut u32;
        let mut left = count;
        while left > 0 {
            cursor.write_unaligned(rd32(param_1, 0xc));
            wr32(param_1, 0xc, cursor as usize as u32);
            cursor = cursor.sub(0xc);
            left -= 1;
        }
    }
    let node = rd32(param_1, 0xc) as *mut u32;
    let next = node.read_unaligned();
    wr32(param_1, 8, rd32(param_1, 8).wrapping_add(1));
    wr32(param_1, 0xc, next);
    node.add(2).write_unaligned(0);
    for field in 4..12usize {
        node.add(field).write_unaligned(0);
    }
    node as *mut u8
}

/// `msofd:29922ebf` — estrae un blocco da `0x20` byte dalla lista libera.
pub unsafe fn fn_29922ebf(param_1: *mut u8) -> *mut u8 {
    if rd32(param_1, 0xc) == 0 {
        let block = fn_29903aa1(
            param_1.add(0x10),
            rd32(param_1, 0x14) as i32,
            0x20,
        );
        if block.is_null() {
            return block;
        }
        let count = rd32(param_1, 0x14) as i32;
        let mut cursor = block.offset(count.wrapping_mul(0x20).wrapping_sub(0x1c) as isize) as *mut u32;
        let mut left = count;
        while left > 0 {
            cursor.write_unaligned(rd32(param_1, 0xc));
            wr32(param_1, 0xc, cursor as usize as u32);
            cursor = cursor.sub(8);
            left -= 1;
        }
    }
    let node = rd32(param_1, 0xc) as *mut u32;
    let next = node.read_unaligned();
    wr32(param_1, 8, rd32(param_1, 8).wrapping_add(1));
    wr32(param_1, 0xc, next);
    for field in 2..8usize {
        node.add(field).write_unaligned(0);
    }
    node as *mut u8
}

/// `msofd:29911aea` — cerca un nome nella tabella annidata scelta dal tipo.
pub unsafe fn fn_29911aea(this: *mut u8, param_1: *const u16) -> u32 {
    let found;
    if rd32(this, 0) == 0 {
        if rd32(this, 4) != 0 {
            let owner = rd32(this, 4) as *const u8;
            let base = (rd32(owner, 8) as usize).wrapping_add(8) as *mut u8;
            found = fn_298f9ee3(base, param_1, this.add(0xc) as *mut i32);
        } else {
            let owner = rd32(this, 8) as *const u8;
            let base = (rd32(owner, 8) as usize).wrapping_add(8) as *mut u8;
            found = fn_298f9d1a(base, param_1, this.add(0xc) as *mut i32);
        }
    } else {
        let owner = rd32(this, 0) as *const u8;
        let base = (rd32(owner, 8) as usize).wrapping_add(0x10) as *mut u8;
        found = fn_298f9d1a(base, param_1, this.add(0xc) as *mut i32);
    }
    wr32(this, 0x10, found as u32);
    (if found != 0 { 0x7ff5_ec70u32 } else { 0u32 }).wrapping_add(0x800a_1390u32)
}

/// `msofd:298647f7` — seleziona il record di stato in base al codice.
pub unsafe fn fn_298647f7(param_1: *mut u8, param_2: *mut u32) -> u32 {
    *param_2 = 0;
    let owner = rd32(param_1, 100) as *const u8;
    let code = rd32(owner, 0x20) as i32;
    let mut record = 0usize;
    match code {
        -0xfdb | -0xfd9 | -0xfd7 | -0xfd6 | -0xfd5 | -0xfd4 | -0xfd3 | -0xfd1
        | -0xfcf | -0xfce | -0xfcd | -0xfcc | -0xfc9 | -0xfc3 | -0xfc2 | -0xfbf
        | -0xfbc | -0xfbb | -0xfba | -0xfb9 | -0xfb8 | -0xfb7 | -0xfb6 | -0xfb5
        | -0xfb4 | -0xfb1 | -0xfb0 | -0xfae | -0xfac | -0xfaa | -0xfa8 | -0xfa2
        | -4000 => record = param_1 as usize + 0x2e0,
        -0xfc4 => record = param_1 as usize + 0x32c,
        -0xfb3 => record = param_1 as usize + 0x2f0,
        -0xfa5 => record = param_1 as usize + 0x318,
        _ => {
            if code >= 1 {
                record = param_1 as usize + 0x2e0;
            }
        }
    }
    *param_2 = record as u32;
    if record != 0 {
        0
    } else {
        0x8000_4002
    }
}

/// `msofd:2990494c` — compatta gli slot eliminati e aggiorna il contatore.
pub unsafe fn fn_2990494c(param_1: *mut u8) {
    let mut base = rd32(param_1, 0x20) as *mut u8;
    if base.is_null() || rd32(base, 0) == 0 {
        return;
    }
    let mut lowest = rd32(base, 4) as i32;
    let mut slot = base.add(0xc) as *mut i32;
    for _ in 0..0x1e {
        let value = slot.read_unaligned();
        if value != -1 {
            let limit = rd32(base, 8) as i32;
            if (value < limit) == (lowest < limit) {
                if value < lowest {
                    lowest = value;
                }
            } else if lowest < limit {
                lowest = value;
            }
        }
        slot = slot.add(1);
    }
    loop {
        let current = rd32(base, 8) as i32;
        if current == lowest {
            break;
        }
        let slot_offset = (current as usize)
            .wrapping_mul(0x7f)
            .wrapping_add(0x24)
            .wrapping_mul(4);
        wr32(base, slot_offset, 0);
        let marker_offset = (current as usize)
            .wrapping_mul(0x1fc)
            .wrapping_add(0x8c);
        wr32(base, marker_offset, 0xffff_ffff);
        wr32(base, 0, rd32(base, 0).wrapping_sub(1));
        base = rd32(param_1, 0x20) as *mut u8;
        let next = rd32(base, 8).wrapping_add(1);
        wr32(base, 8, next);
        if next > 499 {
            wr32(base, 8, 0);
        }
        base = rd32(param_1, 0x20) as *mut u8;
    }
}

/// `msofd:299221b6` — inizializza i campi CURRENCY e i quattro blocchi a +100.
pub unsafe fn fn_299221b6(param_1: *mut u8) {
    let value = MSOFD_1B55_QWORD_29949368;
    local_1b53_qword(param_1, 0x90, value);
    local_1b53_qword(param_1, 0x88, value);
    local_1b53_qword(param_1, 0x20, value);
    local_1b53_qword(param_1, 0x18, value);
    local_1b53_qword(param_1, 0x28, value);
    wr32(param_1, 0x30, 0xffff_ffff);
    fn_29906517(param_1.add(0x78), 0.0);
    fn_29906468(param_1.add(0x68), param_1.add(0x78));
    fn_29906468(param_1.add(0x58), param_1.add(0x68));
    fn_29906468(param_1.add(0x48), param_1.add(0x58));
    fn_29906468(param_1.add(0x38), param_1.add(0x48));
}

/// `msofd:299243da` — cerca fra quattro record una chiave e aggiorna i campi.
pub unsafe fn fn_299243da(
    this: *mut u8,
    param_1: u32,
    param_2: u32,
    param_3: u32,
    param_4: u32,
    param_5: u32,
) -> bool {
    let probe = [param_2, param_3, param_4, param_5];
    let zeros = [0u32; 4];
    for index in 0..4usize {
        let base = this.add(8 + index * 0x14);
        let current = [
            rd32(base, 0),
            rd32(base, 4),
            rd32(base, 8),
            rd32(base, 0xc),
        ];
        if current == probe {
            wr32(base, 0x10, param_5);
            return true;
        }
        if current == zeros {
            wr32(base, 0, param_1);
            wr32(base, 4, param_2);
            wr32(base, 8, param_3);
            wr32(base, 0xc, param_4);
            wr32(base, 0x10, param_5);
            return true;
        }
    }
    false
}

/// `msofd:29925250` — divisione intera a 64 bit con segno (`__alldiv`).
pub fn fn_29925250(a_low: u32, a_high: u32, b_low: u32, b_high: u32) -> u64 {
    let a = ((a_high as u64) << 32) | a_low as u64;
    let b = ((b_high as u64) << 32) | b_low as u64;
    if b == 0 {
        return 0;
    }
    let neg_a = (a_high & 0x8000_0000) != 0;
    let neg_b = (b_high & 0x8000_0000) != 0;
    let ua = if neg_a { a.wrapping_neg() } else { a };
    let ub = if neg_b { b.wrapping_neg() } else { b };
    let quotient = ua / ub;
    if neg_a != neg_b {
        quotient.wrapping_neg()
    } else {
        quotient
    }
}

/// `msofd:29925340` — resto intero a 64 bit con segno (`__allrem`).
pub fn fn_29925340(a_low: u32, a_high: u32, b_low: u32, b_high: u32) -> u64 {
    let a = ((a_high as u64) << 32) | a_low as u64;
    let b = ((b_high as u64) << 32) | b_low as u64;
    if b == 0 {
        return 0;
    }
    let neg_a = (a_high & 0x8000_0000) != 0;
    let neg_b = (b_high & 0x8000_0000) != 0;
    let ua = if neg_a { a.wrapping_neg() } else { a };
    let ub = if neg_b { b.wrapping_neg() } else { b };
    let remainder = ua % ub;
    if neg_a {
        remainder.wrapping_neg()
    } else {
        remainder
    }
}

// ---------------------------------------------------------------------------
// Lotto 1B-56: wrapper di rilascio, costruttori e distruttori con vtable,
// estrattori da lista libera, ricerche hash, predicati e aritmetica a 64 bit.
// I dati PE sono incorporati; le vtable restano marcatori statici.
// ---------------------------------------------------------------------------

/// `msofd:29904bac` — installa il marcatore di vtable `29941424`.
pub unsafe fn fn_29904bac(param_1: *mut u8) {
    local_1b53_vtable(param_1, core::ptr::addr_of!(VTABLE_29941424));
}

/// `msofd:29814701` — libera l'oggetto puntato se non e' nullo.
pub unsafe fn fn_29814701(param_1: *const u32) {
    let value = param_1.read_unaligned();
    if value != 0 {
        fn_29904b62(value as *mut u8);
    }
}

/// `msofd:2981484f` — variante del rilascio condizionale.
pub unsafe fn fn_2981484f(param_1: *const u32) {
    let value = param_1.read_unaligned();
    if value == 0 {
        return;
    }
    fn_29904b62(value as *mut u8);
}

/// `msofd:2981487f` — variante `match` del rilascio condizionale.
pub unsafe fn fn_2981487f(param_1: *const u32) {
    match param_1.read_unaligned() {
        0 => {}
        value => fn_29904b62(value as *mut u8),
    }
}

/// `msofd:2981488d` — variante `matches!` del rilascio condizionale.
pub unsafe fn fn_2981488d(param_1: *const u32) {
    let value = param_1.read_unaligned();
    if !matches!(value, 0) {
        fn_29904b62(value as *mut u8);
    }
}

/// `msofd:298138cc` — delega la ricerca alla tabella a `+0xc0`.
pub unsafe fn fn_298138cc(this: *mut u8, param_1: u32, param_2: *mut u32) {
    let table = rd32(this, 0xc0) as *mut u8;
    let _ = fn_29813ec4(table, param_1, param_2);
}

/// `msofd:29817ed5` — costruttore con vtable `29941334`.
pub unsafe fn fn_29817ed5(param_1: *mut u8) -> *mut u8 {
    fn_29924393(param_1);
    wr32(param_1, 0x58, 0);
    local_1b53_vtable(param_1, core::ptr::addr_of!(VTABLE_29941334));
    param_1
}

/// `msofd:2991194f` — inizializza i campi tramite `29911a22` e `29911aea`.
pub unsafe fn fn_2991194f(this: *mut u8, param_1: *mut u8, param_2: *const u16) {
    fn_29911a22(param_1, this as usize as u32);
    let _ = fn_29911aea(param_1, param_2);
}

/// `msofd:2992456b` — distruttore con cancellazione condizionale.
pub unsafe fn fn_2992456b(this: *mut u8, param_1: u8) -> *mut u8 {
    fn_299243cb(this);
    if (param_1 & 1) != 0 {
        fn_29904b62(this);
    }
    this
}

/// `msofd:2980bbb1` — costruttore derivato con vtable `2994117c`.
pub unsafe fn fn_2980bbb1(param_1: *mut u8) -> *mut u8 {
    fn_29817ed5(param_1);
    wr32(param_1, 0x6c, 0xffff_ffff);
    wr32(param_1, 0x5c, 0);
    wr32(param_1, 0x68, 0);
    wr32(param_1, 0x60, 0);
    wr32(param_1, 0x70, 0);
    local_1b53_vtable(param_1, core::ptr::addr_of!(VTABLE_2994117C));
    param_1
}

/// `msofd:2980fe3b` — vero se la chiave esiste e il record a `+0x14` non e'
/// nullo.
pub unsafe fn fn_2980fe3b(this: *mut u8, param_1: u32) -> u32 {
    if param_1 != 0xffff_ffff {
        let table = rd32(this, 0xc0) as *mut u8;
        if !table.is_null() && rd32(table, 8) != 0 {
            let mut node = param_1;
            if fn_29813ec4(table, param_1, &mut node) != 0
                && rd32(node as *const u8, 0x14) != 0
            {
                return 1;
            }
        }
    }
    0
}

/// `msofd:29814168` — copia il valore associato alla chiave nella tabella hash.
pub unsafe fn fn_29814168(this: *mut u8, param_1: u32, param_2: *mut u32) -> u32 {
    let table = rd32(this, 0) as *mut u32;
    if table.is_null() {
        return 0;
    }
    let bucket = ((param_1 >> 4) % rd32(this, 4)) as usize;
    let mut entry = table.add(bucket).read_unaligned() as *mut u32;
    while !entry.is_null() {
        if entry.add(2).read_unaligned() == param_1 {
            param_2.write_unaligned(entry.add(3).read_unaligned());
            return 1;
        }
        entry = entry.read_unaligned() as *mut u32;
    }
    0
}

/// `msofd:298141a9` — rimuove la chiave dalla tabella hash e libera il nodo.
pub unsafe fn fn_298141a9(this: *mut u8, param_1: u32) -> u32 {
    let table = rd32(this, 0) as *mut u32;
    if table.is_null() {
        return 0;
    }
    let bucket = ((param_1 >> 4) % rd32(this, 4)) as usize;
    let mut link = table.add(bucket);
    let mut entry = link.read_unaligned() as *mut u32;
    while !entry.is_null() {
        if entry.add(2).read_unaligned() == param_1 {
            link.write_unaligned(entry.read_unaligned());
            fn_29814a9b(this, entry as *mut u8);
            return 1;
        }
        link = entry;
        entry = entry.read_unaligned() as *mut u32;
    }
    0
}

/// `msofd:298657c7` — cerca un codice nella tabella PE `2999b150` e restituisce
/// il puntatore associato, oppure `29997014`.
pub fn fn_298657c7(param_1: i32) -> *mut u8 {
    let mut index = 0usize;
    while index < 61 {
        if MSOFD_1B56_TABLE_2999B150[index * 3] as i32 == param_1 {
            return MSOFD_1B56_TABLE_2999B150[index * 3 + 1] as usize as *mut u8;
        }
        index += 1;
    }
    0x2999_7014usize as *mut u8
}

/// `msofd:2980db27` — vero se il codice e' positivo o la tabella PE lo segnala.
pub fn fn_2980db27(param_1: i32) -> bool {
    if param_1 < -0xfdc || -4000 < param_1 {
        return 0 < param_1;
    }
    if -4000 - param_1 == -1 {
        return false;
    }
    let index = (-4000 - param_1) as usize;
    MSOFD_1B56_TABLE_2999B150[2 + index * 3] != 0
}

/// `msofd:298149d2` — libera la lista di blocchi e i campi dell'oggetto.
pub unsafe fn fn_298149d2(param_1: *mut u32) {
    let block = param_1.read_unaligned() as *mut u32;
    if !block.is_null() {
        let mut slot = block;
        let mut remaining = param_1.add(1).read_unaligned() as i32;
        while remaining != 0 {
            let mut node = slot.read_unaligned() as *mut u32;
            while !node.is_null() {
                node = node.read_unaligned() as *mut u32;
            }
            slot = slot.add(1);
            remaining -= 1;
        }
    }
    fn_29904b62(block as *mut u8);
    param_1.write_unaligned(0);
    param_1.add(2).write_unaligned(0);
    param_1.add(3).write_unaligned(0);
    fn_29903ac1(param_1.add(4).read_unaligned() as *mut u8);
    param_1.add(4).write_unaligned(0);
}

/// `msofd:298144a7` — variante `for` dello svuotamento della lista.
pub unsafe fn fn_298144a7(param_1: *mut u32) {
    let block = param_1.read_unaligned() as *mut u32;
    if !block.is_null() {
        let count = param_1.add(1).read_unaligned();
        for index in 0..count {
            let mut node = block.add(index as usize).read_unaligned() as *mut u32;
            loop {
                if node.is_null() {
                    break;
                }
                node = node.read_unaligned() as *mut u32;
            }
        }
    }
    fn_29904b62(block as *mut u8);
    param_1.write_unaligned(0);
    param_1.add(2).write_unaligned(0);
    param_1.add(3).write_unaligned(0);
    fn_29903ac1(param_1.add(4).read_unaligned() as *mut u8);
    param_1.add(4).write_unaligned(0);
}

/// `msofd:29814a18` — inserisce il nodo nella lista libera e, se il contatore
/// arriva a zero, svuota la lista.
pub unsafe fn fn_29814a18(this: *mut u8, param_1: *mut u32) {
    param_1.write_unaligned(rd32(this, 0xc));
    let count = rd32(this, 8).wrapping_sub(1);
    wr32(this, 8, count);
    wr32(this, 0xc, param_1 as usize as u32);
    if count == 0 {
        fn_298149d2(this as *mut u32);
    }
}

/// `msofd:29813f05` — cerca la chiave e richiama il cleanup se il contatore e'
/// zero.
pub unsafe fn fn_29813f05(this: *mut u8, param_1: u32) -> u32 {
    let table = rd32(this, 0) as *mut u32;
    if table.is_null() {
        return 0;
    }
    let bucket = ((param_1 >> 4) % rd32(this, 4)) as usize;
    let mut link = table.add(bucket);
    let mut entry = link.read_unaligned() as *mut u32;
    while !entry.is_null() {
        if entry.add(2).read_unaligned() == param_1 {
            link.write_unaligned(entry.read_unaligned());
            fn_29814a18(this, entry);
            return 1;
        }
        link = entry;
        entry = entry.read_unaligned() as *mut u32;
    }
    0
}

/// `msofd:29814ce0` — inizializza la lista libera ed estrae un blocco da
/// `0x10` byte.
pub unsafe fn fn_29814ce0(param_1: *mut u8) -> *mut u8 {
    if rd32(param_1, 0xc) == 0 {
        let count = rd32(param_1, 0x14) as i32;
        let block = fn_29903aa1(param_1.add(0x10), count, 0x10);
        let mut cursor = block.wrapping_offset((count as isize) * 0x10 - 0xc) as *mut u32;
        if count >= 1 {
            let mut remaining = count;
            loop {
                cursor.write_unaligned(rd32(param_1, 0xc));
                wr32(param_1, 0xc, cursor as usize as u32);
                cursor = cursor.wrapping_sub(4);
                remaining -= 1;
                if remaining == 0 {
                    break;
                }
            }
        }
    }
    let node = rd32(param_1, 0xc) as *mut u32;
    let next = node.read_unaligned();
    wr32(param_1, 8, rd32(param_1, 8).wrapping_add(1));
    wr32(param_1, 0xc, next);
    node.add(2).write_unaligned(0);
    node.add(3).write_unaligned(0);
    node as *mut u8
}

/// `msofd:29814d35` — variante `for` dell'inizializzazione e dell'estrazione.
pub unsafe fn fn_29814d35(param_1: *mut u8) -> *mut u8 {
    if rd32(param_1, 0xc) == 0 {
        let count = rd32(param_1, 0x14) as i32;
        let block = fn_29903aa1(param_1.add(0x10), count, 0x10);
        let mut cursor = block.wrapping_offset((count as isize) * 0x10 - 0xc) as *mut u32;
        for _ in 0..count.max(0) {
            cursor.write_unaligned(rd32(param_1, 0xc));
            wr32(param_1, 0xc, cursor as usize as u32);
            cursor = cursor.wrapping_sub(4);
        }
    }
    let node = rd32(param_1, 0xc) as *mut u32;
    let next = node.read_unaligned();
    wr32(param_1, 8, rd32(param_1, 8).wrapping_add(1));
    wr32(param_1, 0xc, next);
    node.add(2).write_unaligned(0);
    node.add(3).write_unaligned(0);
    node as *mut u8
}

/// `msofd:2990691c` — divide il valore a 64 bit per `param_2`.
pub unsafe fn fn_2990691c(this: *mut u8, param_1: *mut u32, param_2: u32) {
    if rd32(this, 8) == 0 {
        if param_2 == 0 {
            *param_1 = 0;
            *param_1.add(1) = 0x8000_0000;
            *param_1.add(2) = 1;
        } else {
            let quotient = fn_29925250(
                rd32(this, 0),
                rd32(this, 4),
                param_2,
                ((param_2 as i32) >> 0x1f) as u32,
            );
            *param_1.add(2) = 0;
            (param_1 as *mut u64).write_unaligned(quotient);
        }
    } else {
        *param_1 = rd32(this, 0);
        *param_1.add(1) = rd32(this, 4);
        *param_1.add(2) = rd32(this, 8);
    }
}

/// `msofd:29810081` — cerca la chiave e restituisce il valore o zero.
pub unsafe fn fn_29810081(this: *mut u8, param_1: u32) -> u32 {
    let mut value = 0u32;
    if fn_298142e7(this.add(0x18), param_1, &mut value) != 0 {
        value
    } else {
        0
    }
}

/// `msofd:298142e7` — copia il valore associato alla chiave, con uscita a
/// `loop`.
pub unsafe fn fn_298142e7(this: *mut u8, param_1: u32, param_2: *mut u32) -> u32 {
    let table = rd32(this, 0) as *mut u32;
    if table.is_null() {
        return 0;
    }
    let width = rd32(this, 4);
    let mut entry = table.add(((param_1 >> 4) % width) as usize).read_unaligned() as *mut u32;
    loop {
        if entry.is_null() {
            break 0;
        }
        if entry.add(2).read_unaligned() == param_1 {
            *param_2 = entry.add(3).read_unaligned();
            break 1;
        }
        entry = entry.read_unaligned() as *mut u32;
    }
}

/// `msofd:2980b8e1` — dword a `+0x20` del record trovato.
pub unsafe fn fn_2980b8e1(param_1: *mut u8) -> u32 {
    let record = fn_29810081(rd32(param_1, 0x84) as *mut u8, rd32(param_1, 0x7c));
    rd32(record as *const u8, 0x20)
}

/// `msofd:298100a3` — ricerca senza valore di ritorno sul contenitore a `+0x30`.
pub unsafe fn fn_298100a3(this: *mut u8, param_1: u32, param_2: *mut u32) {
    let mut value = 0u32;
    param_2.write_unaligned(0);
    if fn_29814466(this.add(0x30), param_1, &mut value) != 0 {
        param_2.write_unaligned(value);
    }
}

/// `msofd:29814466` — variante con accumulatore della ricerca hash.
pub unsafe fn fn_29814466(this: *mut u8, param_1: u32, param_2: *mut u32) -> u32 {
    let table = rd32(this, 0) as *mut u32;
    if table.is_null() {
        return 0;
    }
    let index = ((param_1 >> 4) % rd32(this, 4)) as usize;
    let mut cursor = table.add(index).read_unaligned() as *mut u32;
    let mut found = 0u32;
    while !cursor.is_null() {
        if cursor.add(2).read_unaligned() == param_1 {
            *param_2 = cursor.add(3).read_unaligned();
            found = 1;
            break;
        }
        cursor = cursor.read_unaligned() as *mut u32;
    }
    found
}

/// `msofd:29904bb3` — distruttore che richiama il costruttore `29904bac`.
pub unsafe fn fn_29904bb3(this: *mut u8, param_1: u8) -> *mut u8 {
    fn_29904bac(this);
    if (param_1 & 1) != 0 {
        fn_29904b62(this);
    }
    this
}

/// `msofd:298179f5` — valida la sequenza dei tipi di record contro `param_1`.
pub unsafe fn fn_298179f5(this: *mut u8, param_1: i32) -> u32 {
    if rd32(this, 0x30) != 0 {
        let mut buffer = [0i8; 48];
        let mut special = 0i32;
        let count = rd32(this, 0x30) as i32;
        if count > 0 {
            let mut offset = 0usize;
            let mut index = -1i32;
            let mut processed = 0i32;
            while processed < count {
                let record = (rd32(this, 0x20) as usize).wrapping_add(offset) as *mut i32;
                let kind = record.read_unaligned();
                if kind == -1 {
                    if index > 0x2e {
                        return 0;
                    }
                    let subtype = record.add(2).read_unaligned();
                    if subtype == 0x14 {
                        buffer[(index + 1) as usize] = 2;
                    } else if subtype != 0x15
                        && (subtype == 0x16 || record.add(1).read_unaligned() != param_1)
                    {
                        buffer[(index + 1) as usize] = 1;
                    } else {
                        if subtype != 0x14 && subtype != 0x15 {
                            special = 1;
                        }
                        buffer[(index + 1) as usize] = 0;
                    }
                    index += 1;
                } else {
                    let merged = if kind == 0 {
                        fn_29816f55(buffer[index as usize], buffer[(index - 1) as usize])
                    } else {
                        fn_29816f80(buffer[index as usize], buffer[(index - 1) as usize])
                    };
                    buffer[(index - 1) as usize] = merged;
                    index -= 1;
                }
                processed += 1;
                offset += 0x28;
            }
        }
        if buffer[0] != 0 && special != 0 {
            return 0;
        }
    }
    1
}

/// `msofd:2990d7e4` — seleziona gli intervalli di record in base alla data.
pub unsafe fn fn_2990d7e4(
    this: *mut u8,
    param_1: i32,
    param_2: i32,
    param_3: *mut i32,
    param_4: *mut i32,
) {
    *param_3 = param_2;
    let total = rd32(this, 4) as i32;
    *param_3.add(1) = 0;
    *param_3.add(2) = total;
    if param_2 != -1 {
        fn_2990d934(this as *const u8, param_2, param_3);
    }
    *param_4 = -1;
    *param_4.add(2) = rd32(this, 4) as i32;
    *param_4.add(1) = 0;
    if rd32(rd32(this, 0xc) as *const u8, 8) as i32 > 0 {
        fn_2990d934(this as *const u8, 0, param_4);
    }
    let mut index = 0i32;
    while index < rd32(rd32(this, 0xc) as *const u8, 8) as i32 {
        let current = *param_3;
        if index != current {
            let differs = current == -1
                || fn_2990d9c5(this as *const u8, index, current) == 0;
            if differs {
                if index != *param_4 && (*param_3 == -1 || param_1 != 0) {
                    let mut info = [0i32; 3];
                    fn_2990d934(this as *const u8, index, info.as_mut_ptr());
                    if info[2] < *param_4.add(2)
                        || (info[2] == *param_4.add(2) && *param_4.add(1) < info[1])
                    {
                        *param_4 = info[0];
                        *param_4.add(1) = info[1];
                        *param_4.add(2) = info[2];
                    }
                }
            } else {
                let mut info = [0i32; 3];
                fn_2990d934(this as *const u8, index, info.as_mut_ptr());
                if info[2] < *param_3.add(2)
                    || (info[2] == *param_3.add(2) && *param_3.add(1) < info[1])
                {
                    *param_3 = info[0];
                    *param_3.add(1) = info[1];
                    *param_3.add(2) = info[2];
                }
            }
        }
        index += 1;
    }
    if *param_3 != -1 && (param_1 == 0 || *param_3.add(2) <= *param_4.add(2)) {
        *param_4 = *param_3;
        *param_4.add(1) = *param_3.add(1);
        *param_4.add(2) = *param_3.add(2);
    }
}

/// `msofd:2992246e` — installa la vtable `29941424` su un oggetto.
pub unsafe fn fn_2992246e(param_1: *mut u8) {
    let vtable = core::ptr::addr_of!(VTABLE_29941424);
    local_1b53_vtable(param_1, vtable);
}

/// `msofd:29817cb6` — libera il puntatore a `+0` se non nullo.
pub unsafe fn fn_29817cb6(param_1: *mut u8) {
    let value = rd32(param_1, 0);
    if value != 0 {
        fn_29904b62(value as usize as *mut u8);
    }
}

/// `msofd:2981a566` — variante con `eq` del rilascio a `+0`.
pub unsafe fn fn_2981a566(param_1: *mut u8) {
    let value = rd32(param_1, 0);
    if !value.eq(&0) {
        fn_29904b62(value as *mut u8);
    }
}

/// `msofd:2981a620` — variante `match` del rilascio a `+0`.
pub unsafe fn fn_2981a620(param_1: *mut u8) {
    match rd32(param_1, 0) {
        0 => {}
        value => fn_29904b62(value as usize as *mut u8),
    }
}

/// `msofd:2981b05e` — variante `while` del rilascio a `+0`.
pub unsafe fn fn_2981b05e(param_1: *mut u8) {
    let value = rd32(param_1, 0);
    while value != 0 {
        fn_29904b62(value as *mut u8);
        break;
    }
}

/// `msofd:29856cfb` — variante `loop` del rilascio a `+0`.
pub unsafe fn fn_29856cfb(param_1: *mut u8) {
    let value = rd32(param_1, 0);
    loop {
        if value == 0 {
            break;
        }
        fn_29904b62(value as usize as *mut u8);
        break;
    }
}

/// `msofd:2986bc22` — variante `for` del rilascio a `+0`.
pub unsafe fn fn_2986bc22(param_1: *mut u8) {
    for _ in 0..1 {
        let value = rd32(param_1, 0);
        if value == 0 {
            break;
        }
        fn_29904b62(value as *mut u8);
    }
}

/// `msofd:298772b0` — variante `matches!` del rilascio a `+0`.
pub unsafe fn fn_298772b0(param_1: *mut u8) {
    let value = rd32(param_1, 0);
    if matches!(value, 1..=u32::MAX) {
        fn_29904b62(value as usize as *mut u8);
    }
}

/// `msofd:298e8297` — variante `if let` del rilascio a `+0`.
pub unsafe fn fn_298e8297(param_1: *mut u8) {
    let value = rd32(param_1, 0);
    if let 1..=u32::MAX = value {
        fn_29904b62(value as *mut u8);
    }
}

/// `msofd:29902bc5` — confronto esplicito con zero del puntatore a `+0`.
pub unsafe fn fn_29902bc5(param_1: *mut u8) {
    let value = rd32(param_1, 0);
    if value as usize != 0 {
        fn_29904b62(value as usize as *mut u8);
    }
}

/// `msofd:29911796` — rilascio con confronto `> 0` del valore a `+0`.
pub unsafe fn fn_29911796(param_1: *mut u8) {
    let value = rd32(param_1, 0);
    if value > 0 {
        fn_29904b62(value as *mut u8);
    }
}

/// `msofd:299226ea` — rilascio tramite puntatore intermedio.
pub unsafe fn fn_299226ea(param_1: *mut u8) {
    let value = rd32(param_1, 0);
    let ptr = value as usize as *mut u8;
    if !ptr.is_null() {
        fn_29904b62(ptr);
    }
}

/// `msofd:29922927` — rilascio con puntatore locale e test di nullita'.
pub unsafe fn fn_29922927(param_1: *mut u8) {
    let value = rd32(param_1, 0);
    if value != 0 {
        let ptr = value as *mut u8;
        fn_29904b62(ptr);
    }
}

/// `msofd:298142e2` — distrugge il contenitore hash con traversamento `for`.
pub unsafe fn fn_298142e2(param_1: *mut u8) {
    let base = rd32(param_1, 0) as *mut u32;
    if !base.is_null() {
        let count = rd32(param_1, 4) as i32;
        let mut bucket = base;
        for _ in 0..count {
            let mut node = bucket.read_unaligned() as *mut u32;
            while !node.is_null() {
                node = node.read_unaligned() as *mut u32;
            }
            bucket = bucket.add(1);
        }
    }
    fn_29904b62(base as *mut u8);
    wr32(param_1, 0, 0);
    wr32(param_1, 8, 0);
    wr32(param_1, 0xc, 0);
    fn_29903ac1(rd32(param_1, 0x10) as *mut u8);
    wr32(param_1, 0x10, 0);
}

/// `msofd:29814369` — distrugge il contenitore hash con contatore decrescente.
pub unsafe fn fn_29814369(param_1: *mut u8) {
    let base = rd32(param_1, 0) as *mut u32;
    if !base.is_null() {
        let mut remaining = rd32(param_1, 4);
        let mut bucket = base;
        while remaining != 0 {
            let mut node = bucket.read_unaligned() as *mut u32;
            loop {
                if node.is_null() {
                    break;
                }
                node = node.read_unaligned() as *mut u32;
            }
            bucket = bucket.add(1);
            remaining = remaining.wrapping_sub(1);
        }
    }
    fn_29904b62(base as *mut u8);
    wr32(param_1, 0, 0);
    wr32(param_1, 8, 0);
    wr32(param_1, 0xc, 0);
    fn_29903ac1(rd32(param_1, 0x10) as *mut u8);
    wr32(param_1, 0x10, 0);
}

/// `msofd:29814461` — distrugge il contenitore hash con indice crescente.
pub unsafe fn fn_29814461(param_1: *mut u8) {
    let base = rd32(param_1, 0) as *mut u32;
    if !base.is_null() {
        let count = rd32(param_1, 4) as i32;
        let mut index = 0i32;
        let mut bucket = base;
        while index < count {
            let mut node = bucket.read_unaligned() as *mut u32;
            while node as usize != 0 {
                node = node.read_unaligned() as *mut u32;
            }
            bucket = bucket.add(1);
            index += 1;
        }
    }
    fn_29904b62(base as *mut u8);
    wr32(param_1, 0, 0);
    wr32(param_1, 8, 0);
    wr32(param_1, 0xc, 0);
    fn_29903ac1(rd32(param_1, 0x10) as *mut u8);
    wr32(param_1, 0x10, 0);
}

/// `msofd:29814552` — distrugge il contenitore hash con `for` e `loop`.
pub unsafe fn fn_29814552(param_1: *mut u8) {
    let base = rd32(param_1, 0) as *mut u32;
    if !base.is_null() {
        let count = rd32(param_1, 4) as i32;
        let mut bucket = base;
        for _ in 0..count {
            let mut node = bucket.read_unaligned() as *mut u32;
            loop {
                if node.is_null() {
                    break;
                }
                node = node.read_unaligned() as *mut u32;
            }
            bucket = bucket.add(1);
        }
    }
    fn_29904b62(base as *mut u8);
    wr32(param_1, 0, 0);
    wr32(param_1, 8, 0);
    wr32(param_1, 0xc, 0);
    fn_29903ac1(rd32(param_1, 0x10) as *mut u8);
    wr32(param_1, 0x10, 0);
}

/// `msofd:298d91fc` — distrugge il contenitore hash con test del puntatore.
pub unsafe fn fn_298d91fc(param_1: *mut u8) {
    let base = rd32(param_1, 0) as *mut u32;
    if !base.is_null() {
        let mut remaining = rd32(param_1, 4);
        let mut bucket = base;
        while remaining != 0 {
            let mut node = bucket.read_unaligned() as *mut u32;
            while node as usize != 0 {
                node = node.read_unaligned() as *mut u32;
            }
            bucket = bucket.add(1);
            remaining = remaining.wrapping_sub(1);
        }
    }
    fn_29904b62(base as *mut u8);
    wr32(param_1, 0, 0);
    wr32(param_1, 8, 0);
    wr32(param_1, 0xc, 0);
    fn_29903ac1(rd32(param_1, 0x10) as *mut u8);
    wr32(param_1, 0x10, 0);
}

/// `msofd:298d928f` — distrugge il contenitore hash con indice e `while`.
pub unsafe fn fn_298d928f(param_1: *mut u8) {
    let base = rd32(param_1, 0) as *mut u32;
    if !base.is_null() {
        let count = rd32(param_1, 4) as i32;
        let mut index = 0i32;
        let mut bucket = base;
        while index < count {
            let mut node = bucket.read_unaligned() as *mut u32;
            while !node.is_null() {
                node = node.read_unaligned() as *mut u32;
            }
            bucket = bucket.add(1);
            index += 1;
        }
    }
    fn_29904b62(base as *mut u8);
    wr32(param_1, 0, 0);
    wr32(param_1, 8, 0);
    wr32(param_1, 0xc, 0);
    fn_29903ac1(rd32(param_1, 0x10) as *mut u8);
    wr32(param_1, 0x10, 0);
}

/// `msofd:298df8a0` — distrugge il contenitore hash con `for` e test a zero.
pub unsafe fn fn_298df8a0(param_1: *mut u8) {
    let base = rd32(param_1, 0) as *mut u32;
    if !base.is_null() {
        let count = rd32(param_1, 4) as i32;
        let mut bucket = base;
        for _ in 0..count {
            let mut node = bucket.read_unaligned() as *mut u32;
            while node as usize != 0 {
                node = node.read_unaligned() as *mut u32;
            }
            bucket = bucket.add(1);
        }
    }
    fn_29904b62(base as *mut u8);
    wr32(param_1, 0, 0);
    wr32(param_1, 8, 0);
    wr32(param_1, 0xc, 0);
    fn_29903ac1(rd32(param_1, 0x10) as *mut u8);
    wr32(param_1, 0x10, 0);
}

/// `msofd:2990c720` — distrugge il contenitore hash con contatore e `while`.
pub unsafe fn fn_2990c720(param_1: *mut u8) {
    let base = rd32(param_1, 0) as *mut u32;
    if !base.is_null() {
        let mut remaining = rd32(param_1, 4);
        let mut bucket = base;
        while remaining != 0 {
            let mut node = bucket.read_unaligned() as *mut u32;
            while !node.is_null() {
                node = node.read_unaligned() as *mut u32;
            }
            bucket = bucket.add(1);
            remaining = remaining.wrapping_sub(1);
        }
    }
    fn_29904b62(base as *mut u8);
    wr32(param_1, 0, 0);
    wr32(param_1, 8, 0);
    wr32(param_1, 0xc, 0);
    fn_29903ac1(rd32(param_1, 0x10) as *mut u8);
    wr32(param_1, 0x10, 0);
}

/// `msofd:29922d1e` — distrugge il contenitore hash con indice e `loop`.
pub unsafe fn fn_29922d1e(param_1: *mut u8) {
    let base = rd32(param_1, 0) as *mut u32;
    if !base.is_null() {
        let count = rd32(param_1, 4) as i32;
        let mut index = 0i32;
        let mut bucket = base;
        while index < count {
            let mut node = bucket.read_unaligned() as *mut u32;
            loop {
                if node.is_null() {
                    break;
                }
                node = node.read_unaligned() as *mut u32;
            }
            bucket = bucket.add(1);
            index += 1;
        }
    }
    fn_29904b62(base as *mut u8);
    wr32(param_1, 0, 0);
    wr32(param_1, 8, 0);
    wr32(param_1, 0xc, 0);
    fn_29903ac1(rd32(param_1, 0x10) as *mut u8);
    wr32(param_1, 0x10, 0);
}

/// `msofd:29814d8a` — estrae un blocco da `0x10` byte con contatore.
pub unsafe fn fn_29814d8a(param_1: *mut u8) -> *mut u8 {
    if rd32(param_1, 0xc) == 0 {
        let mut count = rd32(param_1, 0x14) as i32;
        let block = fn_29903aa1(param_1.add(0x10), count, 0x10);
        let mut cursor = block.wrapping_offset((count as isize) * 0x10 - 0xc) as *mut u32;
        while count > 0 {
            cursor.write_unaligned(rd32(param_1, 0xc));
            wr32(param_1, 0xc, cursor as usize as u32);
            cursor = cursor.wrapping_sub(4);
            count -= 1;
        }
    }
    let node = rd32(param_1, 0xc) as *mut u32;
    let next = node.read_unaligned();
    wr32(param_1, 8, rd32(param_1, 8).wrapping_add(1));
    wr32(param_1, 0xc, next);
    node.add(2).write_unaligned(0);
    node.add(3).write_unaligned(0);
    node as *mut u8
}

/// `msofd:29814e2c` — estrae un blocco da `0x10` byte con indice.
pub unsafe fn fn_29814e2c(param_1: *mut u8) -> *mut u8 {
    if rd32(param_1, 0xc) == 0 {
        let count = rd32(param_1, 0x14) as i32;
        let block = fn_29903aa1(param_1.add(0x10), count, 0x10);
        let mut cursor = block.wrapping_offset((count as isize) * 0x10 - 0xc) as *mut u32;
        let mut index = 0i32;
        while index < count {
            cursor.write_unaligned(rd32(param_1, 0xc));
            wr32(param_1, 0xc, cursor as usize as u32);
            cursor = cursor.wrapping_sub(4);
            index += 1;
        }
    }
    let node = rd32(param_1, 0xc) as *mut u32;
    let next = node.read_unaligned();
    wr32(param_1, 8, rd32(param_1, 8).wrapping_add(1));
    wr32(param_1, 0xc, next);
    node.add(2).write_unaligned(0);
    node.add(3).write_unaligned(0);
    node as *mut u8
}

/// `msofd:29902cca` — estrae un blocco da `0x10` byte con `for`.
pub unsafe fn fn_29902cca(param_1: *mut u8) -> *mut u8 {
    if rd32(param_1, 0xc) == 0 {
        let count = rd32(param_1, 0x14) as i32;
        let block = fn_29903aa1(param_1.add(0x10), count, 0x10);
        let mut cursor = block.wrapping_offset((count as isize) * 0x10 - 0xc) as *mut u32;
        for _ in 0..count {
            cursor.write_unaligned(rd32(param_1, 0xc));
            wr32(param_1, 0xc, cursor as usize as u32);
            cursor = cursor.wrapping_sub(4);
        }
    }
    let node = rd32(param_1, 0xc) as *mut u32;
    let next = node.read_unaligned();
    wr32(param_1, 8, rd32(param_1, 8).wrapping_add(1));
    wr32(param_1, 0xc, next);
    node.add(2).write_unaligned(0);
    node.add(3).write_unaligned(0);
    node as *mut u8
}

/// `msofd:29814b1e` — inserisce il nodo nella lista libera con `match`.
pub unsafe fn fn_29814b1e(this: *mut u8, param_1: *mut u32) {
    let head = rd32(this, 0xc);
    param_1.write_unaligned(head);
    let count = rd32(this, 8).wrapping_sub(1);
    wr32(this, 8, count);
    wr32(this, 0xc, param_1 as usize as u32);
    match count {
        0 => fn_29814369(this),
        _ => {}
    }
}

/// `msofd:298df8e6` — inserisce il nodo nella lista libera con `if let`.
pub unsafe fn fn_298df8e6(this: *mut u8, param_1: *mut u32) {
    let count = rd32(this, 8);
    param_1.write_unaligned(rd32(this, 0xc));
    wr32(this, 0xc, param_1 as usize as u32);
    let next = count.wrapping_sub(1);
    wr32(this, 8, next);
    if let 0 = next {
        fn_298df8a0(this);
    }
}

/// `msofd:29922452` — distruttore delegato al costruttore `2992246e`.
pub unsafe fn fn_29922452(this: *mut u8, param_1: u8) -> *mut u8 {
    fn_2992246e(this);
    if (param_1 & 1) != 0 {
        fn_29904b62(this);
    }
    this
}

/// `msofd:29816a65` — conta i record che corrispondono a `param_1` o al codice.
pub unsafe fn fn_29816a65(this: *mut u8, param_1: i32) -> i32 {
    let mut match_id = -1i32;
    if rd32(this, 0x10) != 0xffff_ffff {
        let record = fn_29810081(rd32(this, 0xc) as *mut u8, rd32(this, 0x10));
        match_id = rd32(record as *const u8, 0x24) as i32;
    }
    let mut count = rd32(this, 0x30) as i32;
    let mut found = 0i32;
    if count > 0 {
        let mut entry = (rd32(this, 0x20) as usize + 4) as *mut i32;
        loop {
            let value = entry.read_unaligned();
            if value == param_1 || value == match_id {
                found += 1;
            }
            entry = entry.add(10);
            count -= 1;
            if count == 0 {
                break;
            }
        }
    }
    found
}

/// `msofd:2990ffcc` — delega il rilascio del campo a `+0x18`.
pub unsafe fn fn_2990ffcc(param_1: *mut u8) {
    fn_29911796(param_1.add(0x18));
}


// ---------------------------------------------------------------------------
// Lotto 1B-58: dieci famiglie di vettori con resize/init e due wrapper hash.
// Il resize comune replica la politica dei blocchi 2980/298d/2992: crescita
// con passo configurabile, copia dei byte utili, init della coda e distruzione
// della coda in caso di riduzione. Le init restano funzioni distinte per
// famiglia, come nel decompilato.
// ---------------------------------------------------------------------------

type Local1b58Init = unsafe fn(*mut u8, i32);
type Local1b58Destroy = unsafe fn(*mut u8, i32);

unsafe fn local_1b58_resize_vec(
    this: *mut u8,
    new_len: u32,
    grow: i32,
    stride: usize,
    init: Local1b58Init,
    destroy: Option<Local1b58Destroy>,
) {
    if grow != -1 {
        wr32(this, 0xc, grow as u32);
    }
    if new_len == 0 {
        let base = rd32(this, 0) as *mut u8;
        if !base.is_null() {
            if let Some(drop_tail) = destroy {
                drop_tail(base, rd32(this, 4) as i32);
            }
            local_1b52_free(base);
            wr32(this, 0, 0);
        }
        wr32(this, 8, 0);
        wr32(this, 4, 0);
        return;
    }

    let old_base = rd32(this, 0) as *mut u8;
    if old_base.is_null() {
        let bytes = (new_len as usize).wrapping_mul(stride);
        let fresh = local_1b52_crt_malloc(bytes) as *mut u8;
        wr32(this, 0, fresh as u32);
        if !fresh.is_null() {
            init(fresh, new_len as i32);
        }
        wr32(this, 8, new_len);
        wr32(this, 4, new_len);
        return;
    }

    let old_len = rd32(this, 4) as i32;
    let old_cap = rd32(this, 8) as i32;
    if old_cap < new_len as i32 {
        let mut step = rd32(this, 0xc) as i32;
        if step == 0 {
            step = old_len / 8;
            if step < 4 {
                step = 4;
            } else if step > 0x400 {
                step = 0x400;
            }
        }
        let mut cap = step.wrapping_add(old_cap);
        if cap <= new_len as i32 {
            cap = new_len as i32;
        }
        let fresh = local_1b52_crt_malloc((cap as usize).wrapping_mul(stride)) as *mut u8;
        if fresh.is_null() {
            return;
        }
        let used = (old_len as usize).wrapping_mul(stride);
        if used != 0 {
            std::ptr::copy_nonoverlapping(old_base as *const u8, fresh, used);
        }
        init(fresh.add(used), new_len as i32 - old_len);
        local_1b52_free(old_base);
        wr32(this, 0, fresh as u32);
        wr32(this, 4, new_len);
        wr32(this, 8, cap as u32);
        return;
    }

    if old_len < new_len as i32 {
        init(
            old_base.add((old_len as usize).wrapping_mul(stride)),
            new_len as i32 - old_len,
        );
    } else if (new_len as i32) < old_len {
        if let Some(drop_tail) = destroy {
            drop_tail(
                old_base.add((new_len as usize).wrapping_mul(stride)),
                old_len - new_len as i32,
            );
        }
    }
    wr32(this, 4, new_len);
}

unsafe fn local_1b58_destroy_29809222(param_1: *mut u8, param_2: i32) {
    fn_29809222(param_1 as usize as u32, param_2);
}

unsafe fn local_1b58_destroy_298775c5(param_1: *mut u8, param_2: i32) {
    fn_298775c5(param_1 as usize as u32, param_2);
}

unsafe fn local_1b58_destroy_298d9dde(param_1: *mut u8, param_2: i32) {
    fn_298d9dde(param_1 as usize as u32, param_2);
}

unsafe fn local_1b58_destroy_298d9c6d(param_1: *mut u8, param_2: i32) {
    fn_298d9c6d(param_1 as usize as u32, param_2);
}

unsafe fn local_1b58_destroy_298d9d44(param_1: *mut u8, param_2: i32) {
    fn_298d9d44(param_1 as usize as u32, param_2);
}

unsafe fn local_1b58_destroy_2984279c(param_1: *mut u8, param_2: i32) {
    fn_2984279c(param_1 as usize as u32, param_2);
}

unsafe fn local_1b58_init_298e850e(param_1: *mut u8, param_2: i32) {
    fn_298e850e(param_1 as *mut u32, param_2 as u32);
}

unsafe fn local_1b58_init_298e8571(param_1: *mut u8, param_2: i32) {
    fn_298e8571(param_1 as *mut u32, param_2 as u32);
}

/// `msofd:29808d8a` — resize del vettore 0x230 con init `29809247`.
pub unsafe fn fn_29808d8a(this: *mut u8, param_1: i32, param_2: i32) {
    local_1b58_resize_vec(
        this,
        param_1 as u32,
        param_2,
        0x230,
        fn_29809247,
        Some(local_1b58_destroy_29809222),
    );
}

/// `msofd:29809247` — inizializza `param_2` elementi 0x230 con `298080d4`.
pub unsafe fn fn_29809247(param_1: *mut u8, param_2: i32) {
    let bytes = (param_2 as u32).wrapping_mul(0x230) as usize;
    if !param_1.is_null() && bytes != 0 {
        std::ptr::write_bytes(param_1, 0, bytes);
    }
    let mut cursor = param_1;
    let mut left = param_2;
    while left > 0 {
        fn_298080d4(cursor);
        cursor = cursor.add(0x230);
        left -= 1;
    }
}

/// `msofd:29808f7c` — inserisce `param_3` elementi 0x230 nella posizione data.
pub unsafe fn fn_29808f7c(
    this: *mut u8,
    param_1: i32,
    param_2: *const u8,
    param_3: i32,
) {
    let len = rd32(this, 4) as i32;
    if param_1 < len {
        fn_29808d8a(this, param_3.wrapping_add(len), -1);
        let base = rd32(this, 0) as usize;
        if base == 0 {
            return;
        }
        let src = base.wrapping_add((param_1 as u32 as usize).wrapping_mul(0x230));
        let dst = base.wrapping_add(
            (param_1.wrapping_add(param_3) as u32 as usize).wrapping_mul(0x230),
        );
        let bytes = (len.wrapping_sub(param_1) as usize).wrapping_mul(0x230);
        std::ptr::copy(src as *const u8, dst as *mut u8, bytes);
        fn_29809247(dst as *mut u8, param_3);
    } else {
        fn_29808d8a(this, param_1.wrapping_add(param_3), -1);
    }
    if param_3 != 0 {
        let mut cursor = (rd32(this, 0) as usize)
            .wrapping_add((param_1 as u32 as usize).wrapping_mul(0x230))
            as *mut u8;
        let mut left = param_3;
        while left > 0 {
            fn_29808344(cursor, param_2);
            cursor = cursor.add(0x230);
            left -= 1;
        }
    }
}

/// `msofd:298772be` — resize del vettore 0x248 con init `298775ea`.
pub unsafe fn fn_298772be(this: *mut u8, param_1: i32, param_2: i32) {
    local_1b58_resize_vec(
        this,
        param_1 as u32,
        param_2,
        0x248,
        fn_298775ea,
        Some(local_1b58_destroy_298775c5),
    );
}

/// `msofd:298775ea` — inizializza `param_2` elementi 0x248 con `298770e0`.
pub unsafe fn fn_298775ea(param_1: *mut u8, param_2: i32) {
    let bytes = (param_2 as u32).wrapping_mul(0x248) as usize;
    if !param_1.is_null() && bytes != 0 {
        std::ptr::write_bytes(param_1, 0, bytes);
    }
    let mut cursor = param_1;
    let mut left = param_2;
    loop {
        if left <= 0 {
            break;
        }
        fn_298770e0(cursor);
        cursor = cursor.add(0x248);
        left -= 1;
    }
}

/// `msofd:298774b0` — inserisce `param_3` elementi 0x248 nella posizione data.
pub unsafe fn fn_298774b0(
    this: *mut u8,
    param_1: i32,
    param_2: *const u8,
    param_3: i32,
) {
    let len = rd32(this, 4) as i32;
    if param_1 < len {
        fn_298772be(this, param_3.wrapping_add(len), -1);
        let base = rd32(this, 0) as usize;
        if base == 0 {
            return;
        }
        let src = base.wrapping_add((param_1 as u32 as usize).wrapping_mul(0x248));
        let dst = base.wrapping_add(
            (param_1.wrapping_add(param_3) as u32 as usize).wrapping_mul(0x248),
        );
        let bytes = (len.wrapping_sub(param_1) as usize).wrapping_mul(0x248);
        std::ptr::copy(src as *const u8, dst as *mut u8, bytes);
        fn_298775ea(dst as *mut u8, param_3);
    } else {
        fn_298772be(this, param_1.wrapping_add(param_3), -1);
    }
    if param_3 != 0 {
        let mut cursor = (rd32(this, 0) as usize)
            .wrapping_add((param_1 as u32 as usize).wrapping_mul(0x248))
            as *mut u8;
        let mut left = param_3;
        loop {
            if left == 0 {
                break;
            }
            fn_29808818(cursor, param_2);
            cursor = cursor.add(0x248);
            left -= 1;
        }
    }
}

/// `msofd:298d988e` — resize del vettore 0x248 con init `298d9e03`.
pub unsafe fn fn_298d988e(this: *mut u8, param_1: i32, param_2: i32) {
    local_1b58_resize_vec(
        this,
        param_1 as u32,
        param_2,
        0x248,
        fn_298d9e03,
        Some(local_1b58_destroy_298d9dde),
    );
}

/// `msofd:298d9e03` — inizializza `param_2` elementi 0x248 con `298d900a`.
pub unsafe fn fn_298d9e03(param_1: *mut u8, param_2: i32) {
    let bytes = (param_2 as u32).wrapping_mul(0x248) as usize;
    if !param_1.is_null() && bytes != 0 {
        std::ptr::write_bytes(param_1, 0, bytes);
    }
    let mut cursor = param_1;
    for _ in 0..param_2.max(0) {
        fn_298d900a(cursor);
        cursor = cursor.add(0x248);
    }
}

/// `msofd:298d9a80` — inserisce `param_3` elementi 0x248 nella posizione data.
pub unsafe fn fn_298d9a80(
    this: *mut u8,
    param_1: i32,
    param_2: *const u8,
    param_3: i32,
) {
    let len = rd32(this, 4) as i32;
    if param_1 < len {
        fn_298d988e(this, param_3.wrapping_add(len), -1);
        let base = rd32(this, 0) as usize;
        if base == 0 {
            return;
        }
        let src = base.wrapping_add((param_1 as u32 as usize).wrapping_mul(0x248));
        let dst = base.wrapping_add(
            (param_1.wrapping_add(param_3) as u32 as usize).wrapping_mul(0x248),
        );
        let bytes = (len.wrapping_sub(param_1) as usize).wrapping_mul(0x248);
        std::ptr::copy(src as *const u8, dst as *mut u8, bytes);
        fn_298d9e03(dst as *mut u8, param_3);
    } else {
        fn_298d988e(this, param_1.wrapping_add(param_3), -1);
    }
    if param_3 != 0 {
        let mut cursor = (rd32(this, 0) as usize)
            .wrapping_add((param_1 as u32 as usize).wrapping_mul(0x248))
            as *mut u8;
        for _ in 0..param_3.max(0) {
            fn_29808a1c(cursor, param_2);
            cursor = cursor.add(0x248);
        }
    }
}

/// `msofd:298d9294` — resize del vettore 0x238 con init `298d9c92`.
pub unsafe fn fn_298d9294(this: *mut u8, param_1: i32, param_2: i32) {
    local_1b58_resize_vec(
        this,
        param_1 as u32,
        param_2,
        0x238,
        fn_298d9c92,
        Some(local_1b58_destroy_298d9c6d),
    );
}

/// `msofd:298d9c92` — inizializza elementi 0x238 con vtable `29941090`.
pub unsafe fn fn_298d9c92(param_1: *mut u8, param_2: i32) {
    let bytes = (param_2 as u32).wrapping_mul(0x238) as usize;
    if !param_1.is_null() && bytes != 0 {
        std::ptr::write_bytes(param_1, 0, bytes);
    }
    let mut cursor = param_1;
    let mut left = param_2;
    while left > 0 {
        fn_298080d4(cursor);
        wr32(cursor, 0x230, 0);
        local_1b53_vtable(cursor, core::ptr::addr_of!(VTABLE_29941090));
        cursor = cursor.add(0x238);
        left -= 1;
    }
}

/// `msofd:298d945a` — inserisce elementi 0x238 e copia il campo `+0x230`.
pub unsafe fn fn_298d945a(
    this: *mut u8,
    param_1: i32,
    param_2: *const u8,
    param_3: i32,
) {
    let len = rd32(this, 4) as i32;
    if param_1 < len {
        fn_298d9294(this, param_3.wrapping_add(len), -1);
        let base = rd32(this, 0) as usize;
        if base == 0 {
            return;
        }
        let src = base.wrapping_add((param_1 as u32 as usize).wrapping_mul(0x238));
        let dst = base.wrapping_add(
            (param_1.wrapping_add(param_3) as u32 as usize).wrapping_mul(0x238),
        );
        let bytes = (len.wrapping_sub(param_1) as usize).wrapping_mul(0x238);
        std::ptr::copy(src as *const u8, dst as *mut u8, bytes);
        fn_298d9c92(dst as *mut u8, param_3);
    } else {
        fn_298d9294(this, param_1.wrapping_add(param_3), -1);
    }
    if param_3 != 0 {
        let mut cursor = (rd32(this, 0) as usize)
            .wrapping_add((param_1 as u32 as usize).wrapping_mul(0x238))
            as *mut u8;
        let mut left = param_3;
        while left > 0 {
            fn_29808344(cursor, param_2);
            wr32(cursor, 0x230, rd32(param_2, 0x230));
            cursor = cursor.add(0x238);
            left -= 1;
        }
    }
}

/// `msofd:298d9591` — resize del vettore 0x238 con init `298d9d69`.
pub unsafe fn fn_298d9591(this: *mut u8, param_1: i32, param_2: i32) {
    local_1b58_resize_vec(
        this,
        param_1 as u32,
        param_2,
        0x238,
        fn_298d9d69,
        Some(local_1b58_destroy_298d9d44),
    );
}

/// `msofd:298d9d69` — inizializza elementi 0x238 con vtable `29941010`.
pub unsafe fn fn_298d9d69(param_1: *mut u8, param_2: i32) {
    let bytes = (param_2 as u32).wrapping_mul(0x238) as usize;
    if !param_1.is_null() && bytes != 0 {
        std::ptr::write_bytes(param_1, 0, bytes);
    }
    let mut cursor = param_1;
    for _ in 0..param_2.max(0) {
        fn_298080d4(cursor);
        wr32(cursor, 0x230, 0xffff_ffff);
        local_1b53_vtable(cursor, core::ptr::addr_of!(VTABLE_29941010));
        cursor = cursor.add(0x238);
    }
}

/// `msofd:298d9757` — inserisce elementi 0x238 e copia il campo `+0x230`.
pub unsafe fn fn_298d9757(
    this: *mut u8,
    param_1: i32,
    param_2: *const u8,
    param_3: i32,
) {
    let len = rd32(this, 4) as i32;
    if param_1 < len {
        fn_298d9591(this, param_3.wrapping_add(len), -1);
        let base = rd32(this, 0) as usize;
        if base == 0 {
            return;
        }
        let src = base.wrapping_add((param_1 as u32 as usize).wrapping_mul(0x238));
        let dst = base.wrapping_add(
            (param_1.wrapping_add(param_3) as u32 as usize).wrapping_mul(0x238),
        );
        let bytes = (len.wrapping_sub(param_1) as usize).wrapping_mul(0x238);
        std::ptr::copy(src as *const u8, dst as *mut u8, bytes);
        fn_298d9d69(dst as *mut u8, param_3);
    } else {
        fn_298d9591(this, param_1.wrapping_add(param_3), -1);
    }
    if param_3 != 0 {
        let mut cursor = (rd32(this, 0) as usize)
            .wrapping_add((param_1 as u32 as usize).wrapping_mul(0x238))
            as *mut u8;
        let mut left = param_3;
        loop {
            if left == 0 {
                break;
            }
            fn_29808344(cursor, param_2);
            wr32(cursor, 0x230, rd32(param_2, 0x230));
            cursor = cursor.add(0x238);
            left -= 1;
        }
    }
}

/// `msofd:2984242a` — resize del vettore 0x238 con init `298427c1`.
pub unsafe fn fn_2984242a(this: *mut u8, param_1: i32, param_2: i32) {
    local_1b58_resize_vec(
        this,
        param_1 as u32,
        param_2,
        0x238,
        fn_298427c1,
        Some(local_1b58_destroy_2984279c),
    );
}

/// `msofd:298427c1` — inizializza elementi 0x238 con vtable `29940f90`.
pub unsafe fn fn_298427c1(param_1: *mut u8, param_2: i32) {
    let bytes = (param_2 as u32).wrapping_mul(0x238) as usize;
    if !param_1.is_null() && bytes != 0 {
        std::ptr::write_bytes(param_1, 0, bytes);
    }
    let mut cursor = param_1;
    let mut left = param_2;
    while left > 0 {
        fn_298080d4(cursor);
        wr32(cursor, 0x230, 0xffff_ffff);
        wr32(cursor, 0x234, 0xffff_ffff);
        local_1b53_vtable(cursor, core::ptr::addr_of!(VTABLE_29940F90));
        cursor = cursor.add(0x238);
        left -= 1;
    }
}

/// `msofd:29842639` — inserisce elementi 0x238 e copia `+0x230`/`+0x234`.
pub unsafe fn fn_29842639(
    this: *mut u8,
    param_1: i32,
    param_2: *const u8,
    param_3: i32,
) {
    let len = rd32(this, 4) as i32;
    if param_1 < len {
        fn_2984242a(this, param_3.wrapping_add(len), -1);
        let base = rd32(this, 0) as usize;
        if base == 0 {
            return;
        }
        let src = base.wrapping_add((param_1 as u32 as usize).wrapping_mul(0x238));
        let dst = base.wrapping_add(
            (param_1.wrapping_add(param_3) as u32 as usize).wrapping_mul(0x238),
        );
        let bytes = (len.wrapping_sub(param_1) as usize).wrapping_mul(0x238);
        std::ptr::copy(src as *const u8, dst as *mut u8, bytes);
        fn_298427c1(dst as *mut u8, param_3);
    } else {
        fn_2984242a(this, param_1.wrapping_add(param_3), -1);
    }
    if param_3 != 0 {
        let mut cursor = (rd32(this, 0) as usize)
            .wrapping_add((param_1 as u32 as usize).wrapping_mul(0x238))
            as *mut u8;
        for _ in 0..param_3.max(0) {
            fn_29808344(cursor, param_2);
            wr32(cursor, 0x230, rd32(param_2, 0x230));
            wr32(cursor, 0x234, rd32(param_2, 0x234));
            cursor = cursor.add(0x238);
        }
    }
}

/// `msofd:299224ec` — resize del vettore 0x50 con init `29922c66`.
pub unsafe fn fn_299224ec(this: *mut u8, param_1: i32, param_2: i32) {
    local_1b58_resize_vec(
        this,
        param_1 as u32,
        param_2,
        0x50,
        fn_29922c66,
        None,
    );
}

/// `msofd:29922c66` — inizializza `param_2` elementi 0x50 con `29922225`.
pub unsafe fn fn_29922c66(param_1: *mut u8, param_2: i32) {
    let bytes = (param_2 as u32).wrapping_mul(0x50) as usize;
    if !param_1.is_null() && bytes != 0 {
        std::ptr::write_bytes(param_1, 0, bytes);
    }
    let mut cursor = param_1;
    let mut left = param_2;
    while left > 0 {
        fn_29922225(cursor);
        cursor = cursor.add(0x50);
        left -= 1;
    }
}

/// `msofd:29922651` — inserisce `param_3` elementi 0x50 nella posizione data.
pub unsafe fn fn_29922651(
    this: *mut u8,
    param_1: i32,
    param_2: *const u8,
    param_3: i32,
) {
    let len = rd32(this, 4) as i32;
    if param_1 < len {
        fn_299224ec(this, param_3.wrapping_add(len), -1);
        let base = rd32(this, 0) as usize;
        if base == 0 {
            return;
        }
        let src = base.wrapping_add((param_1 as u32 as usize).wrapping_mul(0x50));
        let dst = base.wrapping_add(
            (param_1.wrapping_add(param_3) as u32 as usize).wrapping_mul(0x50),
        );
        let bytes = (len.wrapping_sub(param_1) as usize).wrapping_mul(0x50);
        std::ptr::copy(src as *const u8, dst as *mut u8, bytes);
        fn_29922c66(dst as *mut u8, param_3);
    } else {
        fn_299224ec(this, param_1.wrapping_add(param_3), -1);
    }
    if param_3 != 0 {
        let mut cursor = (rd32(this, 0) as usize)
            .wrapping_add((param_1 as u32 as usize).wrapping_mul(0x50))
            as *mut u8;
        let mut left = param_3;
        while left > 0 {
            fn_29922302(cursor, param_2);
            cursor = cursor.add(0x50);
            left -= 1;
        }
    }
}

/// `msofd:29922770` — resize del vettore 0x30 con init `29922da7`.
pub unsafe fn fn_29922770(this: *mut u8, param_1: i32, param_2: i32) {
    local_1b58_resize_vec(
        this,
        param_1 as u32,
        param_2,
        0x30,
        fn_29922da7,
        None,
    );
}

/// `msofd:29922da7` — inizializza `param_2` elementi 0x30 con `29922373`.
pub unsafe fn fn_29922da7(param_1: *mut u8, param_2: i32) {
    let bytes = (param_2 as u32).wrapping_mul(0x30) as usize;
    if !param_1.is_null() && bytes != 0 {
        std::ptr::write_bytes(param_1, 0, bytes);
    }
    let mut cursor = param_1;
    let mut left = param_2;
    loop {
        if left <= 0 {
            break;
        }
        fn_29922373(cursor);
        cursor = cursor.add(0x30);
        left -= 1;
    }
}

/// `msofd:2992288e` — inserisce `param_3` elementi 0x30 nella posizione data.
pub unsafe fn fn_2992288e(
    this: *mut u8,
    param_1: i32,
    param_2: *const u8,
    param_3: i32,
) {
    let len = rd32(this, 4) as i32;
    if param_1 < len {
        fn_29922770(this, param_3.wrapping_add(len), -1);
        let base = rd32(this, 0) as usize;
        if base == 0 {
            return;
        }
        let src = base.wrapping_add((param_1 as u32 as usize).wrapping_mul(0x30));
        let dst = base.wrapping_add(
            (param_1.wrapping_add(param_3) as u32 as usize).wrapping_mul(0x30),
        );
        let bytes = (len.wrapping_sub(param_1) as usize).wrapping_mul(0x30);
        std::ptr::copy(src as *const u8, dst as *mut u8, bytes);
        fn_29922da7(dst as *mut u8, param_3);
    } else {
        fn_29922770(this, param_1.wrapping_add(param_3), -1);
    }
    if param_3 != 0 {
        let mut cursor = (rd32(this, 0) as usize)
            .wrapping_add((param_1 as u32 as usize).wrapping_mul(0x30))
            as *mut u8;
        let mut left = param_3;
        loop {
            if left == 0 {
                break;
            }
            fn_29922ac3(cursor, param_2);
            cursor = cursor.add(0x30);
            left -= 1;
        }
    }
}

/// `msofd:298e80ab` — resize del vettore di coppie da 8 byte.
pub unsafe fn fn_298e80ab(this: *mut u8, param_1: u32, param_2: u32) {
    local_1b58_resize_vec(
        this,
        param_1,
        param_2 as i32,
        8,
        local_1b58_init_298e850e,
        None,
    );
}

/// `msofd:298e81b5` — inserisce `param_3` coppie da 8 byte nella posizione data.
pub unsafe fn fn_298e81b5(
    this: *mut u8,
    param_1: i32,
    param_2: *const u8,
    param_3: u32,
) {
    let len = rd32(this, 4) as i32;
    if param_1 < len {
        fn_298e80ab(
            this,
            (len as u32).wrapping_add(param_3),
            0xffff_ffff,
        );
        let base = rd32(this, 0) as usize;
        if base == 0 {
            return;
        }
        let src = base.wrapping_add((param_1 as u32 as usize).wrapping_mul(8));
        let dst = base.wrapping_add(
            ((param_1 as u32).wrapping_add(param_3) as usize).wrapping_mul(8),
        );
        let bytes = (len.wrapping_sub(param_1) as usize).wrapping_mul(8);
        std::ptr::copy(src as *const u8, dst as *mut u8, bytes);
        fn_298e850e(dst as *mut u32, param_3);
    } else {
        fn_298e80ab(
            this,
            (param_1 as u32).wrapping_add(param_3),
            0xffff_ffff,
        );
    }
    if param_3 != 0 {
        let mut cursor = (rd32(this, 0) as usize)
            .wrapping_add((param_1 as u32 as usize).wrapping_mul(8))
            as *mut u8;
        for _ in 0..param_3 {
            (cursor as *mut u64).write_unaligned((param_2 as *const u64).read_unaligned());
            cursor = cursor.add(8);
        }
    }
}

/// `msofd:298e82a5` — resize del vettore di record da 0x10 byte.
pub unsafe fn fn_298e82a5(this: *mut u8, param_1: u32, param_2: i32) {
    local_1b58_resize_vec(
        this,
        param_1,
        param_2,
        0x10,
        local_1b58_init_298e8571,
        Some(fn_298e854f),
    );
}

/// `msofd:298e8403` — inserisce `param_3` record da 0x10 byte.
pub unsafe fn fn_298e8403(
    this: *mut u8,
    param_1: i32,
    param_2: *const u8,
    param_3: u32,
) {
    let len = rd32(this, 4) as i32;
    if param_1 < len {
        fn_298e82a5(
            this,
            (len as u32).wrapping_add(param_3),
            -1,
        );
        let base = rd32(this, 0) as usize;
        if base == 0 {
            return;
        }
        let src = base.wrapping_add((param_1 as u32 as usize).wrapping_mul(0x10));
        let dst = base.wrapping_add(
            ((param_1 as u32).wrapping_add(param_3) as usize).wrapping_mul(0x10),
        );
        let bytes = (len.wrapping_sub(param_1) as usize).wrapping_mul(0x10);
        std::ptr::copy(src as *const u8, dst as *mut u8, bytes);
        fn_298e8571(dst as *mut u32, param_3);
    } else {
        fn_298e82a5(
            this,
            (param_1 as u32).wrapping_add(param_3),
            -1,
        );
    }
    if param_3 != 0 {
        let mut cursor = (rd32(this, 0) as usize)
            .wrapping_add((param_1 as u32 as usize).wrapping_mul(0x10))
            as *mut u8;
        let mut left = param_3;
        while left > 0 {
            std::ptr::copy_nonoverlapping(param_2, cursor, 0x10);
            cursor = cursor.add(0x10);
            left -= 1;
        }
    }
}

/// `msofd:2990c707` — rimette un nodo nella lista libera e aggiorna il contatore.
pub unsafe fn fn_2990c707(this: *mut u8, param_1: *mut u32) {
    param_1.write_unaligned(rd32(this, 0xc));
    let count = rd32(this, 8).wrapping_sub(1);
    wr32(this, 8, count);
    wr32(this, 0xc, param_1 as usize as u32);
    if count == 0 {
        fn_2990c720(this);
    }
}

/// `msofd:2990c66a` — cancella la voce hash con chiave `param_1`.
pub unsafe fn fn_2990c66a(this: *mut u8, param_1: u32) -> u32 {
    let table = rd32(this, 0) as usize;
    if table != 0 {
        let bucket = ((param_1 >> 4) % rd32(this, 4)) as usize;
        let mut link = (table + bucket * 4) as *mut u32;
        let mut node = link.read_unaligned() as *mut u32;
        while !node.is_null() {
            if node.add(2).read_unaligned() == param_1 {
                link.write_unaligned(node.read_unaligned());
                fn_2990c707(this, node);
                return 1;
            }
            link = node;
            node = node.read_unaligned() as *mut u32;
        }
    }
    0
}

// ---------------------------------------------------------------------------
// Lotto 1B-59: completamenti delle famiglie vettoriali 1B-58, deleghe
// virtuali, lookup/erase e refcount. Le vtable sono lette dall'oggetto, non
// vengono introdotte nuove tabelle o enumerazioni PE; gli offset degli init
// 0x238 restano +0x230/+0x234.
// ---------------------------------------------------------------------------

type Local1b59VCall0 = unsafe extern "C" fn(*mut u8);
type Local1b59VCall1 = unsafe extern "C" fn(*mut u8, i32);
type Local1b59VCallRet0 = unsafe extern "C" fn(*mut u8) -> i32;
type Local1b59VCallRetPtr = unsafe extern "C" fn(*mut u8, i32) -> *mut u8;

unsafe fn local_1b59_vfn(obj: *mut u8, byte_offset: usize) -> usize {
    let vtable = (obj as *const u32).read_unaligned() as usize;
    ((vtable.wrapping_add(byte_offset)) as *const u32).read_unaligned() as usize
}

unsafe fn local_1b59_vcall0(obj: *mut u8, byte_offset: usize) {
    let method: Local1b59VCall0 = core::mem::transmute(local_1b59_vfn(obj, byte_offset));
    method(obj);
}

unsafe fn local_1b59_vcall1(obj: *mut u8, byte_offset: usize, arg: i32) {
    let method: Local1b59VCall1 = core::mem::transmute(local_1b59_vfn(obj, byte_offset));
    method(obj, arg);
}

unsafe fn local_1b59_vcall0_ret(obj: *mut u8, byte_offset: usize) -> i32 {
    let method: Local1b59VCallRet0 = core::mem::transmute(local_1b59_vfn(obj, byte_offset));
    method(obj)
}

unsafe fn local_1b59_vcall1_ret_ptr(obj: *mut u8, byte_offset: usize, arg: i32) -> *mut u8 {
    let method: Local1b59VCallRetPtr = core::mem::transmute(local_1b59_vfn(obj, byte_offset));
    method(obj, arg)
}

/// `msofd:29808f1e` — accoda un elemento 0x230 e restituisce l'indice.
pub unsafe fn fn_29808f1e(this: *mut u8, param_1: *const u8) -> i32 {
    let index = rd32(this, 4) as i32;
    fn_29808d8a(this, index.wrapping_add(1), -1);
    let slot = (rd32(this, 0) as usize)
        .wrapping_add((index as u32 as usize).wrapping_mul(0x230)) as *mut u8;
    fn_29808344(slot, param_1);
    index
}

/// `msofd:29808f4a` — sostituisce il contenuto con `param_1[1]` elementi 0x230.
pub unsafe fn fn_29808f4a(this: *mut u8, param_1: *const u8) {
    let count = rd32(param_1, 4) as i32;
    fn_29808d8a(this, count, -1);
    let bytes = (count as u32 as usize).wrapping_mul(0x230);
    if bytes != 0 {
        let src = rd32(param_1, 0) as usize as *const u8;
        let dst = rd32(this, 0) as usize as *mut u8;
        if !src.is_null() && !dst.is_null() {
            std::ptr::copy_nonoverlapping(src, dst, bytes);
        }
    }
}

/// `msofd:298425be` — inserisce un elemento 0x238 e copia `+0x230`/`+0x234`.
pub unsafe fn fn_298425be(this: *mut u8, param_1: i32, param_2: *const u8) {
    if rd32(this, 4) as i32 <= param_1 {
        fn_2984242a(this, param_1.wrapping_add(1), -1);
    }
    let slot = (rd32(this, 0) as usize)
        .wrapping_add((param_1 as u32 as usize).wrapping_mul(0x238)) as *mut u8;
    fn_29808344(slot, param_2);
    wr32(slot, 0x230, rd32(param_2, 0x230));
    wr32(slot, 0x234, rd32(param_2, 0x234));
}

/// `msofd:29842607` — sostituisce il contenuto con `param_1[1]` elementi 0x238.
pub unsafe fn fn_29842607(this: *mut u8, param_1: *const u8) {
    let count = rd32(param_1, 4) as i32;
    fn_2984242a(this, count, -1);
    let bytes = (count as u32 as usize).wrapping_mul(0x238);
    if bytes != 0 {
        let src = rd32(param_1, 0) as usize as *const u8;
        let dst = rd32(this, 0) as usize as *mut u8;
        if !src.is_null() && !dst.is_null() {
            std::ptr::copy_nonoverlapping(src, dst, bytes);
        }
    }
}

/// `msofd:29877452` — accoda un elemento 0x248 e restituisce l'indice.
pub unsafe fn fn_29877452(this: *mut u8, param_1: *const u8) -> i32 {
    let index = rd32(this, 4) as i32;
    fn_298772be(this, index.wrapping_add(1), -1);
    let slot = (rd32(this, 0) as usize)
        .wrapping_add((index as u32 as usize).wrapping_mul(0x248)) as *mut u8;
    fn_29808818(slot, param_1);
    index
}

/// `msofd:2987747e` — sostituisce il contenuto con `param_1[1]` elementi 0x248.
pub unsafe fn fn_2987747e(this: *mut u8, param_1: *const u8) {
    let count = rd32(param_1, 4) as i32;
    fn_298772be(this, count, -1);
    let bytes = (count as u32 as usize).wrapping_mul(0x248);
    if bytes != 0 {
        let src = rd32(param_1, 0) as usize as *const u8;
        let dst = rd32(this, 0) as usize as *mut u8;
        if !src.is_null() && !dst.is_null() {
            std::ptr::copy_nonoverlapping(src, dst, bytes);
        }
    }
}

/// `msofd:298d9428` — sostituisce il contenuto con `param_1[1]` elementi 0x238.
pub unsafe fn fn_298d9428(this: *mut u8, param_1: *const u8) {
    let count = rd32(param_1, 4) as i32;
    fn_298d9294(this, count, -1);
    let bytes = (count as u32 as usize).wrapping_mul(0x238);
    if bytes != 0 {
        let src = rd32(param_1, 0) as usize as *const u8;
        let dst = rd32(this, 0) as usize as *mut u8;
        if !src.is_null() && !dst.is_null() {
            std::ptr::copy_nonoverlapping(src, dst, bytes);
        }
    }
}

/// `msofd:298d9725` — sostituisce il contenuto con `param_1[1]` elementi 0x238.
pub unsafe fn fn_298d9725(this: *mut u8, param_1: *const u8) {
    let count = rd32(param_1, 4) as i32;
    fn_298d9591(this, count, -1);
    let bytes = (count as u32 as usize).wrapping_mul(0x238);
    if bytes != 0 {
        let src = rd32(param_1, 0) as usize as *const u8;
        let dst = rd32(this, 0) as usize as *mut u8;
        if !src.is_null() && !dst.is_null() {
            std::ptr::copy_nonoverlapping(src, dst, bytes);
        }
    }
}

/// `msofd:298d9a22` — accoda un elemento 0x248 e restituisce l'indice.
pub unsafe fn fn_298d9a22(this: *mut u8, param_1: *const u8) -> i32 {
    let index = rd32(this, 4) as i32;
    fn_298d988e(this, index.wrapping_add(1), -1);
    let slot = (rd32(this, 0) as usize)
        .wrapping_add((index as u32 as usize).wrapping_mul(0x248)) as *mut u8;
    fn_29808a1c(slot, param_1);
    index
}

/// `msofd:298d9a4e` — sostituisce il contenuto con `param_1[1]` elementi 0x248.
pub unsafe fn fn_298d9a4e(this: *mut u8, param_1: *const u8) {
    let count = rd32(param_1, 4) as i32;
    fn_298d988e(this, count, -1);
    let bytes = (count as u32 as usize).wrapping_mul(0x248);
    if bytes != 0 {
        let src = rd32(param_1, 0) as usize as *const u8;
        let dst = rd32(this, 0) as usize as *mut u8;
        if !src.is_null() && !dst.is_null() {
            std::ptr::copy_nonoverlapping(src, dst, bytes);
        }
    }
}

/// `msofd:298d9c30` — inserisce un elemento 0x238 e copia `+0x230`.
pub unsafe fn fn_298d9c30(this: *mut u8, param_1: i32, param_2: *const u8) {
    if rd32(this, 4) as i32 <= param_1 {
        fn_298d9294(this, param_1.wrapping_add(1), -1);
    }
    let slot = (rd32(this, 0) as usize)
        .wrapping_add((param_1 as u32 as usize).wrapping_mul(0x238)) as *mut u8;
    fn_29808344(slot, param_2);
    wr32(slot, 0x230, rd32(param_2, 0x230));
}

/// `msofd:298d9d07` — inserisce un elemento 0x238 e copia `+0x230`.
pub unsafe fn fn_298d9d07(this: *mut u8, param_1: i32, param_2: *const u8) {
    if rd32(this, 4) as i32 <= param_1 {
        fn_298d9591(this, param_1.wrapping_add(1), -1);
    }
    let slot = (rd32(this, 0) as usize)
        .wrapping_add((param_1 as u32 as usize).wrapping_mul(0x238)) as *mut u8;
    fn_29808344(slot, param_2);
    wr32(slot, 0x230, rd32(param_2, 0x230));
}

/// `msofd:298e83d4` — sostituisce il contenuto con `param_1[1]` record 0x10.
pub unsafe fn fn_298e83d4(this: *mut u8, param_1: *const u8) {
    let count = rd32(param_1, 4) as i32;
    fn_298e82a5(this, count as u32, -1);
    let bytes = (count as u32 as usize).wrapping_mul(0x10);
    if bytes != 0 {
        let src = rd32(param_1, 0) as usize as *const u8;
        let dst = rd32(this, 0) as usize as *mut u8;
        if !src.is_null() && !dst.is_null() {
            std::ptr::copy_nonoverlapping(src, dst, bytes);
        }
    }
}

/// `msofd:29922627` — accoda un elemento 0x50 e restituisce l'indice.
pub unsafe fn fn_29922627(this: *mut u8, param_1: *const u8) -> i32 {
    let index = rd32(this, 4) as i32;
    fn_299224ec(this, index.wrapping_add(1), -1);
    let slot = (rd32(this, 0) as usize)
        .wrapping_add((index as u32 as usize).wrapping_mul(0x50)) as *mut u8;
    fn_29922302(slot, param_1);
    index
}

/// `msofd:298076ac` — traduce il flag di stato nel valore `short` richiesto.
pub unsafe fn fn_298076ac(this: *mut u8, param_1: *mut u16) -> u32 {
    if rd32(this, 0x90) == 1 {
        match fn_29801b58(this) {
            0 => *param_1 = 1,
            1 => *param_1 = 0,
            _ => {}
        }
    } else {
        let object = rd32(this, 0x2dc) as *mut u8;
        let value = local_1b59_vcall0_ret(object, 8);
        *param_1 = if value != 0 { 0xffff } else { 0 };
    }
    0
}

/// `msofd:29807e9e` — rilascia il vecchio oggetto e installa `param_1`.
pub unsafe fn fn_29807e9e(this: *mut u8, param_1: *mut u8) {
    let old = rd32(this, 0x2d8) as *mut u8;
    if !old.is_null() {
        local_1b59_vcall1(old, 0, 1);
    }
    wr32(this, 0x2d8, param_1 as usize as u32);
}

/// `msofd:298082ca` — azzera i contatori, chiama il reset della vtable a
/// `+0xa8` e imposta `+0xb8` a -1.
pub unsafe fn fn_298082ca(param_1: *mut u8) {
    wr32(param_1, 0xb0, 0);
    wr32(param_1, 0xb4, 0);
    let object = rd32(param_1, 0xa8) as *mut u8;
    local_1b59_vcall0(object, 0x18);
    wr32(param_1, 0xb8, 0xffff_ffff);
}

/// `msofd:2980baf1` — dword a `+0x10` dell'elemento selezionato, o -1.
pub unsafe fn fn_2980baf1(param_1: *mut u8) -> u32 {
    let current = rd32(param_1, 0x8c) as i32;
    if current >= 0 {
        let object = rd32(param_1, 0x2d8) as *mut u8;
        let count = local_1b59_vcall0_ret(object, 0x24);
        if current < count {
            let record = local_1b59_vcall1_ret_ptr(object, 4, current);
            return rd32(record as *const u8, 0x10);
        }
    }
    0xffff_ffff
}

/// `msofd:2980bb61` — cerca per codice l'oggetto nell'array a `+0x94`.
pub unsafe fn fn_2980bb61(
    this: *mut u8,
    param_1: *const u32,
    param_2: *mut u32,
) -> u32 {
    let key = param_1.read_unaligned() as i32;
    let count = rd32(this, 0x98) as i32;
    param_2.write_unaligned(0);
    let mut index = 0i32;
    while index < count {
        let base = rd32(this, 0x94) as *const u8;
        let object = rd32(base, (index as u32 as usize).wrapping_mul(4)) as *mut u8;
        if local_1b59_vcall0_ret(object, 0x24) == key {
            param_2.write_unaligned(object as usize as u32);
            return 1;
        }
        index = index.wrapping_add(1);
    }
    0
}

/// `msofd:29811c4d` — azzera le due dword di ogni slot da 0x20.
pub unsafe fn fn_29811c4d(param_1: *mut u8) {
    let mut count = local_1b59_vcall0_ret(param_1, 0xc);
    if count > 0 {
        let mut index = 0i32;
        let mut offset = 0usize;
        loop {
            let base = rd32(param_1, 0x18) as *mut u8;
            wr32(base, offset.wrapping_add(0xc), 0xffff_ffff);
            wr32(base, offset.wrapping_add(0x10), 0xffff_ffff);
            index = index.wrapping_add(1);
            offset = offset.wrapping_add(0x20);
            count = local_1b59_vcall0_ret(param_1, 0xc);
            if index >= count {
                break;
            }
        }
    }
}

/// `msofd:29812558` — dword a `+0x24` dello slot, o -1.
pub unsafe fn fn_29812558(this: *mut u8, param_1: i32) -> i32 {
    let count = local_1b59_vcall0_ret(this, 0xc);
    if param_1 == -1 {
        if count == 1 {
            return rd32(this, 0x24) as i32;
        }
    } else if param_1 < count {
        let offset = (param_1 as u32 as usize)
            .wrapping_mul(0x20)
            .wrapping_add(0x24);
        return rd32(this, offset) as i32;
    }
    -1
}

/// `msofd:29812587` — variante con il campo `+4` e il contatore `+0x6c`.
pub unsafe fn fn_29812587(this: *mut u8, param_1: i32) -> i32 {
    let count = local_1b59_vcall0_ret(this, 0xc);
    if param_1 == -1 {
        let base = rd32(this, 4);
        if base != 0 {
            return rd32(base as *const u8, 0x6c) as i32;
        }
        if count == 1 {
            return rd32(this, 0x24) as i32;
        }
    } else if count != -1 && param_1 < count {
        let offset = (param_1 as u32 as usize)
            .wrapping_mul(0x20)
            .wrapping_add(0x24);
        return rd32(this, offset) as i32;
    }
    -1
}

/// `msofd:29863d55` — salva l'oggetto a `+0x248` e chiama il riferimento a
/// `+0x2a0`.
pub unsafe fn fn_29863d55(this: *mut u8, param_1: *mut u8) -> u32 {
    wr32(this, 0x248, param_1 as usize as u32);
    let object = (param_1 as usize).wrapping_add(0x2a0) as *mut u8;
    local_1b59_vcall0(object, 4);
    0
}

/// `msofd:29811c81` — cerca `param_1` nel vettore a `+0x18`.
pub unsafe fn fn_29811c81(this: *mut u8, param_1: i32) -> u32 {
    let mut count = local_1b59_vcall0_ret(this, 0xc);
    if count > 0 {
        let mut index = 0i32;
        let mut buffer = [0u32; 8];
        loop {
            let entry = fn_29809091(
                this.add(0x18) as *const u8,
                buffer.as_mut_ptr(),
                index,
            );
            let value = rd32(entry as *const u8, 8) as i32;
            fn_298fc46c();
            if value == param_1 {
                return 1;
            }
            index = index.wrapping_add(1);
            count = local_1b59_vcall0_ret(this, 0xc);
            if index >= count {
                break;
            }
        }
    }
    0
}

/// `msofd:29811dd6` — dword `+8` dell'elemento selezionato, o -1.
pub unsafe fn fn_29811dd6(this: *mut u8, param_1: i32) -> u32 {
    let count = local_1b59_vcall0_ret(this, 0xc);
    let mut buffer = [0u32; 8];
    let value;
    if param_1 == -1 {
        if count != 1 {
            return 0xffff_ffff;
        }
        let entry = fn_29809091(this.add(0x18) as *const u8, buffer.as_mut_ptr(), 0);
        value = rd32(entry as *const u8, 8);
    } else {
        if count <= param_1 {
            return 0xffff_ffff;
        }
        let entry = fn_29809091(
            this.add(0x18) as *const u8,
            buffer.as_mut_ptr(),
            param_1,
        );
        value = rd32(entry as *const u8, 8);
    }
    fn_298fc46c();
    value
}

/// `msofd:29811e30` — variante con il campo `+4` e il contatore `+0x6c`.
pub unsafe fn fn_29811e30(this: *mut u8, param_1: i32) -> u32 {
    let count = local_1b59_vcall0_ret(this, 0xc);
    let mut buffer = [0u32; 8];
    let value;
    if param_1 == -1 {
        let base = rd32(this, 4);
        if base != 0 {
            return rd32(base as *const u8, 0x6c);
        }
        if count != 1 {
            return 0xffff_ffff;
        }
        let entry = fn_29809091(this.add(0x18) as *const u8, buffer.as_mut_ptr(), 0);
        value = rd32(entry as *const u8, 8);
    } else {
        if count <= param_1 {
            return 0xffff_ffff;
        }
        let entry = fn_29809091(
            this.add(0x18) as *const u8,
            buffer.as_mut_ptr(),
            param_1,
        );
        value = rd32(entry as *const u8, 8);
    }
    fn_298fc46c();
    value
}

/// `msofd:29813e1c` — distrugge `param_2` elementi 0x28 e compatta la coda.
pub unsafe fn fn_29813e1c(this: *mut u8, param_1: i32, param_2: i32) {
    let base = rd32(this, 0) as *mut u8;
    let mut cursor = base.add((param_1 as u32 as usize).wrapping_mul(0x28));
    let remaining = (rd32(this, 4) as i32)
        .wrapping_sub(param_1)
        .wrapping_sub(param_2);
    let mut destroyed = 0i32;
    while destroyed < param_2 {
        local_1b59_vcall1(cursor, 0, 0);
        cursor = cursor.add(0x28);
        destroyed = destroyed.wrapping_add(1);
    }
    if remaining != 0 {
        let src = base.add(
            ((param_1 as u32).wrapping_add(param_2 as u32) as usize)
                .wrapping_mul(0x28),
        );
        let dst = base.add((param_1 as u32 as usize).wrapping_mul(0x28));
        std::ptr::copy_nonoverlapping(src, dst, (remaining as usize).wrapping_mul(0x28));
    }
    wr32(this, 4, rd32(this, 4).wrapping_sub(param_2 as u32));
}

/// `msofd:29813e92` — distrugge tutti gli elementi 0x28 e libera il buffer.
pub unsafe fn fn_29813e92(param_1: *mut u8) {
    let base = rd32(param_1, 0) as *mut u8;
    if !base.is_null() {
        let count = rd32(param_1, 4) as i32;
        let mut cursor = base;
        let mut index = 0i32;
        while index < count {
            local_1b59_vcall1(cursor, 0, 0);
            cursor = cursor.add(0x28);
            index = index.wrapping_add(1);
        }
        fn_29904b62(base);
    }
}

/// `msofd:298e45ea` — salva il riferimento a `+0x198` e incrementa `+0`.
pub unsafe fn fn_298e45ea(this: *mut u8, param_1: *mut u8) {
    wr32(this, 8, param_1 as usize as u32);
    let object = (param_1 as usize).wrapping_add(0x198) as *mut u8;
    local_1b59_vcall0(object, 4);
    wr32(this, 0, rd32(this, 0).wrapping_add(1));
}

/// `msofd:298e4609` — salva il riferimento a `+0x37c` e incrementa `+4`.
pub unsafe fn fn_298e4609(this: *mut u8, param_1: *mut u8) {
    wr32(this, 0xc, param_1 as usize as u32);
    let object = (param_1 as usize).wrapping_add(0x37c) as *mut u8;
    local_1b59_vcall0(object, 4);
    wr32(this, 4, rd32(this, 4).wrapping_add(1));
}


// ---------------------------------------------------------------------------
// Lotto 1B-60: copie/accessi virtuali, contenitori hash, distruttori e due
// routine aritmetiche. Le vtable sono lette dall'oggetto; non si introducono
// nuove tabelle, strutture o dati PE. Per i due corpi con `unaff_retaddr`
// l'argomento nascosto e' reso esplicito come `retaddr`.
// ---------------------------------------------------------------------------

type Local1b60VCallU64 = unsafe extern "C" fn(*mut u8, u64);
type Local1b60VCall2 = unsafe extern "C" fn(*mut u8, u32, u32);
type Local1b60VCallRetF64 = unsafe extern "C" fn(*mut u8) -> f64;
type Local1b60VCallPtrRet = unsafe extern "C" fn(*mut u8, *mut u8, i32) -> i32;
type Local1b60Compare = unsafe extern "C" fn(*const u8, *const u8) -> i32;

unsafe fn local_1b60_vcall_u64(obj: *mut u8, byte_offset: usize, arg: u64) {
    let method: Local1b60VCallU64 = core::mem::transmute(local_1b59_vfn(obj, byte_offset));
    method(obj, arg);
}

unsafe fn local_1b60_vcall2(obj: *mut u8, byte_offset: usize, arg1: u32, arg2: u32) {
    let method: Local1b60VCall2 = core::mem::transmute(local_1b59_vfn(obj, byte_offset));
    method(obj, arg1, arg2);
}

unsafe fn local_1b60_vcall0_f64(obj: *mut u8, byte_offset: usize) -> f64 {
    let method: Local1b60VCallRetF64 = core::mem::transmute(local_1b59_vfn(obj, byte_offset));
    method(obj)
}

unsafe fn local_1b60_vcall_ptr_ret(
    obj: *mut u8,
    byte_offset: usize,
    arg: *mut u8,
    value: i32,
) -> i32 {
    let method: Local1b60VCallPtrRet = core::mem::transmute(local_1b59_vfn(obj, byte_offset));
    method(obj, arg, value)
}

/// `msofd:29803a46` — delega virtuale e decremento del contatore.
pub unsafe fn fn_29803a46(this: *mut u8, param_1: u32, retaddr: i32) -> u32 {
    let object = rd32(this, 0x2d8) as *mut u8;
    if !object.is_null() {
        local_1b59_vcall1(object, 0x20, param_1 as i32);
    }
    if retaddr < rd32(this, 0x8c) as i32 {
        wr32(this, 0x8c, rd32(this, 0x8c).wrapping_sub(1));
    }
    1
}

/// `msofd:298076f3` — ciclo di avanzamento con callback virtuale.
pub unsafe fn fn_298076f3(
    this: *mut u8,
    param_1: *mut i32,
    param_2: i32,
    retaddr: i32,
) -> i32 {
    param_1.write_unaligned(0);
    loop {
        let object = rd32(this, 0x2dc) as *mut u8;
        let status = if param_2 == 0 {
            local_1b59_vcall0_ret(object, 8)
        } else {
            local_1b59_vcall0_ret(object, 0xc)
        };
        if status != 0 {
            return 0;
        }
        if param_2 != 0 && rd32(this, 0x80) != 0 {
            wr32(this, 0x8c, rd32(this, 0x8c).wrapping_sub(1));
        }
        let result = local_1b60_vcall_ptr_ret(this, 0x38, param_1 as *mut u8, 0);
        if result < 0 {
            return result;
        }
        if param_1.read_unaligned() != 0 {
            return 0;
        }
        if retaddr == 0 {
            local_1b59_vcall1(object, 0x14, 1);
        } else {
            local_1b59_vcall0(object, 0x18);
        }
    }
}

/// `msofd:298082b8` — chiama il metodo virtuale `+0x24` se l'oggetto esiste.
pub unsafe fn fn_298082b8(param_1: *const u8) -> u32 {
    let object = rd32(param_1, 0x2d8) as *mut u8;
    if object.is_null() {
        0
    } else {
        local_1b59_vcall0_ret(object, 0x24) as u32
    }
}

/// `msofd:2980873a` — scambia i campi 0x230..0x244 con l'interfaccia.
pub unsafe fn fn_2980873a(this: *mut u8, param_1: *mut u8) {
    fn_29808142(this, param_1);
    let old = (this.add(0x230) as *const u64).read_unaligned();
    let value = local_1b60_vcall0_f64(param_1, 0x28);
    (this.add(0x230) as *mut f64).write_unaligned(value);
    local_1b60_vcall_u64(param_1, 0x4c, old);
    let old = (this.add(0x238) as *const u64).read_unaligned();
    let value = local_1b60_vcall0_f64(param_1, 0x2c);
    (this.add(0x238) as *mut f64).write_unaligned(value);
    local_1b60_vcall_u64(param_1, 0x50, old);
    let old = rd32(this, 0x240);
    let value = local_1b59_vcall0_ret(param_1, 0x30) as u32;
    wr32(this, 0x240, value);
    local_1b59_vcall1(param_1, 0x54, old as i32);
    let old = rd32(this, 0x244);
    let value = local_1b59_vcall0_ret(param_1, 0x34) as u32;
    wr32(this, 0x244, value);
    local_1b59_vcall1(param_1, 0x58, old as i32);
}

/// `msofd:2980893e` — variante con i getter/setter 0x38..0x68.
pub unsafe fn fn_2980893e(this: *mut u8, param_1: *mut u8) {
    fn_29808142(this, param_1);
    let old = (this.add(0x230) as *const u64).read_unaligned();
    let value = local_1b60_vcall0_f64(param_1, 0x38);
    (this.add(0x230) as *mut f64).write_unaligned(value);
    local_1b60_vcall_u64(param_1, 0x5c, old);
    let old = (this.add(0x238) as *const u64).read_unaligned();
    let value = local_1b60_vcall0_f64(param_1, 0x3c);
    (this.add(0x238) as *mut f64).write_unaligned(value);
    local_1b60_vcall_u64(param_1, 0x60, old);
    let old = rd32(this, 0x240);
    let value = local_1b59_vcall0_ret(param_1, 0x40) as u32;
    wr32(this, 0x240, value);
    local_1b59_vcall1(param_1, 0x64, old as i32);
    let old = rd32(this, 0x244);
    let value = local_1b59_vcall0_ret(param_1, 0x44) as u32;
    wr32(this, 0x244, value);
    local_1b59_vcall1(param_1, 0x68, old as i32);
}

/// `msofd:29808b42` — copia due dword e restituisce le precedenti in blocco.
pub unsafe fn fn_29808b42(this: *mut u8, param_1: *mut u8) {
    fn_29808142(this, param_1);
    let old_230 = rd32(this, 0x230);
    let new_230 = local_1b59_vcall0_ret(param_1, 0x20) as u32;
    wr32(this, 0x230, new_230);
    let old_234 = rd32(this, 0x234);
    let new_234 = local_1b59_vcall0_ret(param_1, 0x24) as u32;
    wr32(this, 0x234, new_234);
    local_1b60_vcall2(param_1, 0x48, old_234, old_230);
}

/// `msofd:2980cd95` — percorre la tabella e richiama `+0xc` sotto soglia.
pub unsafe fn fn_2980cd95(this: *mut u8, param_1: i32) -> u32 {
    let mut local_c = if rd32(this, 8) != 0 { -1i32 } else { 0i32 };
    let mut local_10 = 0i32;
    let mut local_8 = 0u32;
    while local_c != 0 {
        fn_29813f46(
            this,
            &mut local_c,
            &mut local_10,
            &mut local_8 as *mut u32 as *mut i32,
        );
        if local_8 != 0 && param_1 < rd32(local_8 as *const u8, 4) as i32 {
            local_1b59_vcall1(local_8 as *mut u8, 0xc, 0);
        }
    }
    0
}

/// `msofd:2980ce00` — elimina una chiave o svuota la tabella.
pub unsafe fn fn_2980ce00(this: *mut u8, param_1: u32) -> u32 {
    if param_1 == 0xffff_ffff {
        let mut local_c = if rd32(this, 8) != 0 { -1i32 } else { 0i32 };
        let mut key = param_1;
        let mut local_8 = 0u32;
        while local_c != 0 {
            fn_29813f46(
                this,
                &mut local_c,
                &mut key as *mut u32 as *mut i32,
                &mut local_8 as *mut u32 as *mut i32,
            );
            fn_29813f05(this, key);
            if local_8 != 0 {
                local_1b59_vcall1(local_8 as *mut u8, 0, 1);
            }
        }
    } else {
        let mut local_8 = 0u32;
        if fn_29813ec4(this, param_1, &mut local_8) != 0 {
            fn_29813f05(this, param_1);
            if local_8 != 0 {
                local_1b59_vcall1(local_8 as *mut u8, 0, 1);
            }
        }
    }
    0
}
unsafe fn local_1b60_destroy_126a3(this: *mut u8) {
    let count = rd32(this, 0x18) as i32;
    let mut index = 0i32;
    while index < count {
        fn_298084a4(this.add(0x1c + (index as usize).wrapping_mul(0x20)));
        index = index.wrapping_add(1);
    }
    wr32(this, 0x18, 0xffff_ffff);
    wr32(this, 4, 0);
}

/// `msofd:29811cd3` — riempie gli slot vuoti con gli indici dell'interfaccia.
pub unsafe fn fn_29811cd3(this: *mut u8, param_1: *mut i32) {
    fn_29811c4d(this);
    if param_1.is_null() {
        return;
    }
    let outer = local_1b59_vcall0_ret(param_1 as *mut u8, 0x24);
    let inner = local_1b59_vcall0_ret(this, 0xc);
    let mut filled = 0i32;
    let mut i = 0i32;
    while i < outer {
        let mut j = 0i32;
        let mut off = 0usize;
        while j < inner {
            let base = rd32(this, 0x18) as *mut u8;
            let slot = base.add(off);
            if rd32(slot, 0xc) == 0xffff_ffff {
                let record = local_1b59_vcall1_ret_ptr(param_1 as *mut u8, 4, i);
                if rd32(record, 0x10) == rd32(slot, 8) {
                    filled = filled.wrapping_add(1);
                    wr32(slot, 0xc, i as u32);
                    if filled == inner {
                        return;
                    }
                }
            }
            j = j.wrapping_add(1);
            off = off.wrapping_add(0x20);
        }
        i = i.wrapping_add(1);
    }
}

/// `msofd:29811f27` — copia i campi e i record 0x20 dell'interfaccia.
pub unsafe fn fn_29811f27(this: *mut u8, param_1: *mut i32) -> i32 {
    wr32(this, 4, local_1b59_vcall0_ret(param_1 as *mut u8, 4) as u32);
    wr32(this, 0x10, local_1b59_vcall0_ret(param_1 as *mut u8, 0x14) as u32);
    wr32(this, 0xc, local_1b59_vcall0_ret(param_1 as *mut u8, 8) as u32);
    wr32(this, 8, local_1b59_vcall0_ret(param_1 as *mut u8, 0x10) as u32);
    wr32(this, 0x14, local_1b59_vcall0_ret(param_1 as *mut u8, 0x18) as u32);
    let count = local_1b59_vcall0_ret(param_1 as *mut u8, 0xc);
    if count > 0 {
        let base = rd32(this, 0x18) as *mut u8;
        let source = param_1 as *const u8;
        let mut index = 0i32;
        while index < count {
            std::ptr::copy_nonoverlapping(
                source.add(0x1c + (index as usize).wrapping_mul(0x20)),
                base.add((index as usize).wrapping_mul(0x20)),
                0x20,
            );
            index = index.wrapping_add(1);
        }
    }
    if local_1b59_vcall0_ret(param_1 as *mut u8, 0xc) == -1 {
        wr32(this, 4, 0);
    }
    this as usize as i32
}

/// `msofd:298122f1` — inizializza l'oggetto dalla sorgente e dal record.
pub unsafe fn fn_298122f1(
    this: *mut u8,
    param_1: *mut i32,
    param_2: u32,
    param_3: *const u32,
    param_4: i32,
    param_5: u32,
    param_6: u32,
) -> u32 {
    wr32(this, 0xc, 1);
    wr32(this, 4, param_1 as usize as u32);
    wr32(this, 0x10, param_2);
    wr32(this, 0x14, param_5);
    if param_1.is_null() {
        wr32(this, 8, 0xffff_ffff);
        wr32(this, 0x18, 0xffff_ffff);
    } else {
        let owner = param_1.add(0x21).read_unaligned() as *mut u8;
        let key = local_1b59_vcall0_ret(param_1 as *mut u8, 0x28) as u32;
        let value = fn_29810081(owner, key);
        wr32(this, 8, rd32(value as *const u8, 0x20));
        let resolved = if param_4 == -1 {
            param_1.add(0x1b).read_unaligned()
        } else {
            param_4
        };
        wr32(this, 0x24, resolved as u32);
        wr32(this, 0x20, param_5);
        wr32(this, 0x38, param_6);
        wr32(this, 0x1c, param_2);
        wr32(this, 0x30, param_3.read_unaligned());
        wr32(this, 0x34, param_3.add(1).read_unaligned());
        wr32(this, 0x18, 1);
    }
    0
}
/// `msofd:2981248a` — associa gli indici dell'interfaccia agli slot 0x20.
pub unsafe fn fn_2981248a(this: *mut u8, param_1: *mut i32) {
    if rd32(this, 0x18) == 0xffff_ffff {
        return;
    }
    fn_2981243b(this);
    if param_1.is_null() {
        return;
    }
    let outer = local_1b59_vcall0_ret(param_1 as *mut u8, 0x24);
    let count = rd32(this, 0x18) as i32;
    let mut filled = 0i32;
    let mut i = 0i32;
    while i < outer {
        let mut j = 0i32;
        let mut off = 0usize;
        while j < count {
            let slot = this.add(0x28 + off);
            if rd32(slot, 0) == 0xffff_ffff {
                let record = local_1b59_vcall1_ret_ptr(param_1 as *mut u8, 4, i);
                if rd32(record, 0x10) == rd32(this, 0x24 + off) {
                    filled = filled.wrapping_add(1);
                    wr32(slot, 0, i as u32);
                    if filled == count {
                        return;
                    }
                }
            }
            j = j.wrapping_add(1);
            off = off.wrapping_add(0x20);
        }
        i = i.wrapping_add(1);
    }
}

/// `msofd:29812612` — copia i campi e fino a quindici record da 0x20.
pub unsafe fn fn_29812612(this: *mut u8, param_1: *mut i32) -> i32 {
    wr32(this, 4, local_1b59_vcall0_ret(param_1 as *mut u8, 4) as u32);
    wr32(this, 0x10, local_1b59_vcall0_ret(param_1 as *mut u8, 0x14) as u32);
    wr32(this, 0xc, local_1b59_vcall0_ret(param_1 as *mut u8, 8) as u32);
    wr32(this, 0x18, local_1b59_vcall0_ret(param_1 as *mut u8, 0xc) as u32);
    wr32(this, 8, local_1b59_vcall0_ret(param_1 as *mut u8, 0x10) as u32);
    wr32(this, 0x14, local_1b59_vcall0_ret(param_1 as *mut u8, 0x18) as u32);
    let count = rd32(this, 0x18);
    if count == 0 || count > 0xf {
        wr32(this, 0x18, 0xffff_ffff);
        wr32(this, 4, 0);
    } else {
        let source = param_1.add(6).read_unaligned() as *const u8;
        let mut index = 0u32;
        while index < count {
            std::ptr::copy_nonoverlapping(
                source.add((index as usize).wrapping_mul(0x20)),
                this.add(0x1c + (index as usize).wrapping_mul(0x20)),
                0x20,
            );
            index = index.wrapping_add(1);
        }
    }
    this as usize as i32
}

/// `msofd:298126a3` — fonde un record e i suoi slot 0x20.
pub unsafe fn fn_298126a3(this: *mut u8, param_1: *const u8) -> u32 {
    local_1b59_vcall0(this, 0x1c);
    if rd32(this, 8) == rd32(param_1, 8) && rd32(this, 8) != 0xffff_ffff {
        wr32(this, 0x10, rd32(this, 0x10) | rd32(param_1, 0x10));
        wr32(this, 0x14, rd32(this, 0x14) | rd32(param_1, 0x14));
        wr32(this, 0xc, rd32(this, 0xc).wrapping_add(rd32(param_1, 0xc)));
        if rd32(this, 0x18) != 0xffff_ffff {
            let source_count = rd32(param_1, 0x18) as i32;
            if source_count == -1 {
                local_1b60_destroy_126a3(this);
            } else if source_count > 0 {
                let mut si = 0i32;
                while si < source_count {
                    let target = rd32(this, 0x18) as i32;
                    if target < 0 {
                        break;
                    }
                    let source = param_1.add((si as usize).wrapping_mul(0x20));
                    let mut index = 0i32;
                    while index < target {
                        if rd32(this, 0x24 + (index as usize).wrapping_mul(0x20))
                            == rd32(source, 0x24)
                        {
                            break;
                        }
                        index = index.wrapping_add(1);
                    }
                    if index < target {
                        let slot = this.add((index as usize).wrapping_mul(0x20));
                        wr32(slot, 0x1c, rd32(slot, 0x1c) | rd32(source, 0x1c));
                        wr32(slot, 0x20, rd32(slot, 0x20) | rd32(source, 0x20));
                        if rd32(this, 0x34 + (si as usize).wrapping_mul(0x20)) == 0 {
                            wr32(slot, 0x30, rd32(source, 0x30));
                            wr32(slot, 0x34, rd32(source, 0x34));
                        }
                        wr32(slot, 0x38, 0xffff_ffff);
                    } else if target > 0xe {
                        local_1b60_destroy_126a3(this);
                    } else {
                        std::ptr::copy_nonoverlapping(
                            source.add(0x1c),
                            this.add(0x1c + (target as usize).wrapping_mul(0x20)),
                            0x20,
                        );
                        wr32(this, 0x18, (target as u32).wrapping_add(1));
                    }
                    si = si.wrapping_add(1);
                }
            }
        }
        0
    } else {
        let value = rd32(param_1, 0x10);
        wr32(this, 8, 0xffff_ffff);
        wr32(this, 0x10, rd32(this, 0x10) | value | 0x8000);
        wr32(this, 0xc, rd32(this, 0xc).wrapping_add(rd32(param_1, 0xc)));
        wr32(this, 0x14, 0);
        local_1b60_destroy_126a3(this);
        1
    }
}
/// `msofd:29812a41` — rimuove l'ultimo indice e compatta il vettore.
pub unsafe fn fn_29812a41(param_1: *mut u8) -> u32 {
    let count = rd32(param_1, 0x10) as i32;
    if count > 0 {
        let value = rd32(param_1, 0x14 + (count as usize).wrapping_mul(4)) as i32;
        fn_29813e1c(param_1, value, (rd32(param_1, 4) as i32).wrapping_sub(value));
        wr32(param_1, 0x10, (count as u32).wrapping_sub(1));
    }
    0
}

/// `msofd:29812caa` — cerca un indice e lo rimuove dalla mappa.
pub unsafe fn fn_29812caa(this: *mut u8, param_1: i32) -> *mut i32 {
    if rd32(this, 4) == 0 {
        fn_2980df97(this.add(0xc), param_1);
        return core::ptr::null_mut();
    }
    let count = rd32(this, 0xac) as i32;
    if count > 0 {
        let base = rd32(this, 0xa8) as *mut i32;
        let mut index = 0i32;
        while index < count {
            if base.add(index as usize).read_unaligned() == param_1 {
                fn_2981412d(this.add(0xa8), index, 1);
                return core::ptr::null_mut();
            }
            index = index.wrapping_add(1);
        }
    }
    core::ptr::null_mut()
}

/// `msofd:29814328` — rimuove la chiave dalla tabella hash.
pub unsafe fn fn_29814328(this: *mut u8, param_1: u32) -> u32 {
    let table = rd32(this, 0) as usize;
    if table == 0 {
        return 0;
    }
    let width = rd32(this, 4);
    if width == 0 {
        return 0;
    }
    let bucket = ((param_1 >> 4) % width) as usize;
    let mut link = (table + bucket * 4) as *mut u32;
    let mut node = link.read_unaligned() as *mut u32;
    while !node.is_null() {
        if node.add(2).read_unaligned() == param_1 {
            link.write_unaligned(node.read_unaligned());
            fn_29814b1e(this, node);
            return 1;
        }
        link = node;
        node = node.read_unaligned() as *mut u32;
    }
    0
}

/// `msofd:298b2b8d` — inizializza il trasferimento e i riferimenti virtuali.
pub unsafe fn fn_298b2b8d(
    this: *mut u8,
    param_1: u32,
    param_2: u32,
    param_3: u64,
    param_4: u32,
    param_5: u32,
    param_6: *mut u8,
) {
    wr32(this, 0xc, param_1);
    (this.add(0x38) as *mut u64).write_unaligned(param_3);
    wr32(this, 0x30, param_5);
    wr32(this, 0x34, param_4);
    let old = rd32(this, 0x40) as *mut u8;
    wr32(this, 8, 0xffff_f044);
    if !old.is_null() {
        local_1b59_vcall0(old, 8);
    }
    wr32(this, 0x2c, param_2);
    wr32(this, 0x40, param_6 as usize as u32);
    local_1b59_vcall0(param_6, 4);
    wr32(this, 0x28, 1);
}

/// `msofd:298b2bdd` — legge il trasferimento e incrementa il riferimento.
pub unsafe fn fn_298b2bdd(
    this: *mut u8,
    param_1: *mut u32,
    param_2: *mut u64,
    param_3: *mut u32,
    param_4: *mut u32,
    param_5: *mut *mut u8,
) -> bool {
    let active = rd32(this, 0x28) != 0;
    if active {
        param_1.write_unaligned(rd32(this, 0x2c));
        param_2.write_unaligned((this.add(0x38) as *const u64).read_unaligned());
        param_3.write_unaligned(rd32(this, 0x34));
        param_4.write_unaligned(rd32(this, 0x30));
        let object = rd32(this, 0x40) as *mut u8;
        param_5.write_unaligned(object);
        local_1b59_vcall0(object, 4);
    }
    active
}
/// `msofd:298d8af2` — vero se il flag virtuale o il campo `+0x28` e' attivo.
pub unsafe fn fn_298d8af2(param_1: *const u8) -> u32 {
    let object = rd32(param_1, 0x2dc) as *mut u8;
    if !object.is_null() && local_1b59_vcall0_ret(object, 0x50) != 0 {
        return 1;
    }
    let inner = rd32(param_1, 0x64) as *const u8;
    if fn_29808617(rd32(inner, 0x28) as usize as *const u8) != 0 {
        1
    } else {
        0
    }
}

/// `msofd:298df4eb` — distrugge e compatta elementi da 0x38 byte.
pub unsafe fn fn_298df4eb(this: *mut u8, param_1: i32, param_2: i32) {
    let base = rd32(this, 0) as *mut u8;
    let mut cursor = base.add((param_1 as u32 as usize).wrapping_mul(0x38));
    let remaining = (rd32(this, 4) as i32)
        .wrapping_sub(param_1)
        .wrapping_sub(param_2);
    let mut destroyed = 0i32;
    while destroyed < param_2 {
        local_1b59_vcall1(cursor, 0, 0);
        cursor = cursor.add(0x38);
        destroyed = destroyed.wrapping_add(1);
    }
    if remaining != 0 {
        let src = base.add(
            ((param_1 as u32).wrapping_add(param_2 as u32) as usize).wrapping_mul(0x38),
        );
        let dst = base.add((param_1 as u32 as usize).wrapping_mul(0x38));
        std::ptr::copy_nonoverlapping(src, dst, (remaining as usize).wrapping_mul(0x38));
    }
    wr32(this, 4, rd32(this, 4).wrapping_sub(param_2 as u32));
}

/// `msofd:298df559` — distrugge tutti gli elementi da 0x38 e libera il buffer.
pub unsafe fn fn_298df559(param_1: *mut u32) {
    let base = param_1.read_unaligned() as *mut u8;
    if !base.is_null() {
        let count = param_1.add(1).read_unaligned() as i32;
        let mut cursor = base;
        let mut index = 0i32;
        while index < count {
            local_1b59_vcall1(cursor, 0, 0);
            cursor = cursor.add(0x38);
            index = index.wrapping_add(1);
        }
        fn_29904b62(base);
    }
}

/// `msofd:298df58b` — rimuove la chiave dalla tabella hash con nodo 0x38.
pub unsafe fn fn_298df58b(this: *mut u8, param_1: *const u32) -> u32 {
    let table = rd32(this, 0) as usize;
    if table == 0 {
        return 0;
    }
    let width = rd32(this, 4);
    if width == 0 {
        return 0;
    }
    let key = param_1.read_unaligned();
    let bucket = ((key >> 4) % width) as usize;
    let mut link = (table + bucket * 4) as *mut u32;
    let mut node = link.read_unaligned() as *mut u32;
    while !node.is_null() {
        if node.add(2).read_unaligned() == key {
            link.write_unaligned(node.read_unaligned());
            fn_298df8e6(this, node);
            return 1;
        }
        link = node;
        node = node.read_unaligned() as *mut u32;
    }
    0
}

/// `msofd:298e4685` — rimuove il riferimento e chiama il distruttore `+0x198`.
pub unsafe fn fn_298e4685(this: *mut u8, param_1: u32) -> u32 {
    let count = rd32(this, 0x14) as i32;
    let base = rd32(this, 0x10) as *const u8;
    let mut index = 0i32;
    while index < count {
        let entry = base
            .add((index as usize).wrapping_mul(8))
            .read_unaligned() as *mut u8;
        if !entry.is_null() && rd32(entry, 0) == param_1 {
            local_1b59_vcall0(entry.add(0x198), 8);
            fn_298e824e(this.add(0x10), index, 1);
            return 1;
        }
        index = index.wrapping_add(1);
    }
    0
}
/// `msofd:2990673f` — moltiplica un valore a 64 bit per un intero a 32 bit.
pub unsafe fn fn_2990673f(this: *const u8, param_1: *mut u32, param_2: u32) {
    let lo = rd32(this, 0);
    let hi = rd32(this, 4);
    let extra = rd32(this, 8);
    if extra != 0 {
        param_1.write_unaligned(lo);
        param_1.add(1).write_unaligned(hi);
        param_1.add(2).write_unaligned(extra);
        return;
    }
    if (lo == 0 && hi == 0) || param_2 == 0 {
        param_1.write_unaligned(0);
        param_1.add(1).write_unaligned(0);
        param_1.add(2).write_unaligned(0);
        return;
    }
    let value = (((hi as u64) << 32) | lo as u64) as i64;
    let multiplier = param_2 as i32 as i64;
    if value == i64::MIN && multiplier == 1 {
        param_1.write_unaligned(0);
        param_1.add(1).write_unaligned(0x8000_0000);
        param_1.add(2).write_unaligned(0);
        return;
    }
    if hi != 0 {
        let abs_value = (value as i128).unsigned_abs();
        let abs_multiplier = (multiplier as i128).unsigned_abs();
        let bits_value = 128 - abs_value.leading_zeros() as i32;
        let bits_multiplier = if abs_multiplier == 0 {
            0
        } else {
            128 - abs_multiplier.leading_zeros() as i32
        };
        if bits_multiplier > 0 && bits_value > 0 && (bits_multiplier - 1) + bits_value > 0x3f {
            param_1.write_unaligned(0);
            param_1.add(1).write_unaligned(0x8000_0000);
            param_1.add(2).write_unaligned(1);
            return;
        }
    }
    let product = (value as i128).wrapping_mul(multiplier as i128) as i64;
    param_1.write_unaligned(product as u32);
    param_1.add(1).write_unaligned((product as u64 >> 32) as u32);
    param_1.add(2).write_unaligned(0);
}

/// `msofd:29908bff` — rilascia il riferimento a `+0x20`.
pub unsafe fn fn_29908bff(param_1: *mut u8) {
    let object = rd32(param_1, 0x20) as *mut u8;
    if !object.is_null() {
        local_1b59_vcall1(object, 0, 1);
    }
    wr32(param_1, 0x20, 0);
}

/// `msofd:2990d070` — insertion/selection pass su record di `param_3` byte.
pub unsafe fn fn_2990d070(
    param_1: *mut u8,
    param_2: i32,
    param_3: u32,
    param_4: *const u8,
) -> i32 {
    let stride = param_3 as usize;
    if stride == 0 {
        return 1;
    }
    let end = param_1.add((param_2.wrapping_mul(param_3 as i32)) as usize);
    let mut current = param_1;
    let mut cursor = param_1;
    loop {
        cursor = cursor.add(stride);
        if (cursor as usize) >= (end as usize) {
            break;
        }
        let compare: Local1b60Compare = core::mem::transmute(param_4);
        if compare(current as *const u8, cursor as *const u8) != 0 {
            current = current.add(stride);
            if (current as usize) < (cursor as usize) {
                let mut offset = 0usize;
                while offset < stride {
                    let left = current.add(offset);
                    let right = cursor.add(offset);
                    let value = left.read();
                    left.write(right.read());
                    right.write(value);
                    offset = offset.wrapping_add(1);
                }
            }
        }
    }
    (((current as usize).wrapping_sub(param_1 as usize)) / stride + 1) as i32
}

/// `msofd:299224b2` — distrugge elementi da 0xb8 byte e libera il buffer.
pub unsafe fn fn_299224b2(param_1: *mut u32) {
    let base = param_1.read_unaligned() as *mut u8;
    if !base.is_null() {
        let count = param_1.add(1).read_unaligned() as i32;
        let mut cursor = base;
        let mut index = 0i32;
        while index < count {
            local_1b59_vcall1(cursor, 0, 0);
            cursor = cursor.add(0xb8);
            index = index.wrapping_add(1);
        }
        fn_29904b62(base);
    }
}

/// `msofd:299248ec` — arrotonda/riduce un intero a 64 bit secondo `param_5`.
pub fn fn_299248ec(param_1: u32, param_2: u32, param_3: u32, param_4: u32, param_5: i32) -> i64 {
    let value = (((param_2 as u64) << 32) | param_1 as u64) as i64;
    let divisor = (((param_4 as u64) << 32) | param_3 as u64) as i64;
    if divisor == 0 {
        return 0;
    }
    let remainder = value.wrapping_rem(divisor);
    if remainder == 0 {
        return value;
    }
    if param_5 == 1 {
        let half = divisor / 2;
        if half == 0 {
            return value;
        }
        let multiple = value.wrapping_sub(value.wrapping_rem(half));
        let rest = multiple.wrapping_rem(divisor);
        if rest < 0 {
            multiple.wrapping_sub(half)
        } else if rest > 0 {
            multiple.wrapping_add(half)
        } else {
            multiple
        }
    } else {
        let reduced = value.wrapping_sub(remainder);
        if param_5 == 2 {
            if value < 0 {
                reduced
            } else {
                reduced.wrapping_add(divisor)
            }
        } else if value < 0 {
            reduced.wrapping_sub(divisor)
        } else {
            reduced
        }
    }
}

/// `msofd:29840a0d` — predicato sui primi due campi del contesto.
pub unsafe fn fn_29840a0d(context: *const u8) -> u32 {
    let first = (context as *const i32).read_unaligned();
    let second = (context.add(8) as *const i32).read_unaligned();
    if first > 0 && second != 0 {
        1
    } else {
        0
    }
}

/// `msofd:29801a4e` — handler Catch: indirizzo di continuazione `0x29801a0f`.
pub fn fn_29801a4e() -> u32 {
    0x2980_1a0f
}

/// `msofd:2980c73f` — handler Catch: indirizzo di continuazione `0x2980c72b`.
pub fn fn_2980c73f() -> u32 {
    0x2980_c72b
}

/// `msofd:2980c860` — handler Catch: indirizzo di continuazione `0x2980c84c`.
pub fn fn_2980c860() -> u32 {
    0x2980_c84c
}

/// `msofd:2980defe` — handler Catch: indirizzo di continuazione `0x2980deec`.
pub fn fn_2980defe() -> u32 {
    0x2980_deec
}

/// `msofd:2980e640` — handler Catch: indirizzo di continuazione `0x2980e62c`.
pub fn fn_2980e640() -> u32 {
    0x2980_e62c
}

/// `msofd:2980e6f3` — handler Catch: indirizzo di continuazione `0x2980e6df`.
pub fn fn_2980e6f3() -> u32 {
    0x2980_e6df
}

/// `msofd:2980eb43` — handler Catch: indirizzo di continuazione `0x2980eb50`.
pub fn fn_2980eb43() -> u32 {
    0x2980_eb50
}

/// `msofd:29811a85` — handler Catch: indirizzo di continuazione `0x29811a77`.
pub fn fn_29811a85() -> u32 {
    0x2981_1a77
}

/// `msofd:29811b56` — handler Catch: indirizzo di continuazione `0x29811b36`.
pub fn fn_29811b56() -> u32 {
    0x2981_1b36
}

/// `msofd:29811c40` — handler Catch: indirizzo di continuazione `0x29811c20`.
pub fn fn_29811c40() -> u32 {
    0x2981_1c20
}

/// `msofd:298123f8` — handler Catch: indirizzo di continuazione `0x298123e4`.
pub fn fn_298123f8() -> u32 {
    0x2981_23e4
}

/// `msofd:29813593` — handler Catch: indirizzo di continuazione `0x29813581`.
pub fn fn_29813593() -> u32 {
    0x2981_3581
}

/// `msofd:29815e8d` — handler Catch: indirizzo di continuazione `0x29815e7b`.
pub fn fn_29815e8d() -> u32 {
    0x2981_5e7b
}

/// `msofd:29816016` — handler Catch: indirizzo di continuazione `0x29816002`.
pub fn fn_29816016() -> u32 {
    0x2981_6002
}

/// `msofd:298160bb` — handler Catch: indirizzo di continuazione `0x298160a7`.
pub fn fn_298160bb() -> u32 {
    0x2981_60a7
}

/// `msofd:298165d8` — handler Catch: indirizzo di continuazione `0x298165b8`.
pub fn fn_298165d8() -> u32 {
    0x2981_65b8
}

/// `msofd:2981678b` — handler Catch: indirizzo di continuazione `0x2981676b`.
pub fn fn_2981678b() -> u32 {
    0x2981_676b
}

/// `msofd:2981686b` — handler Catch: indirizzo di continuazione `0x2981684b`.
pub fn fn_2981686b() -> u32 {
    0x2981_684b
}

/// `msofd:2981694e` — handler Catch: indirizzo di continuazione `0x2981692e`.
pub fn fn_2981694e() -> u32 {
    0x2981_692e
}

/// `msofd:2981c4a8` — handler Catch: indirizzo di continuazione `0x2981c484`.
pub fn fn_2981c4a8() -> u32 {
    0x2981_c484
}

/// `msofd:2981e792` — handler Catch: indirizzo di continuazione `0x2981e762`.
pub fn fn_2981e792() -> u32 {
    0x2981_e762
}

/// `msofd:29825a05` — handler Catch: indirizzo di continuazione `0x298259e1`.
pub fn fn_29825a05() -> u32 {
    0x2982_59e1
}

/// `msofd:298274cc` — handler Catch: indirizzo di continuazione `0x298274a8`.
pub fn fn_298274cc() -> u32 {
    0x2982_74a8
}

/// `msofd:29828858` — handler Catch: indirizzo di continuazione `0x29828835`.
pub fn fn_29828858() -> u32 {
    0x2982_8835
}

/// `msofd:29829ac9` — handler Catch: indirizzo di continuazione `0x29829aa5`.
pub fn fn_29829ac9() -> u32 {
    0x2982_9aa5
}

/// `msofd:2982abfb` — handler Catch: indirizzo di continuazione `0x2982abd7`.
pub fn fn_2982abfb() -> u32 {
    0x2982_abd7
}

/// `msofd:2982c5e1` — handler Catch: indirizzo di continuazione `0x2982c5be`.
pub fn fn_2982c5e1() -> u32 {
    0x2982_c5be
}

/// `msofd:2982d4ed` — handler Catch: indirizzo di continuazione `0x2982d4c9`.
pub fn fn_2982d4ed() -> u32 {
    0x2982_d4c9
}

/// `msofd:2982e801` — handler Catch: indirizzo di continuazione `0x2982e7dd`.
pub fn fn_2982e801() -> u32 {
    0x2982_e7dd
}

/// `msofd:29830284` — handler Catch: indirizzo di continuazione `0x29830261`.
pub fn fn_29830284() -> u32 {
    0x2983_0261
}

// ---------------------------------------------------------------------------
// Lotto 1B-62: trenta wrapper COM QueryInterface della famiglia 2982..298a.
// Ogni funzione interroga lo slot 0 con l'IID `DAT_` indicato, applica la base
// del decompilato (byte = delta int * 4) e rilascia con lo slot 2. I marker IID
// sono statici: il contenuto dei GUID non e' nel corpus e non viene inventato.
// ---------------------------------------------------------------------------

type Local1b62QueryInterface =
    unsafe extern "system" fn(*mut u8, *const u8, *mut *mut u8) -> i32;
type Local1b62Release = unsafe extern "system" fn(*mut u8) -> u32;

// IID `DAT_29940530`: marcatore statico, provenienza dal decompilato di `29825a12`.
#[allow(non_upper_case_globals)]
static DAT_29940530: [u8; 16] = [0; 16];
// IID `DAT_299409a0`: marcatore statico, provenienza dal decompilato di `2982ac08`.
#[allow(non_upper_case_globals)]
static DAT_299409a0: [u8; 16] = [0; 16];
// IID `DAT_29940b50`: marcatore statico, provenienza dal decompilato di `2982e80e`.
#[allow(non_upper_case_globals)]
static DAT_29940b50: [u8; 16] = [0; 16];
// IID `DAT_29940a00`: marcatore statico, provenienza dal decompilato di `2983227d`.
#[allow(non_upper_case_globals)]
static DAT_29940a00: [u8; 16] = [0; 16];
// IID `DAT_29940a30`: marcatore statico, provenienza dal decompilato di `29835cd2`.
#[allow(non_upper_case_globals)]
static DAT_29940a30: [u8; 16] = [0; 16];
// IID `DAT_29940580`: marcatore statico, provenienza dal decompilato di `2983f1fd`.
#[allow(non_upper_case_globals)]
static DAT_29940580: [u8; 16] = [0; 16];
// IID `DAT_299409d0`: marcatore statico, provenienza dal decompilato di `29844a29`.
#[allow(non_upper_case_globals)]
static DAT_299409d0: [u8; 16] = [0; 16];
// IID `DAT_29940450`: marcatore statico, provenienza dal decompilato di `298476a2`.
#[allow(non_upper_case_globals)]
static DAT_29940450: [u8; 16] = [0; 16];
// IID `DAT_299405f0`: marcatore statico, provenienza dal decompilato di `2984b5e0`.
#[allow(non_upper_case_globals)]
static DAT_299405f0: [u8; 16] = [0; 16];
// IID `DAT_299405c0`: marcatore statico, provenienza dal decompilato di `2984fb8a`.
#[allow(non_upper_case_globals)]
static DAT_299405c0: [u8; 16] = [0; 16];
// IID `DAT_29940940`: marcatore statico, provenienza dal decompilato di `298538a2`.
#[allow(non_upper_case_globals)]
static DAT_29940940: [u8; 16] = [0; 16];
// IID `DAT_299406c0`: marcatore statico, provenienza dal decompilato di `29859021`.
#[allow(non_upper_case_globals)]
static DAT_299406c0: [u8; 16] = [0; 16];
// IID `DAT_299406f0`: marcatore statico, provenienza dal decompilato di `2985da5a`.
#[allow(non_upper_case_globals)]
static DAT_299406f0: [u8; 16] = [0; 16];
// IID `DAT_29940810`: marcatore statico, provenienza dal decompilato di `298621be`.
#[allow(non_upper_case_globals)]
static DAT_29940810: [u8; 16] = [0; 16];
// IID `DAT_29940400`: marcatore statico, provenienza dal decompilato di `29863e63`.
#[allow(non_upper_case_globals)]
static DAT_29940400: [u8; 16] = [0; 16];
// IID `DAT_29940bb0`: marcatore statico, provenienza dal decompilato di `2986dfe7`.
#[allow(non_upper_case_globals)]
static DAT_29940bb0: [u8; 16] = [0; 16];
// IID `DAT_299404f0`: marcatore statico, provenienza dal decompilato di `29872cda`.
#[allow(non_upper_case_globals)]
static DAT_299404f0: [u8; 16] = [0; 16];
// IID `DAT_29940500`: marcatore statico, provenienza dal decompilato di `29874f4b`.
#[allow(non_upper_case_globals)]
static DAT_29940500: [u8; 16] = [0; 16];
// IID `DAT_29940970`: marcatore statico, provenienza dal decompilato di `2987a76a`.
#[allow(non_upper_case_globals)]
static DAT_29940970: [u8; 16] = [0; 16];
// IID `DAT_29940840`: marcatore statico, provenienza dal decompilato di `2987fa2a`.
#[allow(non_upper_case_globals)]
static DAT_29940840: [u8; 16] = [0; 16];
// IID `DAT_29940720`: marcatore statico, provenienza dal decompilato di `298834de`.
#[allow(non_upper_case_globals)]
static DAT_29940720: [u8; 16] = [0; 16];
// IID `DAT_29940a90`: marcatore statico, provenienza dal decompilato di `29886e9e`.
#[allow(non_upper_case_globals)]
static DAT_29940a90: [u8; 16] = [0; 16];
// IID `DAT_299404b0`: marcatore statico, provenienza dal decompilato di `2988a7bd`.
#[allow(non_upper_case_globals)]
static DAT_299404b0: [u8; 16] = [0; 16];
// IID `DAT_299408a0`: marcatore statico, provenienza dal decompilato di `2988e0db`.
#[allow(non_upper_case_globals)]
static DAT_299408a0: [u8; 16] = [0; 16];
// IID `DAT_29940910`: marcatore statico, provenienza dal decompilato di `29895fe1`.
#[allow(non_upper_case_globals)]
static DAT_29940910: [u8; 16] = [0; 16];
// IID `DAT_29940a60`: marcatore statico, provenienza dal decompilato di `2989abe5`.
#[allow(non_upper_case_globals)]
static DAT_29940a60: [u8; 16] = [0; 16];
// IID `DAT_29940b20`: marcatore statico, provenienza dal decompilato di `2989e899`.
#[allow(non_upper_case_globals)]
static DAT_29940b20: [u8; 16] = [0; 16];
// IID `DAT_299407c0`: marcatore statico, provenienza dal decompilato di `298a2cd7`.
#[allow(non_upper_case_globals)]
static DAT_299407c0: [u8; 16] = [0; 16];
// IID `DAT_29940780`: marcatore statico, provenienza dal decompilato di `298a6ee3`.
#[allow(non_upper_case_globals)]
static DAT_29940780: [u8; 16] = [0; 16];
// IID `DAT_29940790`: marcatore statico, provenienza dal decompilato di `298aaf78`.
#[allow(non_upper_case_globals)]
static DAT_29940790: [u8; 16] = [0; 16];

/// `msofd:29825a12` — wrapper COM QueryInterface: IID `DAT_29940530`,
/// base `-0x2e0` byte (`-0xb8` int); release slot 2.
pub unsafe fn fn_29825a12(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940530.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x2e0);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:2982ac08` — wrapper COM QueryInterface: IID `DAT_299409a0`,
/// base `-0x2e0` byte (`-0xb8` int); release slot 2.
pub unsafe fn fn_2982ac08(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_299409a0.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x2e0);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:2982e80e` — wrapper COM QueryInterface: IID `DAT_29940b50`,
/// base `-0x2e0` byte (`-0xb8` int); release slot 2.
pub unsafe fn fn_2982e80e(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940b50.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x2e0);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:2983227d` — wrapper COM QueryInterface: IID `DAT_29940a00`,
/// base `-0x2e0` byte (`-0xb8` int); release slot 2.
pub unsafe fn fn_2983227d(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940a00.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x2e0);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:29835cd2` — wrapper COM QueryInterface: IID `DAT_29940a30`,
/// base `-0x2e0` byte (`-0xb8` int); release slot 2.
pub unsafe fn fn_29835cd2(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940a30.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x2e0);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:2983f1fd` — wrapper COM QueryInterface: IID `DAT_29940580`,
/// base `-0x318` byte (`-0xc6` int); release slot 2.
pub unsafe fn fn_2983f1fd(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940580.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x318);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:29844a29` — wrapper COM QueryInterface: IID `DAT_299409d0`,
/// base `-0x2e0` byte (`-0xb8` int); release slot 2.
pub unsafe fn fn_29844a29(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_299409d0.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x2e0);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:298476a2` — wrapper COM QueryInterface: IID `DAT_29940450`,
/// base `-0x2ec` byte (`-0xbb` int); release slot 2.
pub unsafe fn fn_298476a2(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940450.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x2ec);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:2984b5e0` — wrapper COM QueryInterface: IID `DAT_299405f0`,
/// base `-0x2e0` byte (`-0xb8` int); release slot 2.
pub unsafe fn fn_2984b5e0(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_299405f0.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x2e0);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:2984fb8a` — wrapper COM QueryInterface: IID `DAT_299405c0`,
/// base `-0x2e0` byte (`-0xb8` int); release slot 2.
pub unsafe fn fn_2984fb8a(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_299405c0.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x2e0);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:298538a2` — wrapper COM QueryInterface: IID `DAT_29940940`,
/// base `-0x2e0` byte (`-0xb8` int); release slot 2.
pub unsafe fn fn_298538a2(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940940.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x2e0);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:29859021` — wrapper COM QueryInterface: IID `DAT_299406c0`,
/// base `-0x2e0` byte (`-0xb8` int); release slot 2.
pub unsafe fn fn_29859021(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_299406c0.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x2e0);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:2985da5a` — wrapper COM QueryInterface: IID `DAT_299406f0`,
/// base `-0x2e0` byte (`-0xb8` int); release slot 2.
pub unsafe fn fn_2985da5a(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_299406f0.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x2e0);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:298621be` — wrapper COM QueryInterface: IID `DAT_29940810`,
/// base `-0x2e0` byte (`-0xb8` int); release slot 2.
pub unsafe fn fn_298621be(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940810.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x2e0);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:29863e63` — wrapper COM QueryInterface: IID `DAT_29940400`,
/// base `-0xc2c` byte (`-0x30b` int); release slot 2.
pub unsafe fn fn_29863e63(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940400.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0xc2c);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:2986dfe7` — wrapper COM QueryInterface: IID `DAT_29940bb0`,
/// base `-0x2e0` byte (`-0xb8` int); release slot 2.
pub unsafe fn fn_2986dfe7(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940bb0.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x2e0);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:29872cda` — wrapper COM QueryInterface: IID `DAT_299404f0`,
/// base `-0x2f0` byte (`-0xbc` int); release slot 2.
pub unsafe fn fn_29872cda(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_299404f0.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x2f0);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:29874f4b` — wrapper COM QueryInterface: IID `DAT_29940500`,
/// base `-0x314` byte (`-0xc5` int); release slot 2.
pub unsafe fn fn_29874f4b(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940500.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x314);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:2987a76a` — wrapper COM QueryInterface: IID `DAT_29940970`,
/// base `-0x2e0` byte (`-0xb8` int); release slot 2.
pub unsafe fn fn_2987a76a(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940970.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x2e0);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:2987fa2a` — wrapper COM QueryInterface: IID `DAT_29940840`,
/// base `-0x2e0` byte (`-0xb8` int); release slot 2.
pub unsafe fn fn_2987fa2a(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940840.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x2e0);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:298834de` — wrapper COM QueryInterface: IID `DAT_29940720`,
/// base `-0x2e0` byte (`-0xb8` int); release slot 2.
pub unsafe fn fn_298834de(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940720.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x2e0);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:29886e9e` — wrapper COM QueryInterface: IID `DAT_29940a90`,
/// base `-0x2e0` byte (`-0xb8` int); release slot 2.
pub unsafe fn fn_29886e9e(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940a90.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x2e0);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:2988a7bd` — wrapper COM QueryInterface: IID `DAT_299404b0`,
/// base `-0x2e0` byte (`-0xb8` int); release slot 2.
pub unsafe fn fn_2988a7bd(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_299404b0.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x2e0);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:2988e0db` — wrapper COM QueryInterface: IID `DAT_299408a0`,
/// base `-0x2e0` byte (`-0xb8` int); release slot 2.
pub unsafe fn fn_2988e0db(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_299408a0.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x2e0);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:29895fe1` — wrapper COM QueryInterface: IID `DAT_29940910`,
/// base `-0x2e0` byte (`-0xb8` int); release slot 2.
pub unsafe fn fn_29895fe1(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940910.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x2e0);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:2989abe5` — wrapper COM QueryInterface: IID `DAT_29940a60`,
/// base `-0x2e0` byte (`-0xb8` int); release slot 2.
pub unsafe fn fn_2989abe5(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940a60.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x2e0);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:2989e899` — wrapper COM QueryInterface: IID `DAT_29940b20`,
/// base `-0x2e0` byte (`-0xb8` int); release slot 2.
pub unsafe fn fn_2989e899(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940b20.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x2e0);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:298a2cd7` — wrapper COM QueryInterface: IID `DAT_299407c0`,
/// base `-0x2e0` byte (`-0xb8` int); release slot 2.
pub unsafe fn fn_298a2cd7(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_299407c0.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x2e0);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:298a6ee3` — wrapper COM QueryInterface: IID `DAT_29940780`,
/// base `-0x2e0` byte (`-0xb8` int); release slot 2.
pub unsafe fn fn_298a6ee3(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940780.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x2e0);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

/// `msofd:298aaf78` — wrapper COM QueryInterface: IID `DAT_29940790`,
/// base `-0x2e0` byte (`-0xb8` int); release slot 2.
pub unsafe fn fn_298aaf78(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940790.as_ptr(), &mut interface);
    if result >= 0 {
        *out = interface.sub(0x2e0);
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
    }
    result
}

// ---------------------------------------------------------------------------
// Lotto 1B-63: trenta wrapper COM QueryInterface della famiglia 2982..298a,
// tutti da 75 byte. Ogni funzione interroga lo slot 0 con l'IID `DAT_` indicato,
// applica la base del decompilato (byte = delta int * 4), rilascia con lo slot 2
// e restituisce `0x800a13a5` quando la dword a `base + 0x5c` non e' zero, come
// nel decompilato. I marker IID sono statici: il contenuto dei GUID non e' nel
// corpus e non viene inventato.
// ---------------------------------------------------------------------------
// IID `DAT_29940510`: marcatore statico, provenienza dal decompilato di `2981e79f`.
#[allow(non_upper_case_globals)]
static DAT_29940510: [u8; 16] = [0; 16];
// IID `DAT_29940550`: marcatore statico, provenienza dal decompilato di `298274d9`.
#[allow(non_upper_case_globals)]
static DAT_29940550: [u8; 16] = [0; 16];
// IID `DAT_29940990`: marcatore statico, provenienza dal decompilato di `29829ad6`.
#[allow(non_upper_case_globals)]
static DAT_29940990: [u8; 16] = [0; 16];
// IID `DAT_29940b40`: marcatore statico, provenienza dal decompilato di `2982d4fa`.
#[allow(non_upper_case_globals)]
static DAT_29940b40: [u8; 16] = [0; 16];
// IID `DAT_299409f0`: marcatore statico, provenienza dal decompilato di `2983119d`.
#[allow(non_upper_case_globals)]
static DAT_299409f0: [u8; 16] = [0; 16];
// IID `DAT_29940a20`: marcatore statico, provenienza dal decompilato di `298349a4`.
#[allow(non_upper_case_globals)]
static DAT_29940a20: [u8; 16] = [0; 16];
// IID `DAT_29940570`: marcatore statico, provenienza dal decompilato di `2983c73f`.
#[allow(non_upper_case_globals)]
static DAT_29940570: [u8; 16] = [0; 16];
// IID `DAT_299409c0`: marcatore statico, provenienza dal decompilato di `29843854`.
#[allow(non_upper_case_globals)]
static DAT_299409c0: [u8; 16] = [0; 16];
// IID `DAT_29940440`: marcatore statico, provenienza dal decompilato di `2984655e`.
#[allow(non_upper_case_globals)]
static DAT_29940440: [u8; 16] = [0; 16];
// IID `DAT_299405e0`: marcatore statico, provenienza dal decompilato di `298482a8`.
#[allow(non_upper_case_globals)]
static DAT_299405e0: [u8; 16] = [0; 16];
// IID `DAT_299405b0`: marcatore statico, provenienza dal decompilato di `2984e2b5`.
#[allow(non_upper_case_globals)]
static DAT_299405b0: [u8; 16] = [0; 16];
// IID `DAT_29940930`: marcatore statico, provenienza dal decompilato di `2985278c`.
#[allow(non_upper_case_globals)]
static DAT_29940930: [u8; 16] = [0; 16];
// IID `DAT_299406b0`: marcatore statico, provenienza dal decompilato di `29857ba1`.
#[allow(non_upper_case_globals)]
static DAT_299406b0: [u8; 16] = [0; 16];
// IID `DAT_29940690`: marcatore statico, provenienza dal decompilato di `2985aa4e`.
#[allow(non_upper_case_globals)]
static DAT_29940690: [u8; 16] = [0; 16];
// IID `DAT_299406e0`: marcatore statico, provenienza dal decompilato di `2985c86b`.
#[allow(non_upper_case_globals)]
static DAT_299406e0: [u8; 16] = [0; 16];
// IID `DAT_29940800`: marcatore statico, provenienza dal decompilato di `29860728`.
#[allow(non_upper_case_globals)]
static DAT_29940800: [u8; 16] = [0; 16];
// IID `DAT_29940ba0`: marcatore statico, provenienza dal decompilato di `2986ce9e`.
#[allow(non_upper_case_globals)]
static DAT_29940ba0: [u8; 16] = [0; 16];
// IID `DAT_29940640`: marcatore statico, provenienza dal decompilato di `2987193f`.
#[allow(non_upper_case_globals)]
static DAT_29940640: [u8; 16] = [0; 16];
// IID `DAT_29940560`: marcatore statico, provenienza dal decompilato di `29877787`.
#[allow(non_upper_case_globals)]
static DAT_29940560: [u8; 16] = [0; 16];
// IID `DAT_29940960`: marcatore statico, provenienza dal decompilato di `29879694`.
#[allow(non_upper_case_globals)]
static DAT_29940960: [u8; 16] = [0; 16];
// IID `DAT_29940830`: marcatore statico, provenienza dal decompilato di `2987de3b`.
#[allow(non_upper_case_globals)]
static DAT_29940830: [u8; 16] = [0; 16];
// IID `DAT_29940710`: marcatore statico, provenienza dal decompilato di `298821a6`.
#[allow(non_upper_case_globals)]
static DAT_29940710: [u8; 16] = [0; 16];
// IID `DAT_29940a80`: marcatore statico, provenienza dal decompilato di `29885dbd`.
#[allow(non_upper_case_globals)]
static DAT_29940a80: [u8; 16] = [0; 16];
// IID `DAT_29940670`: marcatore statico, provenienza dal decompilato di `298895f4`.
#[allow(non_upper_case_globals)]
static DAT_29940670: [u8; 16] = [0; 16];
// IID `DAT_29940890`: marcatore statico, provenienza dal decompilato di `2988cf13`.
#[allow(non_upper_case_globals)]
static DAT_29940890: [u8; 16] = [0; 16];
// IID `DAT_29940900`: marcatore statico, provenienza dal decompilato di `298943ba`.
#[allow(non_upper_case_globals)]
static DAT_29940900: [u8; 16] = [0; 16];
// IID `DAT_29940a50`: marcatore statico, provenienza dal decompilato di `29898cd9`.
#[allow(non_upper_case_globals)]
static DAT_29940a50: [u8; 16] = [0; 16];
// IID `DAT_29940b10`: marcatore statico, provenienza dal decompilato di `2989d73e`.
#[allow(non_upper_case_globals)]
static DAT_29940b10: [u8; 16] = [0; 16];
// IID `DAT_299407b0`: marcatore statico, provenienza dal decompilato di `298a11ef`.
#[allow(non_upper_case_globals)]
static DAT_299407b0: [u8; 16] = [0; 16];
// IID `DAT_299408c0`: marcatore statico, provenienza dal decompilato di `298a547d`.
#[allow(non_upper_case_globals)]
static DAT_299408c0: [u8; 16] = [0; 16];

/// `msofd:2981e79f` — wrapper COM QueryInterface: IID `DAT_29940510`,
/// base `-0xd8` byte (`-0x36` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_2981e79f(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940510.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd8);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:298274d9` — wrapper COM QueryInterface: IID `DAT_29940550`,
/// base `-0xd8` byte (`-0x36` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_298274d9(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940550.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd8);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:29829ad6` — wrapper COM QueryInterface: IID `DAT_29940990`,
/// base `-0xd4` byte (`-0x35` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_29829ad6(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940990.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd4);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:2982d4fa` — wrapper COM QueryInterface: IID `DAT_29940b40`,
/// base `-0xd4` byte (`-0x35` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_2982d4fa(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940b40.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd4);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:2983119d` — wrapper COM QueryInterface: IID `DAT_299409f0`,
/// base `-0xd4` byte (`-0x35` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_2983119d(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_299409f0.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd4);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:298349a4` — wrapper COM QueryInterface: IID `DAT_29940a20`,
/// base `-0xd4` byte (`-0x35` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_298349a4(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940a20.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd4);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:2983c73f` — wrapper COM QueryInterface: IID `DAT_29940570`,
/// base `-0xd8` byte (`-0x36` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_2983c73f(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940570.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd8);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:29843854` — wrapper COM QueryInterface: IID `DAT_299409c0`,
/// base `-0xd4` byte (`-0x35` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_29843854(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_299409c0.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd4);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:2984655e` — wrapper COM QueryInterface: IID `DAT_29940440`,
/// base `-0xe0` byte (`-0x38` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_2984655e(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940440.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xe0);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:298482a8` — wrapper COM QueryInterface: IID `DAT_299405e0`,
/// base `-0xd4` byte (`-0x35` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_298482a8(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_299405e0.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd4);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:2984e2b5` — wrapper COM QueryInterface: IID `DAT_299405b0`,
/// base `-0xd4` byte (`-0x35` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_2984e2b5(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_299405b0.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd4);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:2985278c` — wrapper COM QueryInterface: IID `DAT_29940930`,
/// base `-0xd4` byte (`-0x35` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_2985278c(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940930.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd4);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:29857ba1` — wrapper COM QueryInterface: IID `DAT_299406b0`,
/// base `-0xd4` byte (`-0x35` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_29857ba1(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_299406b0.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd4);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:2985aa4e` — wrapper COM QueryInterface: IID `DAT_29940690`,
/// base `-0xd4` byte (`-0x35` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_2985aa4e(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940690.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd4);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:2985c86b` — wrapper COM QueryInterface: IID `DAT_299406e0`,
/// base `-0xd4` byte (`-0x35` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_2985c86b(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_299406e0.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd4);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:29860728` — wrapper COM QueryInterface: IID `DAT_29940800`,
/// base `-0xd4` byte (`-0x35` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_29860728(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940800.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd4);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:2986ce9e` — wrapper COM QueryInterface: IID `DAT_29940ba0`,
/// base `-0xd4` byte (`-0x35` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_2986ce9e(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940ba0.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd4);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:2987193f` — wrapper COM QueryInterface: IID `DAT_29940640`,
/// base `-0xd4` byte (`-0x35` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_2987193f(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940640.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd4);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:29877787` — wrapper COM QueryInterface: IID `DAT_29940560`,
/// base `-0xd8` byte (`-0x36` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_29877787(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940560.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd8);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:29879694` — wrapper COM QueryInterface: IID `DAT_29940960`,
/// base `-0xd4` byte (`-0x35` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_29879694(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940960.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd4);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:2987de3b` — wrapper COM QueryInterface: IID `DAT_29940830`,
/// base `-0xd4` byte (`-0x35` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_2987de3b(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940830.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd4);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:298821a6` — wrapper COM QueryInterface: IID `DAT_29940710`,
/// base `-0xd4` byte (`-0x35` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_298821a6(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940710.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd4);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:29885dbd` — wrapper COM QueryInterface: IID `DAT_29940a80`,
/// base `-0xd4` byte (`-0x35` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_29885dbd(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940a80.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd4);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:298895f4` — wrapper COM QueryInterface: IID `DAT_29940670`,
/// base `-0xd4` byte (`-0x35` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_298895f4(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940670.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd4);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:2988cf13` — wrapper COM QueryInterface: IID `DAT_29940890`,
/// base `-0xd4` byte (`-0x35` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_2988cf13(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940890.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd4);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:298943ba` — wrapper COM QueryInterface: IID `DAT_29940900`,
/// base `-0xd4` byte (`-0x35` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_298943ba(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940900.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd4);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:29898cd9` — wrapper COM QueryInterface: IID `DAT_29940a50`,
/// base `-0xd4` byte (`-0x35` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_29898cd9(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940a50.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd4);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:2989d73e` — wrapper COM QueryInterface: IID `DAT_29940b10`,
/// base `-0xd4` byte (`-0x35` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_2989d73e(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_29940b10.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd4);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:298a11ef` — wrapper COM QueryInterface: IID `DAT_299407b0`,
/// base `-0xd4` byte (`-0x35` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_298a11ef(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_299407b0.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd4);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}

/// `msofd:298a547d` — wrapper COM QueryInterface: IID `DAT_299408c0`,
/// base `-0xd4` byte (`-0x35` int); release slot 2; controllo `+0x5c`.
pub unsafe fn fn_298a547d(object: *mut *const usize, out: *mut *mut u8) -> i32 {
    *out = core::ptr::null_mut();
    let query: Local1b62QueryInterface = core::mem::transmute(*(*object));
    let mut interface = core::ptr::null_mut();
    let result = query(object as *mut u8, DAT_299408c0.as_ptr(), &mut interface);
    if result >= 0 {
        let base = interface.sub(0xd4);
        *out = base;
        let vtable = *(interface as *mut *const usize);
        let release: Local1b62Release = core::mem::transmute(*vtable.add(2));
        release(interface);
        if rd32(base, 0x5c) != 0 {
            return 0x800a_13a5u32 as i32;
        }
    }
    result
}
