//! Traduzioni 1:1 da `ofdutil.dll` (libreria dati/utility condivisa), lotto 1B-5.
//!
//! Lotti: 1B-5, 1B-6 e 1B-8, 87 funzioni `compila`. Ogni funzione conserva l'indirizzo originale
//! nel nome, l'ordine dei controlli e gli offset dei campi del decompilato.
//! Lo stato massimo dichiarato resta `compila`: nessuna equivalenza provata.
//!
//! Strutture prerequisito ricostruite dagli offset osservati nel decompilato:
//!
//! - `CDate`: discriminante a `0x0` e valore `double` a `+4`. Il discriminante
//!   a zero fa confrontare il `double`; diverso da zero lo rende irrilevante nei
//!   confronti, come nel decompilato. `operator+=`/`operator-=` sommano o
//!   sottraggono un intero al solo `double` a `+4`. `FLeapYear` e' la regola
//!   gregoriana `400/4/100` applicata all'anno.
//! - `CAmt`: valore a 64 bit con dword bassa a `0x0` e alta a `+4`; il campo a
//!   `+8` e' la denominazione, modellata come handle `u32` verso il layer
//!   `CDenomInfo` (un puntatore x64 da 8 byte non entrerebbe nell'offset da 4).
//!   `Abs`/`operator-` negavano la coppia con riporto sulla dword alta.
//! - `CDenomInfo`: flag di formato a `0x10`, carattere decimale a `0x14`,
//!   separatore a `0x15`, cifre di raggruppamento a `0x1c`. In questo lotto si
//!   leggono/scrivono solo questi campi.
//! - `CSzCatReserved`: flag/validita' a `0x0`, indice a `+4`, 0x17 elementi
//!   (indici `0..0xc`); `FEOLGet` chiude oltre l'indice 9.
//! - `CCacheLock`: handle `COfdUtil` a `0x0`, contatore a `+4`. Il costruttore
//!   senza argomenti non scrive nulla e restituisce `this`.
//! - `COfdUtil`: campi azzerati a `0x0/0x4/0x8/0x10/0x14/0x1c`, byte a `0x20`
//!   e `0x120`.
//! - `CNotificationClient`: flag a `+8`, bit `0x2` = auto-post.
//!
//! Lotto 1B-6 (estensione dello stesso modulo): copiatori `operator=` gia'
//! presenti in `ofdutil`, costruttori `CAmt`, getter `CDate`/`CDenomInfo`,
//! `COUFile`, `CStreamBase`, `CMapSctMskAct`, `CSctFeatures`, `CActFeatures`,
//! `CNtfCustomServer`, `COUPoolCt`, `CPoolLock`. I copiatori copiano solo dword
//! consecutive: `COfdUtil` 0x88 dword, `CActFeatures` 0x1d, `CMapSctMskAct` 8,
//! `CSctFeatures` 4, `CCacheLock` 3, `CSzCatReserved` 2, `CNtfCustomServer` 1,
//! `CNotificationClient` 2, `CPoolLock` 1. `CMapSctMskAct`, `CSctFeatures` e
//! `CActFeatures` indicizzano con passo 4/2/4 byte. `COUFile` conserva handle a
//! `+4`/`+0x3c` e il flag a `+0x14c`; `COUPoolCt` handle a `+0xc`;
//! `CStreamBase` testa la dword a `+0x18`; `CNtfCustomServer` handle a `0x0`.
//! Le funzioni con `_vftable_`, i distruttori con jumptable non recuperata e gli
//! `operator[]` su base assoluta a `+0x24` restano fuori lotto.
//!
//! I puntatori a 32 bit del binario sono handle `u32` quando attraversano un
//! campo da 4 byte; i puntatori passati come parametri restano `*mut u8`.
//! Le tabelle dati e i globali (`g_chNonBreakSpace`, `DAT_*`, `s_*`) non sono
//! toccati da queste 30 funzioni e restano fuori lotto.

