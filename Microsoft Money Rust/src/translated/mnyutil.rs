//! Traduzioni 1:1 da `mnyutil.dll` (strutture dati dei trigger e opzioni),
//! lotto 1B-7.
//!
//! Lotti: 1B-7, 1B-8 e 1B-9, 63 funzioni `compila`, tutte con corpo completo, nessuna chiamata
//! esterna, nessuna tabella dati, nessuna vtable e nessun accesso attraverso
//! puntatori assoluti memorizzati. Gli offset sono quelli del decompilato.
//!
//! `ofdutil` dopo il lotto 1B-6 conserva 27 corpi davvero puliti: non bastano
//! per un lotto di 30, quindi il piano §6 passa al successivo modulo di dati,
//! `mnyutil`. Le restanti funzioni `ofdutil` richiedono vtable, jumptable non
//! recuperate o basi assolute a `+0x24` e restano fuori lotto.
//!
//! Strutture prerequisito ricostruite dagli offset osservati:
//!
//! - `CTrgrData`: `hobj` a `+4` (handle `u32`), stato `IS` a `+8` (enum a 32
//!   bit; `2` e' lo stato "non modificato" usato da `SetModified`).
//!   `operator=` copia solo `+4` e `+8`.
//! - `CAcctTrgrData`: flag Abv a `+0xc`; `CAmt` Abv a `+0x10/+0x14/+0x18`;
//!   flag Blw a `+0x20`; `CAmt` Blw a `+0x28/+0x2c/+0x30`.
//!   `FItemChkd` guarda Abv e Blw.
//! - `CCatTrgrData`: flag chart a `+0xc`, overlay a `+0x10`; `CAmt` Ovr a
//!   `+0x18/+0x1c/+0x20`; flag budget a `+0x28`, close a `+0x2c`.
//!   `FItemChkd` guarda tutti e quattro i flag.
//! - `CSecTrgrData`: flag high a `+0xc`, low a `+0x1c`.
//! - `CDateTrgrData`: flag adv a `+0xc`.
//! - `CAdvOpts`: maschera di bit a `0x0`; `ADVC` e' l'indice 0..31 del bit.
//! - `CPipe`: dword a `0x0/0x4/0x8/0xc/0x10/0x14`; `Close` mette `0xc` a 1,
//!   `Open` azzera `0xc` e `8`, `operator=` copia sei dword.
//! - `CAmt`: valore da 12 byte (tre dword), copiato o restituito per
//!   puntatore nascosto.
//!
//! I puntatori da 4 byte che attraversano i campi sono handle `u32`; i
//! puntatori passati come parametri restano `*mut u8`/`*const u8`. Le funzioni
//! con `_vftable_`, chiamate MFC/Win32, globali o dereferenziazione di basi
//! assolute restano `da tradurre`.

#![allow(dead_code)]

use super::mfc::{rd32, wr32};

// ---------------------------------------------------------------------------
// CTrgrData — stato e copia.
// ---------------------------------------------------------------------------

/// `mnyutil:27119102` — `CTrgrData::SetHobj`.
pub unsafe fn fn_27119102(this: *mut u8, param_1: i32) {
    wr32(this, 4, param_1 as u32);
}

/// `mnyutil:27119110` — `CTrgrData::SetIS`.
pub unsafe fn fn_27119110(this: *mut u8, param_1: i32) {
    wr32(this, 8, param_1 as u32);
}

/// `mnyutil:27119135` — `CTrgrData::operator=`: copia `+4` e `+8`.
pub unsafe fn fn_27119135(this: *mut u8, param_1: *const u8) -> *mut u8 {
    wr32(this, 4, rd32(param_1, 4));
    wr32(this, 8, rd32(param_1, 8));
    this
}

/// `mnyutil:27119832` — `CTrgrData::SetModified`: passa a 1 solo se lo stato
/// non e' gia' 2.
pub unsafe fn fn_27119832(this: *mut u8) {
    if rd32(this, 8) != 2 {
        wr32(this, 8, 1);
    }
}

// ---------------------------------------------------------------------------
// CAcctTrgrData — soglie Abv/Blw.
// ---------------------------------------------------------------------------

