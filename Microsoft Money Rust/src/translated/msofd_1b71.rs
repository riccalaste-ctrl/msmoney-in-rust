//! Traduzioni 1:1 da `msofd.dll`, lotto 1B-71.
//!
//! Il lotto chiude 17 funzioni: i candidati che avevano gia' tutti i callee
//! statici tradotti piu' i tre chiamanti sbloccati dai nuovi corpi
//! (`29906c17`, `29908c4f`, `2980ade0`). Le famiglie sono:
//!
//! - gestione della tabella degli oggetti (`29904bcf`, `2990389e`,
//!   `299038f1`, `29903f51`);
//! - `SAFEARRAY` (`29908c15`, `299080ad`, `2990801a`, `29908c4f`,
//!   `2990ad07`);
//! - `CY`/`double` (`29906986`, `29906c17`);
//! - blocchi HGLOBAL (`29901b57`, `2981bb7e`);
//! - crittografia (`29900d13`), stringa ANSI (`299052a4`), reset dei record
//!   (`29908ebf`, `2980ade0`).
//!
//! Regole di fedelta':
//!
//! - nessuna costante e' inventata: `0x6602`, `0x401`, `0x207`, `0x200c`,
//!   `0x800a1408`, `0x8007000e`, `-0x7ff8fff2`, `0x800a142c`,
//!   `-0x7ff5ebc3` sono quelli stampati dal decompilato;
//! - i campi da 4 byte che contengono indirizzi restano handle `u32`,
//!   convertiti a puntatore solo nella chiamata all'API; i puntatori veri
//!   mantengono la larghezza della piattaforma;
//! - `memmove` e' reso con `core::ptr::copy`, che ha la stessa semantica anche
//!   con intervalli sovrapposti, per non dichiarare il simbolo CRT omonimo;
//! - in `299080ad` il secondo `SAFEARRAYBOUND` e' `{cElements = param_2,
//!   lLbound = 0}`, come mostra il decompilato (`local_c`/`local_8`);
//! - in `299052a4` la stringa corta resta nel campo puntatore a `+0` e il
//!   buffer largo e' a `+4`, come nel decompilato.

#![allow(dead_code)]

use super::mfc::{rd32, wr32};

#[link(name = "oleaut32")]
extern "system" {
    fn VariantCopy(dest: *mut u8, source: *const u8) -> i32;
    fn VarR8FromCy(value: u64, out: *mut f64) -> i32;
    fn SafeArrayPtrOfIndex(array: *mut u8, indices: *const i32, data: *mut *mut u8) -> i32;
    fn SafeArrayCreate(vt: u16, dims: u32, bounds: *const u8) -> *mut u8;
    fn SafeArrayDestroy(array: *mut u8) -> i32;
    fn SafeArrayRedim(array: *mut u8, bounds: *mut u8) -> i32;
    fn SafeArrayAccessData(array: *mut u8, data: *mut *mut u8) -> i32;
    fn SafeArrayUnaccessData(array: *mut u8) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn ReleaseMutex(handle: *mut u8) -> i32;
    fn GetLastError() -> u32;
    fn GlobalReAlloc(handle: *mut u8, bytes: usize, flags: u32) -> *mut u8;
    fn FindResourceW(module: *mut u8, name: *const u16, kind: *const u16) -> *mut u8;
    fn LoadResource(module: *mut u8, resource: *mut u8) -> *mut u8;
    fn LockResource(resource: *mut u8) -> *mut u8;
    fn FreeResource(resource: *mut u8) -> i32;
    fn MultiByteToWideChar(
        codepage: u32,
        flags: u32,
        source: *const u8,
        length: i32,
        out: *mut u16,
        out_len: i32,
    ) -> i32;
}

#[link(name = "advapi32")]
extern "system" {
    fn CryptDecrypt(
        key: *mut u8,
        hash: *mut u8,
        final_block: i32,
        flags: u32,
        data: *mut u8,
        length: *mut u32,
    ) -> i32;
}

