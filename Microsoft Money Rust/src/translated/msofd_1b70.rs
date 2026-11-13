//! Traduzioni 1:1 da `msofd.dll`, lotto 1B-70.
//!
//! Il lotto chiude 21 funzioni che oggi hanno tutti i callee statici gia'
//! tradotti: i setter `VARIANTARG` della famiglia `299076xx`, i due wrapper
//! `CY`/`double` costruiti su `29906aff`/`29906b74`, i gestori della sezione
//! critica e del mutex, i tre accessi `SAFEARRAY` e la copia/rimozione dei
//! record da `0x38` byte.
//!
//! Regole di fedelta':
//!
//! - nessuna costante e' inventata: `0x11`, `0x10`, `4`, `5`, `6`, `2`,
//!   `0xb`, `0xffff`, `0x80`, `1000`, `0x42`, `0x1e`, `0x38`, `0x800a143f`,
//!   `0x800a142c`, `0x8007000e`, `0xffffffff` sono quelli stampati dal
//!   decompilato;
//! - i campi da 4 byte che contengono indirizzi restano handle `u32`,
//!   convertiti a puntatore solo nella chiamata all'API;
//! - `memmove` e' reso con `core::ptr::copy`, che ha la stessa semantica di
//!   copia anche con intervalli sovrapposti; dichiarare il simbolo CRT
//!   `memmove` farebbe scattare il warning del runtime;
//! - le due scritture di `SAFEARRAYBOUND` morte nel ramo di distruzione di
//!   `29908074` (Ghidra assegna `this` a `cElements`/`lLbound` e non le usa)
//!   non sono riprodotte; il ramo restante usa `lLbound = 0` e
//!   `cElements = param_1` come nel decompilato.

#![allow(dead_code)]

use super::mfc::{rd32, wr32};

#[link(name = "oleaut32")]
extern "system" {
    fn SysFreeString(bstr: *mut u16);
    fn SafeArrayLock(array: *mut u8) -> i32;
    fn SafeArrayUnlock(array: *mut u8) -> i32;
    fn SafeArrayDestroy(array: *mut u8) -> i32;
    fn SafeArrayRedim(array: *mut u8, bounds: *mut u8) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn WaitForSingleObject(handle: *mut u8, milliseconds: u32) -> u32;
    fn ReleaseMutex(handle: *mut u8) -> i32;
    fn GlobalAlloc(flags: u32, bytes: usize) -> *mut u8;
    fn GlobalReAlloc(handle: *mut u8, bytes: usize, flags: u32) -> *mut u8;
    fn GlobalFlags(handle: *mut u8) -> u32;
    fn MultiByteToWideChar(
        codepage: u32,
        flags: u32,
        source: *const u8,
        length: i32,
        out: *mut u16,
        out_len: i32,
    ) -> i32;
}

extern "C" {
    fn wcscmp(left: *const u16, right: *const u16) -> i32;
}

/// Legge una word a `offset` dal puntatore.
unsafe fn rd16(ptr: *const u8, offset: usize) -> u16 {
    (ptr.add(offset) as *const u16).read_unaligned()
}

/// Scrive una word a `offset` dal puntatore.
unsafe fn wr16(ptr: *mut u8, offset: usize, value: u16) {
    (ptr.add(offset) as *mut u16).write_unaligned(value);
}

// ---------------------------------------------------------------------------
// BSTR e conversione.
// ---------------------------------------------------------------------------

/// `msofd:2990502e` — libera la BSTR contenuta nello slot e ne copia la nuova.
pub unsafe fn fn_2990502e(param_1: *mut *mut u8) {
    let target = param_1.read_unaligned();
    if !target.is_null() {
        SysFreeString((target as *mut *mut u16).read_unaligned());
        (target as *mut u32).write_unaligned((param_1 as *const u32).add(1).read_unaligned());
    }
}