#![allow(dead_code)]

use super::mfc::{rd32, rdf64, wr32, wrf64};

// ---------------------------------------------------------------------------
// CCacheLock — costruttori.
// ---------------------------------------------------------------------------

/// `ofdutil:29491f58` — `CCacheLock::CCacheLock(void)`: nessuna scrittura.
pub unsafe fn fn_29491f58(this: *mut u8) -> *mut u8 {
    this
}

/// `ofdutil:29491f5b` — `CCacheLock::CCacheLock(COfdUtil *)`.
/// Il campo `0x0` e' un puntatore da 4 byte nel binario: qui e' un handle.
pub unsafe fn fn_29491f5b(this: *mut u8, param_1: u32) {
    wr32(this, 4, 0);
    wr32(this, 0, param_1);
}

// ---------------------------------------------------------------------------
// CSzCatReserved — scansione dei 0x17 elementi riservati.
// ---------------------------------------------------------------------------

/// `ofdutil:2949322d` — `CSzCatReserved::MoveFirst`.
pub unsafe fn fn_2949322d(this: *mut u8) {
    wr32(this, 4, 0);
    wr32(this, 0, 1);
}

/// `ofdutil:29493238` — `CSzCatReserved::MoveNext`.
pub unsafe fn fn_29493238(this: *mut u8) {
    let next = (rd32(this, 4) as i32).wrapping_add(1);
    wr32(this, 4, next as u32);
    if rd32(this, 0) != 0 && 0xc < next {
        wr32(this, 0, 0);
        wr32(this, 4, 0);
    }
}

/// `ofdutil:2949324f` — `CSzCatReserved::CItemGet`: 0x17 elementi.
pub unsafe fn fn_2949324f(_this: *const u8) -> i32 {
    0x17
}

/// `ofdutil:29493253` — `CSzCatReserved::FEOLGet`.
pub unsafe fn fn_29493253(this: *const u8) -> i32 {
    if rd32(this, 0) == 0 && 9 < rd32(this, 4) as i32 {
        return 1;
    }
    0
}

// ---------------------------------------------------------------------------
// CAmt — verifica flag e operatori sul valore a 64 bit.
// ---------------------------------------------------------------------------

/// `ofdutil:2949568f` — `CAmt::VerifyFlags(int *, int, int, int)`.
pub unsafe fn fn_2949568f(param_1: *mut u8, param_2: u32, param_3: u32, param_4: u32) {
    let current = rd32(param_1, 0);
    if (param_4 & current) == 0 {
        if (param_2 & param_4) != 0 {
            wr32(param_1, 0, (param_2 & param_4) | current);
            return;
        }
        wr32(param_1, 0, current | param_3);
    }
}

/// `ofdutil:294a1bf5` — `CAmt::operator=`: copia le tre dword.
pub unsafe fn fn_294a1bf5(this: *mut u8, param_1: *const u8) -> *mut u8 {
    wr32(this, 0, rd32(param_1, 0));
    wr32(this, 4, rd32(param_1, 4));
    wr32(this, 8, rd32(param_1, 8));
    this
}

/// `ofdutil:294a933f` — `CAmt::CAmt(CAmt const &)`: copia le tre dword.
pub unsafe fn fn_294a933f(this: *mut u8, param_1: *const u8) {
    wr32(this, 0, rd32(param_1, 0));
    wr32(this, 4, rd32(param_1, 4));
    wr32(this, 8, rd32(param_1, 8));
}

/// `ofdutil:294a943f` — `CAmt::Abs`.
/// Il test del decompilato e' `(alta < 1) && (alta < 0)`, quindi negazione solo
/// con dword alta negativa; il riporto usa `(bassa != 0)`.
pub unsafe fn fn_294a943f(this: *mut u8) -> *mut u8 {
    let high = rd32(this, 4) as i32;
    let low = rd32(this, 0) as i32;
    if high < 1 && high < 0 {
        wr32(this, 0, low.wrapping_neg() as u32);
        wr32(
            this,
            4,
            high.wrapping_add((low != 0) as i32).wrapping_neg() as u32,
        );
    }
    this
}