/// `mnyutil:2711915f` — `CAcctTrgrData::EnableAbv`.
pub unsafe fn fn_2711915f(this: *mut u8, param_1: i32) {
    wr32(this, 0xc, param_1 as u32);
}

/// `mnyutil:27119169` — `CAcctTrgrData::AmtAbvGet`, risultato per puntatore
/// nascosto.
pub unsafe fn fn_27119169(this: *const u8, out: *mut u8) {
    wr32(out, 0, rd32(this, 0x10));
    wr32(out, 4, rd32(this, 0x14));
    wr32(out, 8, rd32(this, 0x18));
}

/// `mnyutil:27119181` — `CAcctTrgrData::SetAmtAbv`.
pub unsafe fn fn_27119181(this: *mut u8, param_1: *const u8) {
    wr32(this, 0x10, rd32(param_1, 0));
    wr32(this, 0x14, rd32(param_1, 4));
    wr32(this, 0x18, rd32(param_1, 8));
}

/// `mnyutil:2711919d` — `CAcctTrgrData::EnableBlw`.
pub unsafe fn fn_2711919d(this: *mut u8, param_1: i32) {
    wr32(this, 0x20, param_1 as u32);
}

/// `mnyutil:271191a7` — `CAcctTrgrData::AmtBlwGet`.
pub unsafe fn fn_271191a7(this: *const u8, out: *mut u8) {
    wr32(out, 0, rd32(this, 0x28));
    wr32(out, 4, rd32(this, 0x2c));
    wr32(out, 8, rd32(this, 0x30));
}

/// `mnyutil:271191bf` — `CAcctTrgrData::SetAmtBlw`.
pub unsafe fn fn_271191bf(this: *mut u8, param_1: *const u8) {
    wr32(this, 0x28, rd32(param_1, 0));
    wr32(this, 0x2c, rd32(param_1, 4));
    wr32(this, 0x30, rd32(param_1, 8));
}

/// `mnyutil:271191d7` — `CAcctTrgrData::FItemChkd`.
pub unsafe fn fn_271191d7(this: *const u8) -> i32 {
    if rd32(this, 0xc) != 0 || rd32(this, 0x20) != 0 {
        return 1;
    }
    0
}

// ---------------------------------------------------------------------------
// CCatTrgrData — categorie.
// ---------------------------------------------------------------------------

/// `mnyutil:27119281` — `CCatTrgrData::EnableChart`.
pub unsafe fn fn_27119281(this: *mut u8, param_1: i32) {
    wr32(this, 0xc, param_1 as u32);
}

/// `mnyutil:2711928f` — `CCatTrgrData::EnableOvr`.
pub unsafe fn fn_2711928f(this: *mut u8, param_1: i32) {
    wr32(this, 0x10, param_1 as u32);
}

/// `mnyutil:27119299` — `CCatTrgrData::AmtOvrGet`.
pub unsafe fn fn_27119299(this: *const u8, out: *mut u8) {
    wr32(out, 0, rd32(this, 0x18));
    wr32(out, 4, rd32(this, 0x1c));
    wr32(out, 8, rd32(this, 0x20));
}

/// `mnyutil:271192b1` — `CCatTrgrData::SetAmtOvr`.
pub unsafe fn fn_271192b1(this: *mut u8, param_1: *const u8) {
    wr32(this, 0x18, rd32(param_1, 0));
    wr32(this, 0x1c, rd32(param_1, 4));
    wr32(this, 0x20, rd32(param_1, 8));
}

/// `mnyutil:271192cd` — `CCatTrgrData::EnableBdgt`.
pub unsafe fn fn_271192cd(this: *mut u8, param_1: i32) {
    wr32(this, 0x28, param_1 as u32);
}

/// `mnyutil:271192db` — `CCatTrgrData::EnableClose`.
pub unsafe fn fn_271192db(this: *mut u8, param_1: i32) {
    wr32(this, 0x2c, param_1 as u32);
}

/// `mnyutil:271192ec` — `CCatTrgrData::FItemChkd`.
pub unsafe fn fn_271192ec(this: *const u8) -> i32 {
    if rd32(this, 0xc) != 0
        || rd32(this, 0x10) != 0
        || rd32(this, 0x28) != 0
        || rd32(this, 0x2c) != 0
    {
        return 1;
    }
    0
}