/// `msofd:29905221` — converte la stringa ANSI con la lunghezza indicata.
pub unsafe fn fn_29905221(this: *mut u8, param_1: i32) -> i32 {
    let mut result = 0;
    let source = rd32(this, 4) as usize as *const u8;
    if !source.is_null() {
        result = MultiByteToWideChar(
            0,
            0,
            source,
            param_1,
            rd32(this, 0x210) as usize as *mut u16,
            rd32(this, 0x214) as i32,
        );
        super::msofd::fn_29905257(this);
    }
    result
}

// ---------------------------------------------------------------------------
// Setter VARIANTARG.
// ---------------------------------------------------------------------------

/// `msofd:2990761a` — imposta `VT_UI1` e il byte a `+8`.
pub unsafe fn fn_2990761a(this: *mut u8, param_1: u8) -> *mut u8 {
    if rd16(this, 0) != 0x11 {
        super::msofd_1b68::fn_299074f0(this);
        wr16(this, 0, 0x11);
    }
    this.add(8).write_unaligned(param_1);
    this
}

/// `msofd:299076ea` — imposta `VT_R4` e il valore a `+8`.
pub unsafe fn fn_299076ea(this: *mut u8, param_1: u32) -> *mut u8 {
    if rd16(this, 0) != 4 {
        super::msofd_1b68::fn_299074f0(this);
        wr16(this, 0, 4);
    }
    wr32(this, 8, param_1);
    this
}

/// `msofd:2990770a` — imposta `VT_R8` e il double a `+8`.
pub unsafe fn fn_2990770a(this: *mut u8, param_1: f64) -> *mut u8 {
    if rd16(this, 0) != 5 {
        super::msofd_1b68::fn_299074f0(this);
        wr16(this, 0, 5);
    }
    (this.add(8) as *mut f64).write_unaligned(param_1);
    this
}

/// `msofd:299076c3` — imposta `VT_CY` e le due dword a `+8`/`+0xc`.
pub unsafe fn fn_299076c3(this: *mut u8, param_1: u32, param_2: u32) -> *mut u8 {
    if rd16(this, 0) != 6 {
        super::msofd_1b68::fn_299074f0(this);
        wr16(this, 0, 6);
    }
    wr32(this, 8, param_1);
    wr32(this, 0xc, param_2);
    this
}

/// `msofd:2990763a` — imposta `VT_I2`, con scorciatoia `VT_BOOL`.
pub unsafe fn fn_2990763a(this: *mut u8, param_1: i16) -> *mut u8 {
    if rd16(this, 0) != 2 {
        if rd16(this, 0) == 0xb {
            let value = if param_1 == 0 { 0 } else { 0xffff };
            wr16(this, 8, value);
            return this;
        }
        super::msofd_1b68::fn_299074f0(this);
        wr16(this, 0, 2);
    }
    wr16(this, 8, param_1 as u16);
    this
}

/// `msofd:2990c584` — libera la variante a `+0x10` e azzera tre dword.
pub unsafe fn fn_2990c584(param_1: *mut u8) {
    if rd16(param_1, 16) != 0 {
        super::msofd_1b68::fn_299074f0(param_1.add(16));
    }
    wr32(param_1, 0, 0);
    wr32(param_1, 4, 0);
    wr32(param_1, 8, 0);
}

// ---------------------------------------------------------------------------
// CY / double.
// ---------------------------------------------------------------------------

/// `msofd:29906c79` — moltiplica il `CY` tramite `29906aff` e copia il risultato.
pub unsafe fn fn_29906c79(this: *mut u8, param_1: f64) -> *mut u8 {
    if rd32(this, 8) == 0 {
        let mut buffer = [0u32; 4];
        let value = super::msofd_1b69::fn_29906aff(this, buffer.as_mut_ptr(), param_1);
        super::msofd::fn_29906468(this, value as *const u8);
    }
    this
}

/// `msofd:29906ca8` — divide il `CY` tramite `29906b74` e copia il risultato.
pub unsafe fn fn_29906ca8(this: *mut u8, param_1: f64) -> *mut u8 {
    if rd32(this, 8) == 0 {
        let mut buffer = [0u32; 4];
        let value = super::msofd_1b69::fn_29906b74(this, buffer.as_mut_ptr(), param_1);
        super::msofd::fn_29906468(this, value as *const u8);
    }
    this
}