/// `ofdutil:294a9507` — `CAmt::Clear`: azzera valore e denominazione.
pub unsafe fn fn_294a9507(this: *mut u8) {
    wr32(this, 0, 0);
    wr32(this, 4, 0);
    wr32(this, 8, 0);
}

/// `ofdutil:294a9519` — `CAmt::Zero`: azzera solo il valore a 64 bit.
pub unsafe fn fn_294a9519(this: *mut u8) {
    wr32(this, 0, 0);
    wr32(this, 4, 0);
}

/// `ofdutil:294a969b` — `CAmt::operator-` con risultato per puntatore nascosto.
pub unsafe fn fn_294a969b(this: *const u8, out: *mut u8) {
    let low = rd32(this, 0) as i32;
    let high = rd32(this, 4) as i32;
    wr32(out, 8, rd32(this, 8));
    wr32(out, 0, low.wrapping_neg() as u32);
    wr32(
        out,
        4,
        high.wrapping_add((low != 0) as i32).wrapping_neg() as u32,
    );
}

// ---------------------------------------------------------------------------
// CDate — confronti, giorni di calendario e aritmetica sul double.
// ---------------------------------------------------------------------------

/// `ofdutil:2949a9ac` — `CDate::operator==`.
pub unsafe fn fn_2949a9ac(this: *const u8, param_1: *const u8) -> i32 {
    if rd32(this, 0) == rd32(param_1, 0)
        && (rd32(this, 0) != 0 || rdf64(this, 4) == rdf64(param_1, 4))
    {
        return 1;
    }
    0
}

/// `ofdutil:2949a9cf` — `CDate::operator!=`.
pub unsafe fn fn_2949a9cf(this: *const u8, param_1: *const u8) -> i32 {
    if rd32(this, 0) == rd32(param_1, 0)
        && (rd32(this, 0) != 0 || rdf64(this, 4) == rdf64(param_1, 4))
    {
        return 0;
    }
    1
}

/// `ofdutil:2949a9f2` — `CDate::operator<`.
/// L'asimmetria del decompilato e' conservata: il primo test e' su `this`,
/// il secondo su `param_1`.
pub unsafe fn fn_2949a9f2(this: *const u8, param_1: *const u8) -> i32 {
    if rd32(this, 0) != 0
        || (rd32(param_1, 0) == 0 && rdf64(param_1, 4) <= rdf64(this, 4))
    {
        return 0;
    }
    1
}

/// `ofdutil:2949aa15` — `CDate::operator<=`.
pub unsafe fn fn_2949aa15(this: *const u8, param_1: *const u8) -> i32 {
    if rd32(param_1, 0) != 0
        || (rd32(this, 0) == 0 && rdf64(this, 4) <= rdf64(param_1, 4))
    {
        return 1;
    }
    0
}

/// `ofdutil:2949aa38` — `CDate::operator>`.
pub unsafe fn fn_2949aa38(this: *const u8, param_1: *const u8) -> i32 {
    if rd32(param_1, 0) != 0
        || (rd32(this, 0) == 0 && rdf64(param_1, 4) <= rdf64(this, 4))
    {
        return 0;
    }
    1
}

/// `ofdutil:2949aa5b` — `CDate::operator>=`.
pub unsafe fn fn_2949aa5b(this: *const u8, param_1: *const u8) -> i32 {
    if rd32(this, 0) != 0
        || (rd32(param_1, 0) == 0 && rdf64(param_1, 4) <= rdf64(this, 4))
    {
        return 1;
    }
    0
}

