//! Traduzioni 1:1 da `msofd.dll`, lotto 1B-69.
//!
//! Chiude i 20 residui di 1B-68 che erano bloccati solo da callee non ancora
//! tradotti o da import API nominati nel decompilato:
//!
//! - conversione ANSI/BSTR (`29905048`, `299051d8`, `2990512d`, `29905216`,
//!   `299063a7`, `29904fea`, `29905007`), con `29906398` di 1B-68 come
//!   allocatore e `29905257` come azzeratore dello stato;
//! - `VARIANTARG` (`299074f8`, `2990767d`, `2990a68e`, `2990c500`,
//!   `298cd8f0`) sopra i wrapper di 1B-68;
//! - `CY`/`double` (`29906aff`, `29906b74`) con `VarR8FromCy` e `299063fb`;
//! - API isolate (`29813ae0`, `29904a82`, `29924b59`, `298ed5a9`,
//!   `2981b10b`, `2981b1c1`).
//!
//! Regole di fedelta':
//!
//! - nessuna costante e' inventata: `0x80004003`-family, `0x800a13af`,
//!   `0x8007000e`, `0x80000000`, `-1`, `3`, `8`, `10`, `0xb` sono quelli
//!   stampati dal decompilato;
//! - i campi da 4 byte che nel binario contengono indirizzi restano handle
//!   `u32` e vengono convertiti a puntatore solo nella chiamata all'API;
//! - i parametri che sono veri puntatori restano `*mut u8`/`*mut u16`;
//! - `wint_t` ha la larghezza di `wchar_t` (2 byte): tutti i chiamanti nel
//!   corpus passano un `wchar_t *` convertito, quindi la scansione e' a word;
//! - in `29906b74` le due dword `local_14`/`local_10` del decompilato non sono
//!   lette da nessun ramo e non vengono riprodotte.

#![allow(dead_code)]

use super::mfc::{rd32, wr32};

#[link(name = "oleaut32")]
extern "system" {
    fn VariantClear(pvarg: *mut u8) -> i32;
    fn VariantChangeType(dest: *mut u8, source: *const u8, flags: u16, vt: u16) -> i32;
    fn SysFreeString(bstr: *mut u16);
    fn SysAllocStringByteLen(string: *const u8, len: u32) -> *mut u16;
    fn SysReAllocString(target: *mut *mut u16, source: *const u16) -> i32;
    fn SafeArrayUnaccessData(array: *mut u8) -> i32;
    fn VarR8FromCy(value: u64, out: *mut f64) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn MultiByteToWideChar(
        codepage: u32,
        flags: u32,
        source: *const u8,
        length: i32,
        out: *mut u16,
        out_len: i32,
    ) -> i32;
    fn WideCharToMultiByte(
        codepage: u32,
        flags: u32,
        source: *const u16,
        length: i32,
        out: *mut u8,
        out_len: i32,
        default_char: *const u8,
        used: *mut i32,
    ) -> i32;
    fn FindResourceW(module: *mut u8, name: *const u16, kind: *const u16) -> *mut u8;
    fn LoadStringW(module: *mut u8, id: u32, buffer: *mut u16, length: i32) -> i32;
    fn FormatMessageW(
        flags: u32,
        source: *const u8,
        message_id: u32,
        language_id: u32,
        buffer: *mut *mut u16,
        size: u32,
        args: *const u8,
    ) -> u32;
    fn LocalFree(memory: *mut u8) -> *mut u8;
    fn IsBadReadPtr(pointer: *const u8, length: usize) -> i32;
    fn IsBadWritePtr(pointer: *mut u8, length: usize) -> i32;
}