// ---------------------------------------------------------------------------
// Sincronizzazione.
// ---------------------------------------------------------------------------

/// `msofd:29903212` — attende il mutex per 1000 ms.
pub unsafe fn fn_29903212(param_1: *mut u8) -> u32 {
    let status = WaitForSingleObject(rd32(param_1, 0x14) as usize as *mut u8, 1000);
    if status != 0x80 && status != 0 {
        return 0x800a_143f;
    }
    0
}

/// `msofd:29903234` — rilascia il mutex.
pub unsafe fn fn_29903234(param_1: *mut u8) -> u32 {
    if ReleaseMutex(rd32(param_1, 0x14) as usize as *mut u8) == 0 {
        0x800a_142c
    } else {
        0
    }
}

/// `msofd:29904f97` — crea le due sezioni critiche se assenti.
pub unsafe fn fn_29904f97(param_1: *mut u8) {
    if rd32(param_1, 0x18) == 0 {
        let status = super::msofd_1b68::fn_2992472c(param_1.add(0x18) as *mut *mut u8);
        if (status as i32) < 0 {
            return;
        }
    }
    if rd32(param_1, 0x1c) == 0 {
        super::msofd_1b68::fn_2992472c(param_1.add(0x1c) as *mut *mut u8);
    }
}

/// `msofd:29904fc1` — elimina le due sezioni critiche e azzera gli slot.
pub unsafe fn fn_29904fc1(param_1: *mut u8) {
    let first = rd32(param_1, 0x18) as usize as *mut u8;
    if !first.is_null() {
        super::msofd_1b68::fn_2992474f(first);
        wr32(param_1, 0x18, 0);
    }
    let second = rd32(param_1, 0x1c) as usize as *mut u8;
    if !second.is_null() {
        super::msofd_1b68::fn_2992474f(second);
        wr32(param_1, 0x1c, 0);
    }
}

// ---------------------------------------------------------------------------
// SAFEARRAY.
// ---------------------------------------------------------------------------

/// `msofd:29907f97` — blocca l'array, incrementa il contatore e ne legge la dimensione.
pub unsafe fn fn_29907f97(param_1: *mut u8) -> u32 {
    let array = rd32(param_1, 8) as usize as *mut u8;
    if !array.is_null() {
        let status = SafeArrayLock(array);
        if status >= 0 {
            wr32(param_1, 0xc, rd32(param_1, 0xc).wrapping_add(1));
            return rd32(array, 0xc);
        }
    }
    0
}

/// `msofd:29907fbb` — sblocca l'array finche' il contatore non e' zero.
pub unsafe fn fn_29907fbb(param_1: *mut u8) {
    let mut remaining = rd32(param_1, 0xc) as i32;
    while remaining != 0 {
        let array = rd32(param_1, 8) as usize as *mut u8;
        if SafeArrayUnlock(array) < 0 {
            break;
        }
        wr32(param_1, 0xc, rd32(param_1, 0xc).wrapping_sub(1));
        remaining = rd32(param_1, 0xc) as i32;
    }
}

/// `msofd:29908074` — distrugge o ridimensiona l'array.
pub unsafe fn fn_29908074(this: *mut u8, param_1: u32) -> i32 {
    if param_1 == 0 {
        SafeArrayDestroy(rd32(this, 8) as usize as *mut u8);
        wr32(this, 8, 0);
        0
    } else {
        let mut bounds = [0u8; 8];
        (bounds.as_mut_ptr() as *mut u32).write_unaligned(0);
        (bounds.as_mut_ptr() as *mut u32).add(1).write_unaligned(param_1);
        SafeArrayRedim(rd32(this, 8) as usize as *mut u8, bounds.as_mut_ptr())
    }
}

// ---------------------------------------------------------------------------
// Tabelle e blocchi.
// ---------------------------------------------------------------------------

