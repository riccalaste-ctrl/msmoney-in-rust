//! Traduzioni 1:1 da `msofd.dll`, lotto 1B-68.
//!
//! Tre famiglie deducibili dal solo decompilato:
//!
//! - sezione critica (`2992470b`..`29924770`, `29819f09`, `29819f83`,
//!   `2981a027`): le API kernel32 sono chiamate con il nome che compare nel
//!   corpo decompilato; lo slot che riceve il puntatore e' modellato a
//!   larghezza di puntatore, perche' nel binario 32-bit era una dword;
//! - `VARIANTARG` (`29807e96`..`29806127`): `VariantClear`/`VariantCopy` sono
//!   import di oleaut32, `vt` a `0x0` e `scode` a `+8`, come nel decompilato;
//! - handle HGLOBAL/HANDLE (`2981bbeb`..`298136c3`): i campi restano handle
//!   `u32` verso il pool, convertiti a puntatore solo al momento della chiamata
//!   all'API, come nel resto dei moduli tradotti.
//!
//! Nessun contenuto di tabella, IID o costante e' inventato: le costanti sono
//! quelle stampate dal decompilato (`0x80004003`, `0x80070057`, `0x8007000e`,
//! `-0x7ff5ec5f`, `0x400c`, `0xd`, `9`, `10`).

#![allow(dead_code)]

use super::mfc::{rd32, wr32};

// `oleaut32` e `kernel32` esistono solo su Windows: senza la condizione il
// linker degli altri bersagli riceve `-loleaut32` / `-lkernel32` e fallisce.
#[cfg_attr(windows, link(name = "oleaut32"))]
extern "system" {
    fn VariantClear(pvarg: *mut u8) -> i32;
    fn VariantCopy(dest: *mut u8, source: *const u8) -> i32;
    fn SysAllocStringLen(string: *const u16, len: u32) -> *mut u16;
    fn SysStringByteLen(bstr: *const u16) -> u32;
}

#[cfg_attr(windows, link(name = "kernel32"))]
extern "system" {
    fn EnterCriticalSection(section: *mut u8);
    fn LeaveCriticalSection(section: *mut u8);
    fn DeleteCriticalSection(section: *mut u8);
    fn InitializeCriticalSection(section: *mut u8);
    fn GlobalLock(handle: *mut u8) -> *mut u8;
    fn GlobalUnlock(handle: *mut u8) -> i32;
    fn GlobalFlags(handle: *mut u8) -> u32;
    fn GlobalFree(handle: *mut u8) -> *mut u8;
    fn FreeResource(resource: *mut u8) -> i32;
    fn CloseHandle(handle: *mut u8) -> i32;
    fn UnmapViewOfFile(view: *const u8) -> i32;
}