/// `ofdutil:2949ce16` — `CDate::FLeapYear`.
pub unsafe fn fn_2949ce16(param_1: i32) -> i32 {
    if param_1 % 400 != 0 && (param_1 % 4 != 0 || param_1 % 100 == 0) {
        return 0;
    }
    1
}

/// `ofdutil:294a8b1e` — `CDate::operator+=(int)`.
pub unsafe fn fn_294a8b1e(this: *mut u8, param_1: i32) -> *mut u8 {
    wrf64(this, 4, param_1 as f64 + rdf64(this, 4));
    this
}

/// `ofdutil:294a8b2d` — `CDate::operator-=(int)`.
pub unsafe fn fn_294a8b2d(this: *mut u8, param_1: i32) -> *mut u8 {
    wrf64(this, 4, rdf64(this, 4) - param_1 as f64);
    this
}

// ---------------------------------------------------------------------------
// CDenomInfo — getter/setter dei campi di formato.
// ---------------------------------------------------------------------------

/// `ofdutil:294a90f9` — `CDenomInfo::GrfDefFmtFlags`.
pub unsafe fn fn_294a90f9(this: *const u8, _param_1: *const u8) -> i32 {
    rd32(this, 0x10) as i32
}

/// `ofdutil:294a90ff` — `CDenomInfo::ChDecimal`.
pub unsafe fn fn_294a90ff(this: *const u8, _param_1: *const u8) -> i8 {
    *(this.add(0x14) as *const i8)
}

/// `ofdutil:294a910d` — `CDenomInfo::ChSeparator`.
pub unsafe fn fn_294a910d(this: *const u8, _param_1: *const u8) -> i8 {
    *(this.add(0x15) as *const i8)
}

/// `ofdutil:294a912b` — `CDenomInfo::CchDigitsGrouping`.
pub unsafe fn fn_294a912b(this: *const u8, _param_1: *const u8) -> i32 {
    rd32(this, 0x1c) as i32
}

/// `ofdutil:294a9131` — `CDenomInfo::SetDefFmtFlags`.
pub unsafe fn fn_294a9131(this: *mut u8, param_1: i32, _param_2: *const u8) {
    wr32(this, 0x10, param_1 as u32);
}

// ---------------------------------------------------------------------------
// COfdUtil — costruttore.
// ---------------------------------------------------------------------------

/// `ofdutil:2949f599` — `COfdUtil::COfdUtil(void)`.
pub unsafe fn fn_2949f599(this: *mut u8) {
    wr32(this, 0x0, 0);
    wr32(this, 0x4, 0);
    wr32(this, 0x8, 0);
    wr32(this, 0x10, 0);
    wr32(this, 0x14, 0);
    wr32(this, 0x1c, 0);
    *this.add(0x120) = 0;
    *this.add(0x20) = 0;
}

// ---------------------------------------------------------------------------
// CNotificationClient — flag di auto-post.
// ---------------------------------------------------------------------------

/// `ofdutil:2949d5bd` — `CNotificationClient::SetAutoPostNotify`.
pub unsafe fn fn_2949d5bd(this: *mut u8, param_1: i32) {
    if param_1 == 0 {
        wr32(this, 8, rd32(this, 8) & 0xffff_fffd);
    } else {
        wr32(this, 8, rd32(this, 8) | 2);
    }
}

// ---------------------------------------------------------------------------
// Funzioni libere.
// ---------------------------------------------------------------------------

/// `ofdutil:2949fd87` — `SgnCmpI`: 1 se `param_2 < param_1`, 0 se uguali,
/// -1 se `param_2 > param_1`.
pub unsafe fn fn_2949fd87(param_1: i32, param_2: i32) -> i32 {
    if param_2 < param_1 {
        return 1;
    }
    (param_2 <= param_1) as i32 - 1
}

// ---------------------------------------------------------------------------
// Lotto 1B-6 — estensione di ofdutil.
// ---------------------------------------------------------------------------

