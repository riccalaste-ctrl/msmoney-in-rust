//! Traduzioni 1:1 da `taxutil.dll` (calcolo fiscale), lotto 1B-4.
//!
//! Lotto: 30 funzioni `compila`. Ogni funzione conserva l'indirizzo originale
//! nel nome, l'ordine delle operazioni e gli offset dei campi del decompilato.
//! Lo stato massimo dichiarato resta `compila`: nessuna equivalenza provata.
//!
//! Strutture prerequisito ricostruite dagli offset osservati nel decompilato:
//!
//! - `CTaxItemIterator` (0xc8 byte osservati): vtable a `0x0`; array di form a
//!   `+4` (record da `0xc`); conteggio form a `0x14`; indici di scansione a
//!   `0x18`, `0x34`, `0x58`, `0x60`, `0x68`, `0x74`; flag `0x70`, `0x84`,
//!   `0x98`; `CAmt` corrente a `0x88` (12 byte); contatore copie a `0x9c`;
//!   array FLE a `0xa4` (record da 8 byte) con conteggio a `0xa8` e indice a
//!   `0xb4`. I campi puntatore sono handle `u32` verso `LIST_POOL`: sul target
//!   x64 un puntatore da 8 byte non entrerebbe negli offset da 4 byte.
//! - `CTaxCal`: vtable a `0x0`; blocchi `CTaxRate*` a `0x10`, `0x20`, `0x30`,
//!   `0x40`, `0x50`; `WSTax2KPB` di default a `0x60` e di lavoro a `0x160`
//!   (0x100 byte); anno fiscale `double` a `0x260`; stato di dichiarazione a
//!   `0x268`; flag dirty/validita' a `0x26c`, `0x270`, `0x274`, `0x278`;
//!   `0x2a0` a `-1` in `CommonInit`.
//! - `CSCCal`: blocco `WSSC2K` di default a `0x10` e di lavoro a `0x12c`
//!   (0x11c byte); flag a `0x248`, `0x24c`, `0x250`; anno fiscale a `0x254`.
//! - `CAmt`: valore da 12 byte (tre dword), restituito per puntatore nascosto.
//! - `SOTXC`: enum a 32 bit; `2` significa «riga di transazione».
//!
//! In questo lotto non servono `CString`, `CArchive` o vtable della property
//! sheet: si usa solo il layer condiviso dei campi a larghezza fissa
//! (`translated::mfc`). Le tabelle dati (`s_dErrVal_exref`, `DAT_295c59e8`,
//! `s_rgtwsd`) non sono toccate da queste 30 funzioni e restano fuori lotto.

#![allow(dead_code)]

use std::sync::Mutex;

use super::mfc::{cp, rd32, rdf64, wr32, wrf64};

/// Pool dei contenitori con puntatore a 32 bit nel binario originale.
///
/// `0x4` di `CTaxItemIterator` e `0xa4` sono indirizzi nel binario 32-bit; qui
/// sono handle verso questo pool di byte, con la stessa convenzione usata dal
/// layer array di `mpdtval`.
static LIST_POOL: Mutex<Vec<Option<Vec<u8>>>> = Mutex::new(Vec::new());

fn list_with(token: u32, f: impl FnOnce(&mut [u8])) {
    if token == 0 {
        return;
    }
    let mut pool = match LIST_POOL.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    if let Some(Some(buffer)) = pool.get_mut(token as usize) {
        f(buffer);
    }
}

// ---------------------------------------------------------------------------
// CTaxItemIterator — getter e operazioni sui contatori.
// ---------------------------------------------------------------------------

/// `taxutil:295bc70b` — `CTaxItemIterator::ItxcCur`, dword a `0x68`.
pub unsafe fn fn_295bc70b(this: *const u8) -> i32 {
    rd32(this, 0x68) as i32
}

/// `taxutil:295bc70f` — `CTaxItemIterator::FEOLGet`, flag di fine elenco.
pub unsafe fn fn_295bc70f(this: *const u8) -> i32 {
    rd32(this, 0x84) as i32
}

/// `taxutil:295bc716` — `CTaxItemIterator::AmtTotalCur`.
/// Il `CAmt` da 12 byte e' restituito via puntatore nascosto, come nel
/// decompilato: tre dword copiate da `0x88`.
pub unsafe fn fn_295bc716(this: *const u8, out: *mut u8) {
    cp(out, this.add(0x88), 12);
}

/// `taxutil:295bc737` — `CTaxItemIterator::CTrnCur`, dword a `0x9c`.
pub unsafe fn fn_295bc737(this: *const u8) -> i32 {
    rd32(this, 0x9c) as i32
}