extern "C" {
    #[link_name = "malloc"]
    fn local_1b71_malloc(size: usize) -> *mut core::ffi::c_void;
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
// Tabella degli oggetti.
// ---------------------------------------------------------------------------

/// `msofd:29904bcf` — scrive il valore nel singleton o ne elimina le sezioni.
pub unsafe fn fn_29904bcf(param_1: u32, param_2: i32) -> u32 {
    if param_2 == 1 || param_2 == 2 {
        let singleton = super::msofd::fn_299245b1();
        wr32(singleton, 0x10, param_1);
    } else if param_2 == 0 {
        let singleton = super::msofd::fn_299245b1();
        if rd32(singleton, 8) == 0 && rd32(singleton, 0xc) == 0 {
            super::msofd_1b70::fn_29904fc1(singleton);
        }
    }
    1
}

/// `msofd:2990389e` — registra il valore nella tabella sotto mutex.
pub unsafe fn fn_2990389e(this: *mut u8, param_1: i32) -> i32 {
    let status = super::msofd_1b70::fn_29903212(this) as i32;
    if status < 0 {
        return status;
    }
    let table = rd32(this, 0x10) as usize as *mut u8;
    let index = super::msofd::fn_299039ee(table, param_1);
    let entry = table.add(index.wrapping_mul(0x10) as usize);
    let value = rd32(entry, 0x14) as i32;
    let mut result = status;
    if value == -1 || value == rd32(this, 0x18) as i32 {
        wr32(entry, 0x14, rd32(this, 0x18));
        wr32(entry, 0x1c, 1);
    } else {
        result = -0x7ff5_ebc3;
    }
    super::msofd_1b70::fn_29903234(this);
    result
}

/// `msofd:299038f1` — elimina dalla tabella tutte le voci del valore indicato.
pub unsafe fn fn_299038f1(param_1: *mut u8) -> i32 {
    if rd32(param_1, 0x18) == 0 {
        return 0;
    }
    let status = super::msofd_1b70::fn_29903212(param_1) as i32;
    if status >= 0 {
        let mut index = 0i32;
        let mut offset = 0i32;
        let mut table = rd32(param_1, 0x10) as usize as *mut u8;
        while index < rd32(table, 4) as i32 {
            if rd32(table, (offset + 0x14) as usize) == rd32(param_1, 0x18) {
                super::msofd::fn_29903a87(table, index);
            }
            table = rd32(param_1, 0x10) as usize as *mut u8;
            index += 1;
            offset += 0x10;
        }
        super::msofd_1b70::fn_29903234(param_1);
    }
    status
}

/// `msofd:29903f51` — rilascia il mutex dopo il controllo del valore corrente.
pub unsafe fn fn_29903f51(this: *mut u8, param_1: i32) -> u32 {
    let mut result = 0u32;
    if param_1 != 1 {
        let table = rd32(this, 0x10) as usize as *mut u8;
        let entry = rd32(table, 0x5c)
            .wrapping_mul(0xc)
            .wrapping_add(0x68);
        if rd32(this, 0x28) != rd32(table, entry as usize) {
            return 0x800a_142c;
        }
        super::msofd::fn_29904571(this);
    }
    if ReleaseMutex(rd32(this, 0x24) as usize as *mut u8) == 0 {
        let error = GetLastError();
        if error != 0 {
            result = (error & 0xffff) | 0x8007_0000;
        }
    }
    result
}

// ---------------------------------------------------------------------------
// SAFEARRAY.
// ---------------------------------------------------------------------------

/// `msofd:29908c15` — puntatore all'elemento con i due indici.
pub unsafe fn fn_29908c15(this: *mut u8, param_1: i32, param_2: u32) -> *mut u8 {
    let mut data: *mut u8 = core::ptr::null_mut();
    let mut indices = [0i32; 2];
    indices[0] = param_1;
    indices[1] = param_2 as i32;
    let owner = rd32(this, 0x20) as usize as *mut u8;
    let array = rd32(owner, 8) as usize as *mut u8;
    if SafeArrayPtrOfIndex(array, indices.as_ptr(), &mut data) < 0 {
        data = core::ptr::null_mut();
    }
    data
}

/// `msofd:299080ad` — distrugge o ridimensiona l'array a due dimensioni.
pub unsafe fn fn_299080ad(this: *mut u8, param_1: u32, param_2: u32) -> i32 {
    let mut bounds = [0u32; 4];
    bounds[0] = param_1;
    bounds[1] = 0;
    bounds[2] = param_2;
    bounds[3] = 0;
    if param_1 == 0 {
        SafeArrayDestroy(rd32(this, 8) as usize as *mut u8);
        let created = SafeArrayCreate(0xc, 2, bounds.as_ptr() as *const u8);
        wr32(this, 8, created as usize as u32);
        if created.is_null() {
            return -0x7ff8_fff2;
        }
        0
    } else {
        SafeArrayRedim(rd32(this, 8) as usize as *mut u8, bounds.as_mut_ptr() as *mut u8)
    }
}

/// `msofd:2990801a` — copia `param_2` byte nei dati dell'array.
pub unsafe fn fn_2990801a(this: *mut u8, param_1: *mut u8, mut param_2: u32) -> u32 {
    if !param_1.is_null() {
        let target = super::msofd_1b70::fn_29907f97(this) as usize as *mut u8;
        if target.is_null() {
            return 0x8007_000e;
        }
        if param_2 == 0xffff_ffff
            || (super::msofd::fn_29907ffd(this, 0) as i32) <= param_2 as i32
        {
            param_2 = super::msofd::fn_29907ffd(this, 0);
        }
        let mut out = target as *mut u32;
        let mut input = param_1 as *const u32;
        let mut words = param_2 >> 2;
        while words != 0 {
            out.write_unaligned(input.read_unaligned());
            out = out.add(1);
            input = input.add(1);
            words -= 1;
        }
        let mut byte_out = out as *mut u8;
        let mut byte_in = input as *const u8;
        let mut bytes = param_2 & 3;
        while bytes != 0 {
            byte_out.write(byte_in.read());
            byte_out = byte_out.add(1);
            byte_in = byte_in.add(1);
            bytes -= 1;
        }
    }
    0
}

/// `msofd:29908c4f` — cerca la coppia di valori nella tabella a due indici.
pub unsafe fn fn_29908c4f(
    this: *mut u8,
    param_1: i32,
    param_2: i32,
    param_3: u32,
    param_4: *mut i32,
) -> *mut u8 {
    param_4.write_unaligned(-1);
    if rd32(this, 0x14) != 0xffff_ffff
        && rd32(this, 0xc) != 0xffff_ffff
        && rd32(this, 0x10) != 0xffff_ffff
    {
        let mut index = 0i32;
        while index < rd32(this, 0x1c) as i32 {
            let first = fn_29908c15(this, index, rd32(this, 0xc));
            let second = fn_29908c15(this, index, rd32(this, 0x10));
            if rd32(first, 8) as i32 == param_1 && rd32(second, 8) as i32 == param_2 {
                param_4.write_unaligned(index);
                return fn_29908c15(this, index, param_3);
            }
            index += 1;
        }
    }
    core::ptr::null_mut()
}

/// `msofd:2990ad07` — copia la variante dall'array o dalla tabella.
pub unsafe fn fn_2990ad07(this: *mut u8, param_1: i32, param_2: *mut u8, param_3: *mut u8) -> i32 {
    let selected = super::msofd::fn_2990c6da(this, param_1);
    if selected == 0 {
        return VariantCopy(param_2, param_3);
    }
    let vt = rd16(param_3, 0);
    let slot = (param_1.wrapping_mul(0x38).wrapping_add(0x1c4)) as usize;
    if vt == 8 {
        let text = (param_3.add(8) as *mut *mut u8).read_unaligned();
        let offset = rd32(this, slot).wrapping_mul(4) as usize;
        if (rd32(this, param_1.wrapping_mul(0x38).wrapping_add(0x1e0) as usize) as u8) & 8 != 0
            && rd32(text.add(4), offset) == 0xffff_ffff
        {
            wr32(param_2, 8, 0);
            wr16(param_2, 0, 1);
            return 0;
        }
        wr16(param_2, 0, 3);
        wr32(param_2, 8, rd32(text.add(4), offset));
        return 0;
    }
    if vt != 0x200c {
        return 0;
    }
    let mut data: *mut u8 = core::ptr::null_mut();
    let array = (param_3.add(8) as *mut *mut u8).read_unaligned();
    let status = SafeArrayAccessData(array, &mut data);
    if status < 0 {
        return status;
    }
    let copied = VariantCopy(param_2, data.add(rd32(this, slot) as usize));
    let unaccess = SafeArrayUnaccessData(array);
    if copied < 0 {
        return copied;
    }
    unaccess
}

// ---------------------------------------------------------------------------
// CY / double.
// ---------------------------------------------------------------------------

/// `msofd:29906986` — moltiplica due `CY` e restituisce 12 byte.
pub unsafe fn fn_29906986(this: *mut u8, param_1: *mut u32, param_2: *mut u8) -> *mut u32 {
    if rd32(this, 8) == 0 {
        if rd32(param_2, 8) == 0 {
            let mut left = 0.0f64;
            let mut right = 0.0f64;
            if VarR8FromCy((this as *const u64).read_unaligned(), &mut left) < 0 {
                param_1.write_unaligned(0);
                param_1.add(1).write_unaligned(0);
                param_1.add(2).write_unaligned(1);
                return param_1;
            }
            if VarR8FromCy((param_2 as *const u64).read_unaligned(), &mut right) < 0 {
                param_1.write_unaligned(0);
                param_1.add(1).write_unaligned(0);
                param_1.add(2).write_unaligned(1);
                return param_1;
            }
            let mut buffer = [0u8; 16];
            let value = super::msofd::fn_299063fb(buffer.as_mut_ptr(), right * left);
            param_1.write_unaligned(rd32(value, 0));
            param_1.add(1).write_unaligned(rd32(value, 4));
            param_1.add(2).write_unaligned(rd32(value, 8));
            return param_1;
        }
        param_1.write_unaligned(rd32(param_2, 0));
        param_1.add(1).write_unaligned(rd32(param_2, 4));
        param_1.add(2).write_unaligned(rd32(param_2, 8));
        return param_1;
    }
    param_1.write_unaligned(rd32(this, 0));
    param_1.add(1).write_unaligned(rd32(this, 4));
    param_1.add(2).write_unaligned(rd32(this, 8));
    param_1
}

/// `msofd:29906c17` — moltiplica due `CY` e copia il risultato nell'oggetto.
pub unsafe fn fn_29906c17(this: *mut u8, param_1: *mut u8) -> *mut u8 {
    if rd32(this, 8) == 0 && rd32(param_1, 8) == 0 {
        let mut buffer = [0u32; 4];
        let value = fn_29906986(this, buffer.as_mut_ptr(), param_1);
        super::msofd::fn_29906468(this, value as *const u8);
        return this;
    }
    if rd32(this, 8) == 0 {
        return param_1;
    }
    this
}

// ---------------------------------------------------------------------------
// Blocchi HGLOBAL e risorse.
// ---------------------------------------------------------------------------

/// `msofd:29901b57` — rimuove l'ultimo elemento del blocco HGLOBAL.
pub unsafe fn fn_29901b57(this: *mut u8, param_1: *mut u8) -> u32 {
    let count = rd32(this, 8) as i32;
    if count != 0 {
        if rd32(this, 0xc) == 0 {
            super::msofd_1b68::fn_299027d4(this);
        }
        let stride = rd32(this, 4);
        let source = (rd32(this, 0xc) as usize as *mut u8)
            .add(stride.wrapping_mul((count - 1) as u32) as usize);
        if source != param_1 {
            let mut words = stride >> 2;
            let mut out = param_1 as *mut u32;
            let mut input = source as *const u32;
            while words != 0 {
                out.write_unaligned(input.read_unaligned());
                out = out.add(1);
                input = input.add(1);
                words -= 1;
            }
            let mut byte_out = out as *mut u8;
            let mut byte_in = input as *const u8;
            let mut bytes = stride & 3;
            while bytes != 0 {
                byte_out.write(byte_in.read());
                byte_out = byte_out.add(1);
                byte_in = byte_in.add(1);
                bytes -= 1;
            }
        }
        super::msofd_1b68::fn_29902b81(this);
        wr32(this, 8, (count - 1) as u32);
        if count == 1 {
            super::msofd_1b68::fn_29901abe(this);
        } else {
            let handle = GlobalReAlloc(
                rd32(this, 0) as usize as *mut u8,
                (rd32(this, 4) as i32 * (count - 1)) as u32 as usize,
                0x42,
            );
            if !handle.is_null() {
                wr32(this, 0, handle as usize as u32);
            }
        }
    }
    0
}

/// `msofd:2981bb7e` — carica la risorsa `RT_STRING` nel blocco.
pub unsafe fn fn_2981bb7e(this: *mut u8, param_1: u32) -> u32 {
    let singleton = super::msofd::fn_299245b1();
    let module = rd32(singleton, 0x14) as usize as *mut u8;
    let resource = FindResourceW(
        module,
        (param_1 & 0xffff) as usize as *const u16,
        0xa_usize as *const u16,
    );
    wr32(this, 4, resource as usize as u32);
    if !resource.is_null() {
        let loaded = LoadResource(module, resource);
        wr32(this, 8, loaded as usize as u32);
        if !loaded.is_null() {
            let locked = LockResource(loaded);
            wr32(this, 0xc, locked as usize as u32);
            if !locked.is_null() {
                wr32(this, 0x10, locked as usize as u32);
                wr32(this, 0, param_1);
                return 1;
            }
        }
    }
    if rd32(this, 8) != 0 {
        FreeResource(rd32(this, 8) as usize as *mut u8);
        wr32(this, 8, 0);
    }
    wr32(this, 4, 0);
    0
}

// ---------------------------------------------------------------------------
// Stringhe e crittografia.
// ---------------------------------------------------------------------------

/// `msofd:299052a4` — memorizza la stringa ANSI, larga o come identificatore.
pub unsafe fn fn_299052a4(this: *mut u8, param_1: *const u8, param_2: i32) {
    wr32(this, 0x414, 0);
    if (param_1 as usize as u32) >> 0x10 == 0 {
        (this as *mut *mut u8).write_unaligned(param_1 as *mut u8);
        return;
    }
    let mut length = MultiByteToWideChar(0, 0, param_1, param_2, this.add(4) as *mut u16, 0x207);
    wr32(this, 0x414, length as u32);
    if length < 1 {
        length = MultiByteToWideChar(0, 0, param_1, param_2, core::ptr::null_mut(), 0);
        let wide = local_1b71_malloc(((length + 1) as usize).wrapping_mul(2)) as *mut u16;
        (this as *mut *mut u16).write_unaligned(wide);
        if !wide.is_null() {
            length = MultiByteToWideChar(0, 0, param_1, param_2, wide, length + 1);
            wr32(this, 0x414, length as u32);
            wide.add(length as usize).write_unaligned(0);
            if wide.add((length as usize).wrapping_sub(1)).read_unaligned() != 0 {
                return;
            }
            wr32(this, 0x414, (length - 1) as u32);
            return;
        }
        wr16(this, 4, 0);
    } else {
        wr16(this, (length as usize).wrapping_mul(2).wrapping_add(4), 0);
        if rd16(
            this,
            (rd32(this, 0x414) as usize)
                .wrapping_mul(2)
                .wrapping_add(2),
        ) == 0
        {
            wr32(this, 0x414, rd32(this, 0x414).wrapping_sub(1));
        }
    }
    (this as *mut *mut u8).write_unaligned(this.add(4));
}

/// `msofd:29900d13` — prepara il blocco, decifra e restituisce i byte.
pub unsafe fn fn_29900d13(
    this: *mut u8,
    param_1: *mut u8,
    param_2: u32,
    param_3: *mut *mut u8,
    param_4: *mut u32,
    param_5: i32,
) -> u32 {
    if param_2 == 0 || param_1.is_null() {
        return 0;
    }
    let original = param_2;
    let mut size = param_2;
    if rd32(this, 0x10) == 0x6602 {
        size = size.wrapping_sub(size & 7).wrapping_add(8);
    }
    if size.wrapping_add(2) >= 0x401 {
        return 0x800a_1408;
    }
    let buffer = this.add(0x278);
    let mut result = super::msofd::fn_29900a31(this, size as i32);
    if (result as i32) < 0 {
        return result;
    }
    result = super::msofd::fn_29900a62(this, param_1, original);
    if (result as i32) < 0 {
        return result;
    }
    if param_5 == 3 {
        super::msofd::fn_2990279d(buffer, original);
        size = original;
    } else {
        let mut length = size;
        if CryptDecrypt(
            rd32(this, 0xc) as usize as *mut u8,
            core::ptr::null_mut(),
            1,
            0,
            buffer,
            &mut length,
        ) == 0
        {
            return GetLastError();
        }
        size = length;
    }
    param_3.write_unaligned(buffer);
    param_4.write_unaligned(size);
    result
}

// ---------------------------------------------------------------------------
// Reset dei record.
// ---------------------------------------------------------------------------

/// `msofd:29908ebf` — azzera i contatori e libera le varianti dei record.
pub unsafe fn fn_29908ebf(param_1: *mut u8) {
    wr32(param_1, 4, 0);
    wr32(param_1, 8, 0);
    if (rd32(param_1, 0xc) as i32) > 0 {
        let mut index = 0i32;
        let mut offset = 0i32;
        while index < rd32(param_1, 0xc) as i32 {
            super::msofd_1b70::fn_2990c584(
                (rd32(param_1, 0x14) as usize as *mut u8).add(offset as usize),
            );
            index += 1;
            offset = offset.wrapping_add(0x20);
        }
    }
    wr32(param_1, 0x10, 0);
    if rd32(param_1, 0x2c) != 0xffff_ffff
        && rd32(param_1, 0x24) != 0xffff_ffff
        && rd32(param_1, 0x28) != 0xffff_ffff
    {
        wr32(param_1, 0x20, 0xffff_ffff);
        wr32(param_1, 0x34, 0);
        wr32(param_1, 0x18, 0);
        wr32(param_1, 0x1c, 0);
    }
}

/// `msofd:2980ade0` — azzera o libera i record a `0x40` byte.
pub unsafe fn fn_2980ade0(this: *mut u8, param_1: i32) {
    let count = super::msofd::fn_29810081(
        rd32(this, 0x84) as usize as *mut u8,
        rd32(this, 0x7c),
    ) as usize as *mut u8;
    if (rd32(count, 0x1c) as i32) > 0 {
        let mut index = 0i32;
        let mut offset = 0i32;
        while index < rd32(count, 0x1c) as i32 {
            let entry = (rd32(this, 0xcc) as usize as *mut u8).add(offset as usize);
            if param_1 == 0 {
                super::msofd::fn_29908f59(entry, 0);
            } else {
                fn_29908ebf(entry);
            }
            index += 1;
            offset += 0x40;
        }
    }
}