/// `ofdutil:2949abd9` — `CDate::FCtrlEmptyGet`: stato di controllo pari a 2.
pub unsafe fn fn_2949abd9(this: *const u8) -> i32 {
    (rd32(this, 0) == 2) as i32
}

/// `ofdutil:294a8b8e` — `CDate::operator-`: differenza dei `double` a `+4`.
pub unsafe fn fn_294a8b8e(this: *const u8, param_1: *const u8) -> f64 {
    rdf64(this, 4) - rdf64(param_1, 4)
}

/// `ofdutil:294a913b` — `CDenomInfo::SetDecimal`.
pub unsafe fn fn_294a913b(this: *mut u8, param_1: i8, _param_2: *const u8) {
    *this.add(0x14) = param_1 as u8;
}

/// `ofdutil:294a9145` — `CDenomInfo::SetSeparator`.
pub unsafe fn fn_294a9145(this: *mut u8, param_1: i8, _param_2: *const u8) {
    *this.add(0x15) = param_1 as u8;
}

/// `ofdutil:294a921c` — `CDenomInfo::FIsValidDnmid`: confronto senza segno del
/// solo campo basso dell'handle con il conteggio a `0x28`.
pub unsafe fn fn_294a921c(this: *const u8, param_1: u32) -> i32 {
    ((param_1 & 0xffff) < rd32(this, 0x28)) as i32
}

/// `ofdutil:294a92ea` — `CDenomInfo::IHcrnc`: differenza dall'handle a `0x40`,
/// valida solo in `0..0x1ff`.
pub unsafe fn fn_294a92ea(this: *const u8, param_1: i32) -> i32 {
    let diff = param_1.wrapping_sub(rd32(this, 0x40) as i32);
    if diff < 0 || 0x1ff < diff {
        return -1;
    }
    diff
}

/// `ofdutil:294a9358` — `CAmt::CAmt(tagCY const &, _Dnmid *)`.
pub unsafe fn fn_294a9358(this: *mut u8, param_1: *const u8, param_2: u32) {
    wr32(this, 8, param_2);
    wr32(this, 0, rd32(param_1, 0));
    wr32(this, 4, rd32(param_1, 4));
}

/// `ofdutil:294a93dc` — `CAmt::CAmt(__int64, _Dnmid *)`.
pub unsafe fn fn_294a93dc(this: *mut u8, param_1: i64, param_2: u32) {
    wr32(this, 8, param_2);
    (this as *mut i64).write_unaligned(param_1);
}

/// `ofdutil:294a93f5` — `CAmt::CAmt(PLAN_AMT const &, _Dnmid *)`.
pub unsafe fn fn_294a93f5(this: *mut u8, param_1: *const u8, param_2: u32) {
    let high = rd32(param_1, 4);
    wr32(this, 0, rd32(param_1, 0));
    wr32(this, 4, high);
    wr32(this, 8, param_2);
}

/// `ofdutil:294a9479` — `CAmt::SetDnmid`.
pub unsafe fn fn_294a9479(this: *mut u8, param_1: u32) {
    wr32(this, 8, param_1);
}

/// `ofdutil:294a95e2` — `CAmt::FIsNumeric`: denominazione nulla.
pub unsafe fn fn_294a95e2(this: *const u8) -> i32 {
    (rd32(this, 8) == 0) as i32
}

/// `ofdutil:294a96bb` — `CAmt::DnmidMult`: copia la denominazione solo se
/// quella di origine non e' nulla.
pub unsafe fn fn_294a96bb(this: *mut u8, param_1: *const u8) {
    if rd32(param_1, 8) != 0 {
        wr32(this, 8, rd32(param_1, 8));
    }
}