// ---------------------------------------------------------------------------
// CSecTrgrData e CDateTrgrData.
// ---------------------------------------------------------------------------

/// `mnyutil:27102ddc` — `CSecTrgrData::FItemChkd`.
pub unsafe fn fn_27102ddc(this: *const u8) -> i32 {
    if rd32(this, 0xc) != 0 || rd32(this, 0x1c) != 0 {
        return 1;
    }
    0
}

/// `mnyutil:271196ef` — `CSecTrgrData::EnableHigh`.
pub unsafe fn fn_271196ef(this: *mut u8, param_1: i32) {
    wr32(this, 0xc, param_1 as u32);
}

/// `mnyutil:27119722` — `CSecTrgrData::EnableLow`.
pub unsafe fn fn_27119722(this: *mut u8, param_1: i32) {
    wr32(this, 0x1c, param_1 as u32);
}

/// `mnyutil:271195a2` — `CDateTrgrData::EnableAdv`.
pub unsafe fn fn_271195a2(this: *mut u8, param_1: i32) {
    wr32(this, 0xc, param_1 as u32);
}

// ---------------------------------------------------------------------------
// CAdvOpts — maschera dei bit ADVC.
// ---------------------------------------------------------------------------

/// `mnyutil:27119840` — `GrfadvcFromAdvc`: bit `ADVC` nella maschera.
pub unsafe fn fn_27119840(param_1: i32) -> i32 {
    (1u32 << (param_1 as u8 & 0x1f)) as i32
}

/// `mnyutil:2711984a` — `CAdvOpts::FAdvEnabled`.
pub unsafe fn fn_2711984a(this: *const u8, param_1: i32) -> i32 {
    ((1u32 << (param_1 as u8 & 0x1f)) & rd32(this, 0)) as i32
}

/// `mnyutil:2711985a` — `CAdvOpts::EnableAdv`.
pub unsafe fn fn_2711985a(this: *mut u8, param_1: i32, param_2: i32) {
    let bit = 1u32 << (param_1 as u8 & 0x1f);
    if param_2 == 0 {
        wr32(this, 0, rd32(this, 0) & !bit);
    } else {
        wr32(this, 0, rd32(this, 0) | bit);
    }
}

/// `mnyutil:27119879` — `CAdvOpts::FIsAdvUsrDefined`.
pub unsafe fn fn_27119879(param_1: i32) -> i32 {
    if param_1 == 0 || param_1 == 1 || param_1 == 2 || param_1 == 3 {
        return 1;
    }
    0
}

// ---------------------------------------------------------------------------
// CPipe — stato della pipe.
// ---------------------------------------------------------------------------

/// `mnyutil:2710812b` — `CPipe::Close`.
pub unsafe fn fn_2710812b(this: *mut u8) {
    wr32(this, 0xc, 1);
}

/// `mnyutil:27109cf7` — `CPipe::Open`: azzera prima `0xc`, poi `8`.
pub unsafe fn fn_27109cf7(this: *mut u8) {
    wr32(this, 0xc, 0);
    wr32(this, 8, 0);
}

/// `mnyutil:27108133` — `CPipe::SetMultiThreaded`.
pub unsafe fn fn_27108133(this: *mut u8, param_1: i32) {
    wr32(this, 0x14, param_1 as u32);
}

/// `mnyutil:2710813d` — `CPipe::operator=`: sei dword consecutive.
pub unsafe fn fn_2710813d(this: *mut u8, param_1: *const u8) -> *mut u8 {
    for i in 0..6 {
        wr32(this, i * 4, rd32(param_1, i * 4));
    }
    this
}

// ---------------------------------------------------------------------------
// Lotto 1B-8 — completamento con tre strutture dati di mnyutil.
// ---------------------------------------------------------------------------