/// `msofd:29902833` — cerca la stringa nella tabella e ne restituisce il record.
pub unsafe fn fn_29902833(
    this: *mut u8,
    param_1: *const u16,
    param_2: *mut u32,
) -> *mut u8 {
    if !param_2.is_null() {
        param_2.write_unaligned(0xffff_ffff);
    }
    if rd32(this, 0x14) != 0 {
        let mut index = 0u32;
        loop {
            if rd32(this, 0x24) == 0 {
                super::msofd_1b68::fn_299027d4(this.add(0x18));
            }
            let entry = (rd32(this, 0x1c) as i32)
                .wrapping_mul(index as i32)
                .wrapping_add(rd32(this, 0x24) as i32);
            let text = (entry as usize as *const u8).add(0x18) as *const u16;
            if wcscmp(param_1, text) == 0 {
                if !param_2.is_null() {
                    param_2.write_unaligned(index);
                }
                return entry as usize as *mut u8;
            }
            index = index.wrapping_add(1);
            if index >= rd32(this, 0x14) {
                break;
            }
        }
    }
    core::ptr::null_mut()
}

/// `msofd:29901aee` — allunga il blocco HGLOBAL di `param_1` elementi.
pub unsafe fn fn_29901aee(this: *mut u8, param_1: i32) -> u32 {
    if param_1 != 0 {
        let bytes = (rd32(this, 8) as i32)
            .wrapping_add(param_1)
            .wrapping_mul(rd32(this, 4) as i32) as u32 as usize;
        let handle;
        if rd32(this, 0) == 0 {
            handle = GlobalAlloc(0x42, bytes);
        } else {
            let flags = GlobalFlags(rd32(this, 0) as usize as *mut u8);
            if flags as u8 != 0 {
                super::msofd_1b68::fn_29902b81(this);
            }
            handle = GlobalReAlloc(rd32(this, 0) as usize as *mut u8, bytes, 0x42);
            if !handle.is_null() {
                wr32(this, 0, handle as usize as u32);
            }
        }
        wr32(this, 0, handle as usize as u32);
        if handle.is_null() {
            return 0x8007_000e;
        }
        super::msofd_1b68::fn_299027d4(this);
        wr32(this, 8, rd32(this, 8).wrapping_add(param_1 as u32));
    }
    0
}

/// `msofd:298df466` — inserisce `param_3` record da `0x38` byte in `param_1`.
pub unsafe fn fn_298df466(this: *mut u8, param_1: i32, param_2: i32, param_3: i32) {
    let mut count = param_3;
    let before = rd32(this, 4) as i32;
    if param_1 < before {
        super::msofd_array::fn_298df674(this, before.wrapping_add(param_3), -1);
        let base = rd32(this, 0) as usize as *mut u8;
        core::ptr::copy(
            base.add((param_1.wrapping_mul(0x38)) as u32 as usize),
            base.add((param_1.wrapping_add(param_3).wrapping_mul(0x38)) as u32 as usize),
            before
                .wrapping_mul(0x38)
                .wrapping_add(param_1.wrapping_mul(-0x38)) as u32 as usize,
        );
        super::msofd::fn_298df7c8(
            base.add((param_1.wrapping_mul(0x38)) as u32 as usize),
            param_3,
        );
    } else {
        super::msofd_array::fn_298df674(this, param_1.wrapping_add(param_3), -1);
    }
    if param_3 != 0 {
        let mut offset = param_1.wrapping_mul(0x38);
        loop {
            let base = rd32(this, 0) as usize as *mut u8;
            let entry = base.add(offset as u32 as usize);
            offset = offset.wrapping_add(0x38);
            super::msofd::fn_298df413(entry, param_2 as usize as *const u8);
            count -= 1;
            if count == 0 {
                break;
            }
        }
    }
}

/// `msofd:2981b14f` — carica la stringa di risorsa `+0x114` nel campo `+0x14`.
pub unsafe fn fn_2981b14f(param_1: *mut u8) {
    wr32(param_1, 0xc, 1);
    let loaded = super::msofd_1b69::fn_2981b10b(
        rd32(param_1, 0x114),
        param_1.add(0x14) as *mut u16,
        0x80,
    );
    wr32(param_1, 0x10, (loaded != 0) as u32);
}