/// `ofdutil:294a9891` — `CAmt::FSignInt64`: segno del valore a 64 bit, con il
/// test separato sulla dword alta come nel decompilato.
pub unsafe fn fn_294a9891(param_1: i64) -> i32 {
    let high = (param_1 >> 32) as i32;
    if high < 1 && param_1 < 0 {
        return 1;
    }
    0
}

/// `ofdutil:294a998d` — `COfdUtil::operator=`: 0x88 dword consecutive.
pub unsafe fn fn_294a998d(this: *mut u8, param_1: *const u8) -> *mut u8 {
    for i in 0..0x88 {
        wr32(this, i * 4, rd32(param_1, i * 4));
    }
    this
}

/// `ofdutil:2949d903` — `CNtfCustomServer::CNtfCustomServer(COfdUtil *)`.
pub unsafe fn fn_2949d903(this: *mut u8, param_1: u32) {
    wr32(this, 0, param_1);
}

/// `ofdutil:294a99a7` — `CNtfCustomServer::operator=`.
pub unsafe fn fn_294a99a7(this: *mut u8, param_1: *const u8) -> *mut u8 {
    wr32(this, 0, rd32(param_1, 0));
    this
}

/// `ofdutil:294a99df` — `CNotificationClient::operator=`.
pub unsafe fn fn_294a99df(this: *mut u8, param_1: *const u8) -> *mut u8 {
    wr32(this, 4, rd32(param_1, 4));
    wr32(this, 8, rd32(param_1, 8));
    this
}

/// `ofdutil:294a9ab6` — `CCacheLock::operator=`.
pub unsafe fn fn_294a9ab6(this: *mut u8, param_1: *const u8) -> *mut u8 {
    wr32(this, 0, rd32(param_1, 0));
    wr32(this, 4, rd32(param_1, 4));
    wr32(this, 8, rd32(param_1, 8));
    this
}

/// `ofdutil:29499cd1` — `CMapSctMskAct::operator=`: 8 dword consecutive.
pub unsafe fn fn_29499cd1(this: *mut u8, param_1: *const u8) -> *mut u8 {
    for i in 0..8 {
        wr32(this, i * 4, rd32(param_1, i * 4));
    }
    this
}

/// `ofdutil:29499d34` — `CMapSctMskAct::operator[]`: passo 4 byte.
pub unsafe fn fn_29499d34(this: *mut u8, param_1: i32) -> *mut u8 {
    this.offset(param_1 as isize * 4)
}

/// `ofdutil:29499ce5` — `CSctFeatures::operator=`: 4 dword consecutive.
pub unsafe fn fn_29499ce5(this: *mut u8, param_1: *const u8) -> *mut u8 {
    wr32(this, 0x0, rd32(param_1, 0x0));
    wr32(this, 0x4, rd32(param_1, 0x4));
    wr32(this, 0x8, rd32(param_1, 0x8));
    wr32(this, 0xc, rd32(param_1, 0xc));
    this
}

/// `ofdutil:29499de9` — `CSctFeatures::operator[]`: passo 2 byte.
pub unsafe fn fn_29499de9(this: *mut u8, param_1: i32) -> *mut u8 {
    this.offset(param_1 as isize * 2)
}

/// `ofdutil:294aa644` — `CActFeatures::operator=`: 0x1d dword consecutive.
pub unsafe fn fn_294aa644(this: *mut u8, param_1: *const u8) -> *mut u8 {
    for i in 0..0x1d {
        wr32(this, i * 4, rd32(param_1, i * 4));
    }
    this
}

/// `ofdutil:29499e53` — `CActFeatures::operator[]`: passo 4 byte.
pub unsafe fn fn_29499e53(this: *mut u8, param_1: i32) -> *mut u8 {
    this.offset(param_1 as isize * 4)
}

/// `ofdutil:29499052` — `COUFile::Init(COfdUtil *)`: due handle allo stesso
/// oggetto, a `+4` e `+0x3c`.
pub unsafe fn fn_29499052(this: *mut u8, param_1: u32) {
    wr32(this, 4, param_1);
    wr32(this, 0x3c, param_1);
}