extern "C" {
    fn iswspace(c: i32) -> i32;
    fn iswdigit(c: i32) -> i32;
    fn wcslen(string: *const u16) -> usize;
    fn wcscpy(dest: *mut u16, source: *const u16) -> *mut u16;
    fn _wsplitpath(
        path: *const u16,
        drive: *mut u16,
        dir: *mut u16,
        name: *mut u16,
        ext: *mut u16,
    );
    fn _wmakepath(
        path: *mut u16,
        drive: *const u16,
        dir: *const u16,
        name: *const u16,
        ext: *const u16,
    );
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
// Conversione ANSI/BSTR.
// ---------------------------------------------------------------------------

/// `msofd:29905048` — converte in BSTR la stringa ANSI puntata dallo slot.
pub unsafe fn fn_29905048(this: *mut u8, param_1: *mut *mut u8, param_2: i32) {
    if param_2 != 0 {
        return;
    }
    let source = param_1.read_unaligned();
    wr32(this, 0, param_1 as usize as u32);
    wr32(this, 4, source as usize as u32);
    let mut length = MultiByteToWideChar(0, 1, source, -1, core::ptr::null_mut(), 0);
    let wide = super::msofd_1b68::fn_29906398(
        core::ptr::null(),
        length.wrapping_sub(1) as u32,
    ) as *mut u16;
    length = MultiByteToWideChar(0, 1, source, -1, wide, length);
    if length == 0 {
        SysFreeString(wide);
    } else {
        param_1.write_unaligned(wide as *mut u8);
    }
}

/// `msofd:29904fea` — azzera la coppia e delega alla conversione ANSI.
pub unsafe fn fn_29904fea(this: *mut u8, param_1: *mut *mut u8, param_2: i32) -> *mut u8 {
    wr32(this, 0, 0);
    wr32(this, 4, 0);
    fn_29905048(this, param_1, param_2);
    this
}

/// `msofd:29905007` — come `29904fea`, ma solo per `vt == VT_BSTR`.
pub unsafe fn fn_29905007(this: *mut u8, param_1: *mut u16, param_2: i32) -> *mut u8 {
    wr32(this, 0, 0);
    wr32(this, 4, 0);
    if param_1.read_unaligned() == 8 {
        fn_29905048(this, param_1.add(4) as *mut *mut u8, param_2);
    }
    this
}

/// `msofd:299051d8` — converte la stringa ANSI a `+4` nel buffer a `+0x210`.
pub unsafe fn fn_299051d8(param_1: *mut u8) -> i32 {
    let source = rd32(param_1, 4) as usize as *const u8;
    if source.is_null() {
        return 0;
    }
    let mut remaining: u32 = 0xffff_ffff;
    let mut cursor = source;
    loop {
        if remaining == 0 {
            break;
        }
        remaining = remaining.wrapping_sub(1);
        let byte = cursor.read();
        cursor = cursor.add(1);
        if byte == 0 {
            break;
        }
    }
    let length = !remaining as i32;
    let result = MultiByteToWideChar(
        0,
        0,
        source,
        length,
        rd32(param_1, 0x210) as usize as *mut u16,
        rd32(param_1, 0x214) as i32,
    );
    super::msofd::fn_29905257(param_1);
    result
}

/// `msofd:29905216` — lunghezza restituita da `299051d8`, meno il terminatore.
pub unsafe fn fn_29905216(param_1: *mut u8) -> i32 {
    let value = fn_299051d8(param_1);
    if value > 0 {
        value - 1
    } else {
        value
    }
}

/// `msofd:299063a7` — due allocazioni della stessa stringa byte; ne resta una.
pub unsafe fn fn_299063a7(param_1: *const u8, param_2: u32) -> *mut u16 {
    let first = SysAllocStringByteLen(param_1, param_2);
    let second = SysAllocStringByteLen(param_1, param_2);
    if first.is_null() || second.is_null() {
        core::ptr::null_mut()
    } else {
        if first != second {
            SysFreeString(second);
        }
        first
    }
}

/// `msofd:2990512d` — converte una variante `VT_BSTR` in stringa ANSI.
pub unsafe fn fn_2990512d(param_1: *mut u8, param_2: i32) -> u32 {
    let mut result = 0u32;
    if rd16(param_1, 0) == 8 && param_2 == 0 {
        let source = (param_1.add(8) as *mut *const u16).read_unaligned();
        let mut length = WideCharToMultiByte(
            0,
            0,
            source,
            -1,
            core::ptr::null_mut(),
            0,
            core::ptr::null(),
            core::ptr::null_mut(),
        );
        let ansi = fn_299063a7(core::ptr::null(), length.wrapping_sub(1) as u32);
        length = WideCharToMultiByte(
            0,
            0,
            source,
            -1,
            ansi as *mut u8,
            length,
            core::ptr::null(),
            core::ptr::null_mut(),
        );
        if length == 0 {
            SysFreeString(ansi);
            result = 0x800a_13af;
        } else {
            VariantClear(param_1);
            wr16(param_1, 0, 8);
            (param_1.add(8) as *mut *mut u16).write_unaligned(ansi);
        }
    }
    result
}

// ---------------------------------------------------------------------------
// VARIANTARG.
// ---------------------------------------------------------------------------

/// `msofd:299074f8` — cambia il tipo della variante, salvo quando e' gia' quello.
pub unsafe fn fn_299074f8(this: *mut u8, param_1: u16, param_2: *mut u8) {
    let mut target = param_2;
    if target.is_null() {
        target = this;
    }
    if target != this || param_1 != rd16(this, 0) {
        VariantChangeType(this, target, 0, param_1);
        super::msofd::fn_2990774f();
    }
}

/// `msofd:2990767d` — imposta `VT_I4` (o `VT_BOOL`) e il valore a `+8`.
pub unsafe fn fn_2990767d(this: *mut u8, param_1: i32) -> *mut u8 {
    let vt = rd16(this, 0);
    if vt != 3 && vt != 10 {
        if vt == 0xb {
            let value = if param_1 == 0 { 0 } else { 0xffff };
            wr16(this, 8, value);
            return this;
        }
        super::msofd_1b68::fn_299074f0(this);
        wr16(this, 0, 3);
    }
    wr32(this, 8, param_1 as u32);
    this
}

/// `msofd:2990a68e` — inizializza l'inizio dei quattro record da `0x38` byte.
pub unsafe fn fn_2990a68e(param_1: *mut u8) {
    wr32(param_1, 0x1b0, 0xffff_ffff);
    wr32(param_1, 0x1b4, 0xffff_ffff);
    wr32(param_1, 0x1b8, 0);
    wr32(param_1, 0x1bc, 0);
    let mut cursor = param_1.add(0x1c4);
    let mut count = 4;
    while count != 0 {
        wr32(cursor.sub(4), 0, 0xffff_ffff);
        wr32(cursor, 0, 0xffff_ffff);
        wr32(cursor, 4, 0);
        super::msofd_1b68::fn_299074f0(cursor.add(12));
        wr32(cursor, 0x20, 0xffff_ffff);
        let flags = rd32(cursor, 0x1c) & 0xffff_fffc;
        wr32(cursor, 0x1c, flags);
        super::msofd_1b68::fn_299074f0(cursor.add(36));
        let flags = rd32(cursor, 0x1c) & 0xffff_fffb;
        wr32(cursor, 0x1c, flags);
        cursor = cursor.add(0x38);
        count -= 1;
    }
}

/// `msofd:2990c500` — copia tre dword, due varianti e allinea i quattro flag.
pub unsafe fn fn_2990c500(this: *mut u8, param_1: *mut u8) -> *mut u8 {
    wr32(this, 0, rd32(param_1, 0));
    wr32(this, 4, rd32(param_1, 4));
    wr32(this, 8, rd32(param_1, 8));
    super::msofd_1b68::fn_299075ac(this.add(0x10), param_1.add(0x10));
    let source = rd32(param_1, 0x20);
    let mut flags = rd32(this, 0x20);
    flags = (source ^ flags) & 1 ^ flags;
    wr32(this, 0x20, flags);
    flags = (source ^ flags) & 2 ^ flags;
    wr32(this, 0x20, flags);
    flags = (source ^ flags) & 4 ^ flags;
    wr32(this, 0x20, flags);
    flags = (source ^ flags) & 8 ^ flags;
    wr32(this, 0x20, flags);
    wr32(this, 0x24, rd32(param_1, 0x24));
    super::msofd_1b68::fn_299075ac(this.add(0x28), param_1.add(0x28));
    this
}

/// `msofd:298cd8f0` — elimina gli spazi iniziali della BSTR, con riallocazione.
pub unsafe fn fn_298cd8f0(param_1: *mut *mut u16, param_2: i32) -> u32 {
    if param_2 == 0 {
        let original = param_1.read_unaligned();
        let mut index = 1usize;
        while iswspace(original.add(index).read_unaligned() as i32) != 0 {
            index += 1;
        }
        let length = wcslen(original.add(index));
        let copy = fn_299063a7(core::ptr::null(), (length as u32) << 1);
        if !copy.is_null() {
            wcscpy(copy, original.add(index));
            SysFreeString(param_1.read_unaligned());
            param_1.write_unaligned(copy);
            return 0;
        }
    } else {
        let buffer = super::msofd_1b68::fn_29906398(core::ptr::null(), 0xd) as *mut u16;
        if !buffer.is_null() {
            let original = param_1.read_unaligned();
            let mut index = 1usize;
            while iswspace(original.add(index).read_unaligned() as i32) != 0 {
                index += 1;
            }
            wcscpy(buffer, original.add(index));
            let resized = SysReAllocString(param_1, buffer);
            if resized != 0 {
                SysFreeString(buffer);
                return 0;
            }
        }
    }
    0x8007_000e
}

// ---------------------------------------------------------------------------
// CY / double.
// ---------------------------------------------------------------------------

/// `msofd:29906aff` — moltiplica il `CY` per `param_3` e restituisce 12 byte.
pub unsafe fn fn_29906aff(param_1: *mut u8, param_2: *mut u32, param_3: f64) -> *mut u32 {
    if rd32(param_1, 8) == 0 {
        let mut value = 0.0f64;
        let status = VarR8FromCy((param_1 as *const u64).read_unaligned(), &mut value);
        if status < 0 {
            param_2.write_unaligned(0);
            param_2.add(1).write_unaligned(0);
            param_2.add(2).write_unaligned(1);
        } else {
            let mut buffer = [0u8; 16];
            let scaled = super::msofd::fn_299063fb(buffer.as_mut_ptr(), value * param_3);
            param_2.write_unaligned(rd32(scaled, 0));
            param_2.add(1).write_unaligned(rd32(scaled, 4));
            param_2.add(2).write_unaligned(rd32(scaled, 8));
        }
    } else {
        param_2.write_unaligned(rd32(param_1, 0));
        param_2.add(1).write_unaligned(rd32(param_1, 4));
        param_2.add(2).write_unaligned(rd32(param_1, 8));
    }
    param_2
}

/// `msofd:29906b74` — divide il `CY` per `param_3` dopo il controllo di zero.
pub unsafe fn fn_29906b74(param_1: *mut u8, param_2: *mut u32, param_3: f64) -> *mut u32 {
    if rd32(param_1, 8) == 0 {
        let nonzero = super::msofd::fn_299246c5(param_3, 0.0);
        if nonzero != 0 {
            let mut value = 0.0f64;
            let status = VarR8FromCy((param_1 as *const u64).read_unaligned(), &mut value);
            if status >= 0 {
                let mut buffer = [0u8; 16];
                let scaled = super::msofd::fn_299063fb(buffer.as_mut_ptr(), value / param_3);
                param_2.write_unaligned(rd32(scaled, 0));
                param_2.add(1).write_unaligned(rd32(scaled, 4));
                param_2.add(2).write_unaligned(rd32(scaled, 8));
                return param_2;
            }
        }
        let error = if nonzero == 0 { 0x8000_0000 } else { 0 };
        param_2.write_unaligned(0);
        param_2.add(1).write_unaligned(error);
        param_2.add(2).write_unaligned(1);
    } else {
        param_2.write_unaligned(rd32(param_1, 0));
        param_2.add(1).write_unaligned(rd32(param_1, 4));
        param_2.add(2).write_unaligned(rd32(param_1, 8));
    }
    param_2
}

// ---------------------------------------------------------------------------
// API isolate.
// ---------------------------------------------------------------------------

/// `msofd:29813ae0` — rilascia l'accesso all'array puntato dal campo.
pub unsafe fn fn_29813ae0(param_1: *mut u8) {
    SafeArrayUnaccessData(rd32(param_1, 0) as usize as *mut u8);
}

/// `msofd:29904a82` — verifica che il blocco sia leggibile e, se richiesto, scrivibile.
pub unsafe fn fn_29904a82(param_1: *mut u8, param_2: usize, param_3: i32) -> u32 {
    if param_1.is_null() || IsBadReadPtr(param_1, param_2) != 0 {
        return 0;
    }
    if param_3 != 0 && IsBadWritePtr(param_1, param_2) != 0 {
        return 0;
    }
    1
}

/// `msofd:29924b59` — ricompone il percorso con `_wsplitpath` e `_wmakepath`.
pub unsafe fn fn_29924b59(param_1: *const u16, param_2: *mut u16) {
    let mut drive = [0u16; 4];
    let mut dir = [0u16; 260];
    _wsplitpath(
        param_1,
        drive.as_mut_ptr(),
        dir.as_mut_ptr(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    _wmakepath(
        param_2,
        drive.as_ptr(),
        dir.as_ptr(),
        core::ptr::null(),
        core::ptr::null(),
    );
}

/// `msofd:298ed5a9` — riconosce una stringa che inizia e finisce con una cifra.
pub unsafe fn fn_298ed5a9(mut param_1: *mut u16, param_2: u32) -> u32 {
    if param_2 > 0x7fff_ffff {
        if param_1.read_unaligned() != 0 {
            param_1 = param_1.add(1);
        }
        let mut current = param_1.read_unaligned();
        while iswspace(current as i32) != 0 {
            param_1 = param_1.add(1);
            current = param_1.read_unaligned();
        }
        if iswdigit(param_1.read_unaligned() as i32) != 0 {
            return 1;
        }
        if param_1.read_unaligned() != 0 {
            let mut last;
            let mut cursor = param_1;
            loop {
                last = cursor;
                cursor = last.add(1);
                if last.add(1).read_unaligned() == 0 {
                    break;
                }
            }
            if iswdigit(last.read_unaligned() as i32) != 0 {
                return 1;
            }
        }
    }
    0
}

/// `msofd:2981b10b` — carica una stringa di risorsa del modulo del singleton.
pub unsafe fn fn_2981b10b(param_1: u32, param_2: *mut u16, param_3: i32) -> i32 {
    let singleton = super::msofd::fn_299245b1();
    let module = rd32(singleton, 0x14) as usize as *mut u8;
    let name = ((param_1 >> 4).wrapping_add(1) & 0xffff) as usize as *const u16;
    let resource = FindResourceW(module, name, 6usize as *const u16);
    if !resource.is_null() {
        let written = LoadStringW(module, param_1, param_2, param_3);
        if written != 0 {
            return written;
        }
    }
    param_2.write_unaligned(0);
    0
}

/// `msofd:2981b1c1` — formatta il messaggio di sistema e lo copia nel buffer.
pub unsafe fn fn_2981b1c1(
    this: *mut u8,
    param_1: *mut u16,
    param_2: i32,
    param_3: *mut u16,
) -> bool {
    if !param_3.is_null() {
        param_3.write_unaligned(0);
        param_3.add(1).write_unaligned(0);
    }
    let mut buffer: *mut u16 = param_3;
    let written = FormatMessageW(
        0x1100,
        core::ptr::null(),
        rd32(this, 8),
        0x800,
        &mut buffer,
        0,
        core::ptr::null(),
    );
    if written != 0 {
        super::msofd::fn_29924631(param_1, buffer, param_2);
        LocalFree(buffer as *mut u8);
    } else {
        param_1.write_unaligned(0);
    }
    written != 0
}