extern "C" {
    #[link_name = "malloc"]
    fn local_1b68_malloc(size: usize) -> *mut core::ffi::c_void;

    #[link_name = "free"]
    fn local_1b68_free(ptr: *mut core::ffi::c_void);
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
// Sezione critica: wrapper delle API kernel32 e accesso protetto al campo.
// ---------------------------------------------------------------------------

/// `msofd:29924765` — entra nella sezione critica.
pub unsafe fn fn_29924765(param_1: *mut u8) {
    EnterCriticalSection(param_1);
}

/// `msofd:29924770` — esce dalla sezione critica.
pub unsafe fn fn_29924770(param_1: *mut u8) {
    LeaveCriticalSection(param_1);
}

/// `msofd:2992470b` — prende la sezione critica del singleton e la blocca.
pub unsafe fn fn_2992470b(param_1: *mut *mut u8) -> *mut *mut u8 {
    let singleton = super::msofd::fn_299245b1();
    let section = (singleton.add(0x18) as *mut *mut u8).read_unaligned();
    param_1.write_unaligned(section);
    fn_29924765(section);
    param_1
}

/// `msofd:29924723` — sblocca la sezione critica contenuta nello slot.
pub unsafe fn fn_29924723(param_1: *mut *mut u8) {
    fn_29924770(param_1.read_unaligned());
}

/// `msofd:2992472c` — alloca e inizializza una sezione critica da `0x18` byte.
pub unsafe fn fn_2992472c(param_1: *mut *mut u8) -> u32 {
    let section = local_1b68_malloc(0x18) as *mut u8;
    param_1.write_unaligned(section);
    if section.is_null() {
        return 0x8007_000e;
    }
    InitializeCriticalSection(section);
    0
}

/// `msofd:2992474f` — elimina la sezione critica e libera il blocco.
pub unsafe fn fn_2992474f(param_1: *mut u8) {
    DeleteCriticalSection(param_1);
    local_1b68_free(param_1.cast());
}

/// `msofd:29819f09` — legge la dword a `this-0x18` sotto sezione critica.
pub unsafe fn fn_29819f09(param_1: *mut u8, param_2: *mut *mut u8) -> u32 {
    if param_2.is_null() {
        return 0x8000_4003;
    }
    param_2.write_unaligned(core::ptr::null_mut());
    let mut slot: *mut u8 = core::ptr::null_mut();
    fn_2992470b(&mut slot as *mut *mut u8);
    param_2.write_unaligned(rd32(param_1.sub(0x18), 0) as usize as *mut u8);
    fn_29924723(&mut slot as *mut *mut u8);
    0
}

/// `msofd:29819f83` — legge la dword a `this-0x240` sotto sezione critica.
pub unsafe fn fn_29819f83(param_1: *mut u8, param_2: *mut *mut u8) -> u32 {
    if param_2.is_null() {
        return 0x8007_0057;
    }
    let mut slot: *mut u8 = core::ptr::null_mut();
    fn_2992470b(&mut slot as *mut *mut u8);
    param_2.write_unaligned(rd32(param_1.sub(0x240), 0) as usize as *mut u8);
    fn_29924723(&mut slot as *mut *mut u8);
    0
}

/// `msofd:2981a027` — scrive il flag booleano a `this-0x23c`.
pub unsafe fn fn_2981a027(param_1: *mut u8, param_2: i16) -> u32 {
    let mut slot: *mut u8 = core::ptr::null_mut();
    fn_2992470b(&mut slot as *mut *mut u8);
    wr32(param_1.sub(0x23c), 0, (param_2 != 0) as u32);
    fn_29924723(&mut slot as *mut *mut u8);
    0
}

// ---------------------------------------------------------------------------
// VARIANTARG: `vt` a 0x0, `wReserved1` a +2, `scode` a +8, valore a +8.
// ---------------------------------------------------------------------------

/// `msofd:29807e96` — rilascia la variante.
pub unsafe fn fn_29807e96(param_1: *mut u8) {
    VariantClear(param_1);
}

/// `msofd:299074f0` — rilascia la variante.
pub unsafe fn fn_299074f0(param_1: *mut u8) {
    VariantClear(param_1);
}

/// `msofd:2980bab0` — rilascia la variante a `+0x10`.
pub unsafe fn fn_2980bab0(param_1: *mut u8) {
    VariantClear(param_1.add(0x10));
}

/// `msofd:29815404` — rilascia la variante a `+0x10`.
pub unsafe fn fn_29815404(param_1: *mut u8) {
    VariantClear(param_1.add(0x10));
}

/// `msofd:299221ab` — rilascia la variante.
pub unsafe fn fn_299221ab(param_1: *mut u8) {
    VariantClear(param_1);
}

/// `msofd:29815300` — copia la variante sorgente a `+0x10`.
pub unsafe fn fn_29815300(this: *mut u8, param_1: *mut u8) {
    VariantCopy(this.add(0x10), param_1);
}

/// `msofd:2990c4e7` — rilascia le varianti a `+0x28` e `+0x10`, in quest'ordine.
pub unsafe fn fn_2990c4e7(param_1: *mut u8) {
    VariantClear(param_1.add(0x28));
    VariantClear(param_1.add(0x10));
}

/// `msofd:2990dbe7` — rilascia le varianti a `+0x48` e `+0x30`, in quest'ordine.
pub unsafe fn fn_2990dbe7(param_1: *mut u8) {
    VariantClear(param_1.add(0x48));
    VariantClear(param_1.add(0x30));
}

/// `msofd:2990756c` — copia la variante e, se fallisce, scrive `VT_ERROR`.
pub unsafe fn fn_2990756c(this: *mut u8, param_1: *mut u8) -> *mut u8 {
    let result = VariantCopy(this, param_1);
    if result < 0 {
        wr16(this, 0, 10);
        wr32(this, 8, result as u32);
    }
    this
}

/// `msofd:2990758c` — copia la variante e, se fallisce, scrive `VT_ERROR`.
pub unsafe fn fn_2990758c(this: *mut u8, param_1: *mut u8) -> *mut u8 {
    let result = VariantCopy(this, param_1);
    if result < 0 {
        wr16(this, 0, 10);
        wr32(this, 8, result as u32);
    }
    this
}

/// `msofd:299075ac` — copia la variante e, se fallisce, scrive `VT_ERROR`.
pub unsafe fn fn_299075ac(this: *mut u8, param_1: *mut u8) -> *mut u8 {
    let result = VariantCopy(this, param_1);
    if result < 0 {
        wr16(this, 0, 10);
        wr32(this, 8, result as u32);
    }
    this
}

/// `msofd:299073f1` — azzera la variante, copia e scrive `VT_ERROR` se fallisce.
pub unsafe fn fn_299073f1(this: *mut u8, param_1: *mut u8) -> *mut u8 {
    wr16(this, 0, 0);
    wr16(this, 2, 0);
    wr32(this, 8, 0);
    let result = VariantCopy(this, param_1);
    if result < 0 {
        wr16(this, 0, 10);
        wr32(this, 8, result as u32);
    }
    this
}

/// `msofd:2990741e` — azzera la variante, copia e scrive `VT_ERROR` se fallisce.
pub unsafe fn fn_2990741e(this: *mut u8, param_1: *mut u8) -> *mut u8 {
    wr16(this, 0, 0);
    wr16(this, 2, 0);
    wr32(this, 8, 0);
    let result = VariantCopy(this, param_1);
    if result < 0 {
        wr16(this, 0, 10);
        wr32(this, 8, result as u32);
    }
    this
}

/// `msofd:2990744b` — azzera la variante, copia e scrive `VT_ERROR` se fallisce.
pub unsafe fn fn_2990744b(this: *mut u8, param_1: *mut u8) -> *mut u8 {
    wr16(this, 0, 0);
    wr16(this, 2, 0);
    wr32(this, 8, 0);
    let result = VariantCopy(this, param_1);
    if result < 0 {
        wr16(this, 0, 10);
        wr32(this, 8, result as u32);
    }
    this
}

/// `msofd:2980bcf4` — copia solo varianti `VT_DISPATCH`/`VT_UNKNOWN`.
pub unsafe fn fn_2980bcf4(param_1: *mut u8, param_2: *mut u8) -> i32 {
    let mut source = param_1;
    let mut vt = rd16(source, 0);
    if vt == 0x400c {
        source = (source.add(8) as *mut *mut u8).read_unaligned();
        vt = rd16(source, 0);
    }
    if vt == 0xd || vt == 9 {
        VariantCopy(param_2, source)
    } else {
        -0x7ff5_ec5f
    }
}

/// `msofd:29806127` — inoltra la copia condizionata e non restituisce nulla.
pub unsafe fn fn_29806127(param_1: *mut u8, param_2: *mut u8) {
    fn_2980bcf4(param_1, param_2);
}

/// `msofd:2980babb` — copia la variante annidata e tre dword; la terza e' zero se `param_2` e' zero.
pub unsafe fn fn_2980babb(this: *mut u8, param_1: *mut u32, param_2: i32) {
    fn_299075ac(this.add(0x10), param_1.add(4) as *mut u8);
    wr32(this, 0, param_1.read_unaligned());
    wr32(this, 4, param_1.add(1).read_unaligned());
    let third = if param_2 == 0 {
        0
    } else {
        param_1.add(2).read_unaligned()
    };
    wr32(this, 8, third);
}

// ---------------------------------------------------------------------------
// Handle HGLOBAL/HANDLE: i campi restano dword; la conversione a puntatore
// avviene solo nella chiamata all'API, come nel resto dei moduli tradotti.
// ---------------------------------------------------------------------------

/// `msofd:2981bbeb` — libera la risorsa caricata e azzera le quattro dword.
pub unsafe fn fn_2981bbeb(param_1: *mut u8) {
    let resource = rd32(param_1, 8);
    if resource != 0 {
        FreeResource(resource as usize as *mut u8);
    }
    wr32(param_1, 0, 0);
    wr32(param_1, 4, 0);
    wr32(param_1, 8, 0);
    wr32(param_1, 12, 0);
}

/// `msofd:29902b81` — sblocca l'handle e azzera il puntatore se non e' piu' bloccato.
pub unsafe fn fn_29902b81(param_1: *mut u8) {
    let handle = rd32(param_1, 0);
    if handle != 0 {
        GlobalUnlock(handle as usize as *mut u8);
        let flags = GlobalFlags(handle as usize as *mut u8);
        if flags & 0xff == 0 {
            wr32(param_1, 12, 0);
        }
    }
}

/// `msofd:299027d4` — blocca l'handle una sola volta e riporta se il blocco esiste.
pub unsafe fn fn_299027d4(param_1: *mut u8) -> bool {
    if rd32(param_1, 12) == 0 {
        let handle = rd32(param_1, 0);
        if handle == 0 {
            wr32(param_1, 12, 0);
        } else {
            let locked = GlobalLock(handle as usize as *mut u8);
            wr32(param_1, 12, locked as usize as u32);
        }
    }
    rd32(param_1, 12) != 0
}

/// `msofd:29901abe` — sblocca fino all'ultimo blocco e libera l'handle.
pub unsafe fn fn_29901abe(param_1: *mut u8) {
    let mut handle = rd32(param_1, 0);
    if handle != 0 {
        while GlobalFlags(handle as usize as *mut u8) & 0xff != 0 {
            fn_29902b81(param_1);
            handle = rd32(param_1, 0);
        }
        GlobalFree(rd32(param_1, 0) as usize as *mut u8);
        wr32(param_1, 0, 0);
    }
}

/// `msofd:299045fe` — smappa la vista, chiude l'handle e azzera la coppia.
pub unsafe fn fn_299045fe(param_1: *mut u8) -> u32 {
    let view = rd32(param_1, 4);
    if view != 0 {
        UnmapViewOfFile(view as usize as *const u8);
    }
    let handle = rd32(param_1, 0);
    if handle != 0 {
        CloseHandle(handle as usize as *mut u8);
    }
    wr32(param_1, 4, 0);
    wr32(param_1, 0, 0);
    0
}

/// `msofd:298136c3` — rilascia la mappatura a `this+4`.
pub unsafe fn fn_298136c3(param_1: *mut u8) {
    fn_299045fe(param_1.add(4));
}

// ---------------------------------------------------------------------------
// BSTR.
// ---------------------------------------------------------------------------

/// `msofd:29906398` — alloca una stringa BSTR; il decompilato non dichiara il
/// ritorno, ma i chiamanti leggono il BSTR lasciato in `EAX` da
/// `SysAllocStringLen`, quindi il wrapper lo restituisce.
pub unsafe fn fn_29906398(param_1: *const u16, param_2: u32) -> *mut u16 {
    SysAllocStringLen(param_1, param_2)
}

/// `msofd:298fff34` — copia al massimo `param_3 - 1` byte e chiude a zero.
pub unsafe fn fn_298fff34(param_1: *const u16, param_2: *mut u8, param_3: i32) -> usize {
    let mut size = if param_1.is_null() {
        0
    } else {
        SysStringByteLen(param_1)
    };
    if param_2.is_null() || param_3 == 0 {
        size = 0;
    } else {
        let limit = (param_3 as u32).wrapping_sub(1);
        if limit <= size {
            size = limit;
        }
        if size != 0 {
            core::ptr::copy(param_1 as *const u8, param_2, size as usize);
        }
        (param_2.add(size as usize * 2) as *mut u16).write_unaligned(0);
    }
    size as usize
}