/// `ofdutil:294a9fba` — `COUFile::SetFConverting`.
pub unsafe fn fn_294a9fba(this: *mut u8, param_1: i32) {
    wr32(this, 0x14c, param_1 as u32);
}

/// `ofdutil:294a9ccc` — `COUPoolCt::SetPou`.
pub unsafe fn fn_294a9ccc(this: *mut u8, param_1: u32) {
    wr32(this, 0xc, param_1);
}

/// `ofdutil:294aa5ed` — `CPoolLock::operator=`.
pub unsafe fn fn_294aa5ed(this: *mut u8, param_1: *const u8) -> *mut u8 {
    wr32(this, 0, rd32(param_1, 0));
    this
}

/// `ofdutil:294aa66b` — `CSzCatReserved::operator=`.
pub unsafe fn fn_294aa66b(this: *mut u8, param_1: *const u8) -> *mut u8 {
    wr32(this, 0, rd32(param_1, 0));
    wr32(this, 4, rd32(param_1, 4));
    this
}

/// `ofdutil:294aa6d6` — `CStreamBase::FIsOpen`: dword a `+0x18` non nulla.
pub unsafe fn fn_294aa6d6(this: *const u8) -> i32 {
    (rd32(this, 0x18) != 0) as i32
}

// ---------------------------------------------------------------------------
// Lotto 1B-8 — residui puliti di ofdutil.
// ---------------------------------------------------------------------------

/// `ofdutil:294928db` — `CCt::CtidForTaxes`: valore costante `-1`.
pub unsafe fn fn_294928db(_param_1: *const u8) -> i32 {
    -1
}

/// `ofdutil:2949ac41` — `CDate::DGet`: `double` a `+4`.
pub unsafe fn fn_2949ac41(this: *const u8) -> f64 {
    rdf64(this, 4)
}

/// `ofdutil:2949ce11` — `CDate::FHoliday`: nessun giorno festivo.
pub unsafe fn fn_2949ce11(_this: *const u8, _param_1: i32) -> i32 {
    0
}

/// `ofdutil:2949d59d` — `CNotificationClient::FReceivedNotification`.
pub unsafe fn fn_2949d59d(this: *const u8) -> i32 {
    (rd32(this, 8) & 1) as i32
}

/// `ofdutil:294a0dbb` — `CPmtDist::MoveFirstPmt`.
pub unsafe fn fn_294a0dbb(this: *mut u8) {
    wr32(this, 0x48, 0);
}

/// `ofdutil:294a0dc0` — `CPmtDist::MoveNextPmt`.
pub unsafe fn fn_294a0dc0(this: *mut u8) {
    wr32(this, 0x48, rd32(this, 0x48).wrapping_add(1));
}

/// `ofdutil:294a0e10` — `CPmtDist::CPmtGet`.
pub unsafe fn fn_294a0e10(this: *const u8) -> i32 {
    rd32(this, 0x38) as i32
}

/// `ofdutil:294a8b0d` — `CFeatureSet::CFeatureSet(void)`: restituisce `this`.
pub unsafe fn fn_294a8b0d(this: *mut u8) -> *mut u8 {
    this
}

/// `ofdutil:294a9113` — `CDenomInfo::ChPosSign`: byte a `0x16`.
pub unsafe fn fn_294a9113(this: *const u8, _param_1: *const u8) -> i8 {
    *(this.add(0x16) as *const i8)
}

/// `ofdutil:294a9119` — `CDenomInfo::ChNegSign`: byte a `0x17`.
pub unsafe fn fn_294a9119(this: *const u8, _param_1: *const u8) -> i8 {
    *(this.add(0x17) as *const i8)
}

/// `ofdutil:294a911f` — `CDenomInfo::ChParenOpen`: byte a `0x18`.
pub unsafe fn fn_294a911f(this: *const u8, _param_1: *const u8) -> i8 {
    *(this.add(0x18) as *const i8)
}