/// `taxutil:295bc87f` — `CTaxItemIterator::HobjLineCur`, handle riga a `0x74`.
pub unsafe fn fn_295bc87f(this: *const u8) -> i32 {
    rd32(this, 0x74) as i32
}

/// `taxutil:295c1911` — `CTaxItemIterator::SoCurGet`, `SOTXC` a `0x58`.
pub unsafe fn fn_295c1911(this: *const u8) -> i32 {
    rd32(this, 0x58) as i32
}

/// `taxutil:295c1915` — `CTaxItemIterator::FHasLinesCur`:
/// vero quando `SOTXC` non e' `2`.
pub unsafe fn fn_295c1915(this: *const u8) -> i32 {
    (rd32(this, 0x58) != 2) as i32
}

/// `taxutil:295c191f` — `CTaxItemIterator::ItxcFormCur`, form a `0x60`.
pub unsafe fn fn_295c191f(this: *const u8) -> i32 {
    rd32(this, 0x60) as i32
}

/// `taxutil:295c1923` — `CTaxItemIterator::FHasCopiesCur`, dword a `0x98`.
pub unsafe fn fn_295c1923(this: *const u8) -> i32 {
    rd32(this, 0x98) as i32
}

/// `taxutil:295c192a` — `CTaxItemIterator::CpyCur`, copia corrente a `0x64`.
pub unsafe fn fn_295c192a(this: *const u8) -> i32 {
    rd32(this, 0x64) as i32
}

/// `taxutil:295bbcb7` — `CTaxItemIterator::FDoUnused`:
/// vero quando il flag a `0x70` non vale `1`.
pub unsafe fn fn_295bbcb7(this: *const u8) -> i32 {
    (rd32(this, 0x70) != 1) as i32
}

/// `taxutil:295bc821` — `CTaxItemIterator::FHasMultipleCopiesFormCur`.
/// Scorre i form a `+4` (record da `0xc`, campo `+8` = copie) e restituisce 1
/// al primo con piu' di una copia. Se l'array non e' allocato, il pool non ha
/// elementi e il risultato resta 0, senza inventare contenuto.
pub unsafe fn fn_295bc821(this: *const u8) -> i32 {
    let count = rd32(this, 0x14) as i32;
    if count <= 0 {
        return 0;
    }
    let token = rd32(this, 4);
    let mut result = 0;
    list_with(token, |buffer| {
        for index in 0..count as usize {
            let base = index * 0xc;
            if base + 0xc > buffer.len() {
                break;
            }
            let copies = *(buffer.as_ptr().add(base + 8) as *const i32);
            if copies > 1 {
                result = 1;
                break;
            }
        }
    });
    result
}

/// `taxutil:295bc31c` — `CTaxItemIterator::MarkFleUsed`.
/// Cerca `param_1` nell'array FLE a `0xa4` (record da 8 byte) e imposta a 1 il
/// flag a `+4`. La prima scrittura del decompilato riscrive lo stesso valore
/// letto e non ha effetto osservabile.
pub unsafe fn fn_295bc31c(this: *mut u8, param_1: i32) {
    let count = rd32(this, 0xa8) as i32;
    if count <= 0 {
        return;
    }
    let token = rd32(this, 0xa4);
    list_with(token, |buffer| {
        for index in 0..count as usize {
            let base = index * 8;
            if base + 8 > buffer.len() {
                break;
            }
            let value = *(buffer.as_ptr().add(base) as *const i32);
            if value == param_1 {
                *(buffer.as_mut_ptr().add(base) as *mut i32) = value;
                *(buffer.as_mut_ptr().add(base + 4) as *mut i32) = 1;
                return;
            }
        }
    });
}

// ---------------------------------------------------------------------------
// CTaxCal — inizializzazione, stato e blocco WSTax2KPB.
// ---------------------------------------------------------------------------

/// `taxutil:295b8f2b` — `CTaxCal::CommonInit`.
/// `0x2a0` e `0xc` a `-1`, `0x26c` a 1, il `double` a `0x260` e le dword
/// `0x268`, `0x270`, `0x274`, `0x278` a zero.
pub unsafe fn fn_295b8f2b(this: *mut u8) {
    wr32(this, 0x2a0, 0xffff_ffff);
    wr32(this, 0xc, 0xffff_ffff);
    wr32(this, 0x26c, 1);
    wrf64(this, 0x260, 0.0);
    wr32(this, 0x270, 0);
    wr32(this, 0x274, 0);
    wr32(this, 0x278, 0);
    wr32(this, 0x268, 0);
}

/// `taxutil:295b9d79` — `CTaxCal::OnPostNotification`: flag a `0x26c`.
pub unsafe fn fn_295b9d79(this: *mut u8) {
    wr32(this, 0x26c, 1);
}