/// `mnyutil:27116457` — `CVtabData::CVtabData(void)`: azzera i campi e porta
/// a `-1` quelli a `+0xc` e `+0x10`.
pub unsafe fn fn_27116457(this: *mut u8) {
    wr32(this, 0x10, 0xffff_ffff);
    wr32(this, 0xc, 0xffff_ffff);
    wr32(this, 4, 0);
    wr32(this, 8, 0);
    wr32(this, 0, 0);
    wr32(this, 0x14, 0);
    wr32(this, 0x18, 0);
    wr32(this, 0x1c, 0);
}

/// `mnyutil:2711903d` — `CVtabData::operator=`: otto dword consecutive.
pub unsafe fn fn_2711903d(this: *mut u8, param_1: *const u8) -> *mut u8 {
    for i in 0..8 {
        wr32(this, i * 4, rd32(param_1, i * 4));
    }
    this
}

/// `mnyutil:2711909f` — `CMnyOverlay::CMnyOverlay(void)`: azzera `0x0` e
/// `+0xc`, porta a `-1` `+4` e `+8`.
pub unsafe fn fn_2711909f(this: *mut u8) {
    wr32(this, 0, 0);
    wr32(this, 0xc, 0);
    wr32(this, 8, 0xffff_ffff);
    wr32(this, 4, 0xffff_ffff);
}

// ---------------------------------------------------------------------------
// Lotto 1B-9 — accessori e copiatori delle stesse strutture dati.
// ---------------------------------------------------------------------------

/// `mnyutil:27102f81` — `CAVTriggerEngine::FCanReplay`: byte a `0x124` non nullo.
pub unsafe fn fn_27102f81(this: *const u8) -> i32 {
    (*this.add(0x124) != 0) as i32
}

/// `mnyutil:27102f8d` — `CAVTriggerEngine::operator=`: 0x8f dword consecutive.
pub unsafe fn fn_27102f8d(this: *mut u8, param_1: *const u8) -> *mut u8 {
    for i in 0..0x8f {
        wr32(this, i * 4, rd32(param_1, i * 4));
    }
    this
}

/// `mnyutil:271190fe` — `CTrgrData::HobjGet`: dword a `+4`.
pub unsafe fn fn_271190fe(this: *const u8) -> i32 {
    rd32(this, 4) as i32
}

/// `mnyutil:2711910c` — `CTrgrData::ISGet`: enum a `+8`.
pub unsafe fn fn_2711910c(this: *const u8) -> i32 {
    rd32(this, 8) as i32
}

/// `mnyutil:2711914b` — `CAdvOpts::GrfAdvcGet`: maschera a `0x0`.
pub unsafe fn fn_2711914b(this: *const u8) -> u32 {
    rd32(this, 0)
}

/// `mnyutil:2711915b` — `CAcctTrgrData::FAbvEnabled`: flag a `+0xc`.
pub unsafe fn fn_2711915b(this: *const u8) -> i32 {
    rd32(this, 0xc) as i32
}

/// `mnyutil:27119199` — `CAcctTrgrData::FBlwEnabled`: flag a `+0x20`.
pub unsafe fn fn_27119199(this: *const u8) -> i32 {
    rd32(this, 0x20) as i32
}

/// `mnyutil:2711927d` — `CCatTrgrData::FChartEnabled`: flag a `+0xc`.
pub unsafe fn fn_2711927d(this: *const u8) -> i32 {
    rd32(this, 0xc) as i32
}

/// `mnyutil:2711928b` — `CCatTrgrData::FOvrEnabled`: flag a `+0x10`.
pub unsafe fn fn_2711928b(this: *const u8) -> i32 {
    rd32(this, 0x10) as i32
}

/// `mnyutil:271192c9` — `CCatTrgrData::FBdgtEnabled`: flag a `+0x28`.
pub unsafe fn fn_271192c9(this: *const u8) -> i32 {
    rd32(this, 0x28) as i32
}

/// `mnyutil:271192d7` — `CCatTrgrData::FCloseEnabled`: flag a `+0x2c`.
pub unsafe fn fn_271192d7(this: *const u8) -> i32 {
    rd32(this, 0x2c) as i32
}

/// `mnyutil:271195ac` — `CDateTrgrData::SzEventGet`: indirizzo `this + 0x10`.
pub unsafe fn fn_271195ac(this: *mut u8) -> *mut u8 {
    this.add(0x10)
}