/// `ofdutil:294a9125` — `CDenomInfo::ChParenClose`: byte a `0x19`.
pub unsafe fn fn_294a9125(this: *const u8, _param_1: *const u8) -> i8 {
    *(this.add(0x19) as *const i8)
}

/// `ofdutil:294a92de` — `CDenomInfo::DnmidBase`: handle a `0x34`.
pub unsafe fn fn_294a92de(this: *const u8) -> u32 {
    rd32(this, 0x34)
}

/// `ofdutil:294a92e2` — `CDenomInfo::DnmidEuro`: handle a `0x38`.
pub unsafe fn fn_294a92e2(this: *const u8) -> u32 {
    rd32(this, 0x38)
}

/// `ofdutil:294a92e6` — `CDenomInfo::DnmidUS`: handle a `0x3c`.
pub unsafe fn fn_294a92e6(this: *const u8) -> u32 {
    rd32(this, 0x3c)
}

/// `ofdutil:294a946f` — `CAmt::InternalValue`: valore a 64 bit a `0x0`.
pub unsafe fn fn_294a946f(this: *const u8) -> i64 {
    (this as *const i64).read_unaligned()
}

/// `ofdutil:294a9475` — `CAmt::Dnmid`: handle a `+8`.
pub unsafe fn fn_294a9475(this: *const u8) -> u32 {
    rd32(this, 8)
}

/// `ofdutil:294a99a3` — `CNtfCustomServer::CloseServer`: azzera `0x0`.
pub unsafe fn fn_294a99a3(this: *mut u8) {
    wr32(this, 0, 0);
}

/// `ofdutil:294a99bf` — `CNotificationClient::CloseServer`: azzera `+4`.
pub unsafe fn fn_294a99bf(this: *mut u8) {
    wr32(this, 4, 0);
}

/// `ofdutil:294a9bd7` — `COUPoolCat::HCatIncomeGet`: dword a `+8`.
pub unsafe fn fn_294a9bd7(this: *const u8) -> i32 {
    rd32(this, 8) as i32
}

/// `ofdutil:294a9bdb` — `COUPoolCat::HCatExpenseGet`: dword a `+0xc`.
pub unsafe fn fn_294a9bdb(this: *const u8) -> i32 {
    rd32(this, 0xc) as i32
}

/// `ofdutil:294a9d68` — `COUFile::POfdFileGet`: indirizzo `this + 0x140`.
pub unsafe fn fn_294a9d68(this: *mut u8) -> *mut u8 {
    this.add(0x140)
}

/// `ofdutil:294a9fb3` — `COUFile::FConverting`: dword a `0x14c`.
pub unsafe fn fn_294a9fb3(this: *const u8) -> i32 {
    rd32(this, 0x14c) as i32
}

/// `ofdutil:294aa6d2` — `CStreamBase::GetFileName`: indirizzo `this + 4`.
pub unsafe fn fn_294aa6d2(this: *mut u8) -> *mut u8 {
    this.add(4)
}

/// `ofdutil:294aa6df` — `CStreamBase::PosGetStm`: somma delle dword a
/// `0x14` e `+8`.
pub unsafe fn fn_294aa6df(this: *const u8) -> i32 {
    rd32(this, 0x14).wrapping_add(rd32(this, 8)) as i32
}

/// `ofdutil:294aa6fe` — `CStreamBase::Unhook`: azzera `0x18`.
pub unsafe fn fn_294aa6fe(this: *mut u8) {
    wr32(this, 0x18, 0);
}

/// `ofdutil:294aa7a5` — `CDueBillList::cBills`: dword a `0x14` piu' uno.
pub unsafe fn fn_294aa7a5(this: *const u8) -> i32 {
    rd32(this, 0x14).wrapping_add(1) as i32
}