/// `taxutil:295b9d84` — `CTaxCal::SetRegisterDirty`.
pub unsafe fn fn_295b9d84(this: *mut u8) {
    wr32(this, 0x278, 0);
    wr32(this, 0x270, 1);
    wr32(this, 0x26c, 1);
}

/// `taxutil:295ba6dd` — `CTaxCal::SetFilingStatus`.
/// Seleziona il blocco `CTaxRate*` (1..5) e ne salva il puntatore a `0x268`.
/// Un valore fuori da 1..5 lascia lo stato invariato.
pub unsafe fn fn_295ba6dd(this: *mut u8, param_1: u32) {
    // Il campo a `0x268` e' un puntatore da 4 byte nel binario: qui conserva
    // l'offset del blocco selezionato, per non scrivere 8 byte sopra `0x26c`.
    let offset = match param_1 {
        1 => 0x10,
        2 => 0x20,
        3 => 0x30,
        4 => 0x40,
        5 => 0x50,
        _ => return,
    };
    wr32(this, 0x268, offset);
}

/// `taxutil:295c1559` — `CTaxCal::PwstDataGet`: blocco di lavoro a `0x160`.
pub unsafe fn fn_295c1559(this: *mut u8) -> *mut u8 {
    this.add(0x160)
}

/// `taxutil:295c1560` — `CTaxCal::PwstDataDefGet`: blocco di default a `0x60`.
pub unsafe fn fn_295c1560(this: *mut u8) -> *mut u8 {
    this.add(0x60)
}

/// `taxutil:295c1564` — `CTaxCal::SetPwstData`: copia 0x40 dword (0x100 byte).
pub unsafe fn fn_295c1564(this: *mut u8, param_1: *const u8) {
    cp(this.add(0x160), param_1, 0x100);
}

/// `taxutil:295c157a` — `CTaxCal::SetPwstData` con lunghezza:
/// copia `min(param_2, 0x100)` byte.
pub unsafe fn fn_295c157a(this: *mut u8, param_1: *const u8, param_2: u32) {
    let count = if param_2 < 0x100 { param_2 } else { 0x100 } as usize;
    cp(this.add(0x160), param_1, count);
}

/// `taxutil:295c15aa` — `CTaxCal::DyrGet`: `double` a `0x260`.
pub unsafe fn fn_295c15aa(this: *const u8) -> f64 {
    rdf64(this, 0x260)
}

/// `taxutil:295c15b1` — `CTaxCal::SetDyr`: scrive il `double` a `0x260`.
pub unsafe fn fn_295c15b1(this: *mut u8, param_1: f64) {
    wrf64(this, 0x260, param_1);
}

// ---------------------------------------------------------------------------
// CSCCal — stato e blocco WSSC2K.
// ---------------------------------------------------------------------------

/// `taxutil:295b7dae` — `CSCCal::OnPostNotification`: flag a `0x248`.
pub unsafe fn fn_295b7dae(this: *mut u8) {
    wr32(this, 0x248, 1);
}

/// `taxutil:295b7db9` — `CSCCal::SetRegisterDirty`.
pub unsafe fn fn_295b7db9(this: *mut u8) {
    wr32(this, 0x24c, 1);
    wr32(this, 0x248, 1);
}

/// `taxutil:295c19d0` — `CSCCal::PwsscDataGet`: blocco di lavoro a `0x12c`.
pub unsafe fn fn_295c19d0(this: *mut u8) -> *mut u8 {
    this.add(0x12c)
}

/// `taxutil:295c19d7` — `CSCCal::PwsscDataDefGet`: blocco di default a `0x10`.
pub unsafe fn fn_295c19d7(this: *mut u8) -> *mut u8 {
    this.add(0x10)
}

/// `taxutil:295c19db` — `CSCCal::SetPwsscData`: copia 0x47 dword (0x11c byte).
pub unsafe fn fn_295c19db(this: *mut u8, param_1: *const u8) {
    cp(this.add(0x12c), param_1, 0x11c);
}

/// `taxutil:295c19f1` — `CSCCal::SetPwsscData` con lunghezza:
/// copia `min(param_2, 0x11c)` byte.
pub unsafe fn fn_295c19f1(this: *mut u8, param_1: *const u8, param_2: u32) {
    let count = if param_2 < 0x11c { param_2 } else { 0x11c } as usize;
    cp(this.add(0x12c), param_1, count);
}

/// `taxutil:295c1a21` — `CSCCal::NTaxYearGet`, anno fiscale a `0x254`.
pub unsafe fn fn_295c1a21(this: *const u8) -> i32 {
    rd32(this, 0x254) as i32
}