/// `mnyutil:27119606` — `CDateTrgrData::FItemChkd`: flag a `+0xc`.
pub unsafe fn fn_27119606(this: *const u8) -> i32 {
    rd32(this, 0xc) as i32
}

/// `mnyutil:271196eb` — `CSecTrgrData::FHighEnabled`: flag a `+0xc`.
pub unsafe fn fn_271196eb(this: *const u8) -> i32 {
    rd32(this, 0xc) as i32
}

/// `mnyutil:2711971e` — `CSecTrgrData::FLowEnabled`: flag a `+0x1c`.
pub unsafe fn fn_2711971e(this: *const u8) -> i32 {
    rd32(this, 0x1c) as i32
}

/// `mnyutil:2711901a` — `CVtabData::FLocked`: dword a `+0x14`.
pub unsafe fn fn_2711901a(this: *const u8) -> i32 {
    rd32(this, 0x14) as i32
}

/// `mnyutil:27119035` — `CVtabData::CtiGet`: dword a `+4`.
pub unsafe fn fn_27119035(this: *const u8) -> i32 {
    rd32(this, 4) as i32
}

/// `mnyutil:27119039` — `CVtabData::ItiOpen`: dword a `+0xc`.
pub unsafe fn fn_27119039(this: *const u8) -> i32 {
    rd32(this, 0xc) as i32
}

/// `mnyutil:27119051` — `CVtabCtl::SetHeight`.
pub unsafe fn fn_27119051(this: *mut u8, param_1: i32) {
    wr32(this, 0xe8, param_1 as u32);
}

/// `mnyutil:2711905e` — `CVtabCtl::SetWidth`.
pub unsafe fn fn_2711905e(this: *mut u8, param_1: i32) {
    wr32(this, 0xec, param_1 as u32);
}

/// `mnyutil:2711906b` — `CVtabCtl::SetXBorder`.
pub unsafe fn fn_2711906b(this: *mut u8, param_1: i32) {
    wr32(this, 0xf0, param_1 as u32);
}

/// `mnyutil:27119078` — `CVtabCtl::SetXIndent`.
pub unsafe fn fn_27119078(this: *mut u8, param_1: i32) {
    wr32(this, 0xfc, param_1 as u32);
}

/// `mnyutil:27119085` — `CVtabCtl::SetYBorder`.
pub unsafe fn fn_27119085(this: *mut u8, param_1: i32) {
    wr32(this, 0xf4, param_1 as u32);
}

/// `mnyutil:27119092` — `CVtabCtl::SetYSpacing`.
pub unsafe fn fn_27119092(this: *mut u8, param_1: i32) {
    wr32(this, 0xf8, param_1 as u32);
}

/// `mnyutil:27116e4e` — `CVtabCtl::OnGetClrs`: dword a `+0xe0`.
pub unsafe fn fn_27116e4e(this: *const u8, _param_1: u32, _param_2: i32) -> i32 {
    rd32(this, 0xe0) as i32
}

/// `mnyutil:27116e57` — `CVtabCtl::OnGetFnts`: dword a `+0xe4`.
pub unsafe fn fn_27116e57(this: *const u8, _param_1: u32, _param_2: i32) -> i32 {
    rd32(this, 0xe4) as i32
}

/// `mnyutil:27116b5b` — `CVtabCtl::IDDGet`: costante `0x6a`.
pub unsafe fn fn_27116b5b(_this: *const u8) -> i32 {
    0x6a
}

/// `mnyutil:271190c6` — `CMnyOverlay::SetIdcMouseOver`.
pub unsafe fn fn_271190c6(this: *mut u8, param_1: i32) {
    wr32(this, 4, param_1 as u32);
}

/// `mnyutil:271190d0` — `CMnyOverlay::SetIdcCurFocus`.
pub unsafe fn fn_271190d0(this: *mut u8, param_1: i32) {
    wr32(this, 8, param_1 as u32);
}

/// `mnyutil:27115bc9` — `CUnicodeSz::CUnicodeSz(void)`: azzera `0x0`.
pub unsafe fn fn_27115bc9(this: *mut u8) {
    wr32(this, 0, 0);
}
