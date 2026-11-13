//! Traduzioni 1:1 da `msofd.dll`, lotto 1B-66.
//!
//! Solo corpi deducibili dal decompilato e con dipendenze già tradotte.
//! Le varianti della famiglia `array_grow` sono generate in `msofd_array`;
//! qui restano i corpi unici. Le funzioni che richiedono tabelle PE o IID non
//! presenti nel corpus restano fuori e sono elencate nel piano.

#![allow(dead_code)]

use super::mfc::rd32;

unsafe fn local_1b66_vcall1(this: *mut u8, index: i32) -> *mut u8 {
    let object = rd32(this, 0x2d8) as *mut u8;
    let vtable = *(object as *const *const usize);
    let method: unsafe extern "system" fn(*mut u8, i32) -> *mut u8 =
        core::mem::transmute(*vtable.add(1));
    method(object, index)
}

/// `msofd:298fa072` — azzera il primo campo e svuota l'array a `+8`.
pub unsafe fn fn_298fa072(param_1: *mut u32) {
    super::msofd_array::fn_298fa925(param_1.add(2) as *mut u8, 0, -1);
    param_1.write_unaligned(0);
}

/// `msofd:2981410b` — accoda il valore e restituisce l'indice occupato.
pub unsafe fn fn_2981410b(this: *mut u8, param_1: u32) -> i32 {
    let index = rd32(this, 4) as i32;
    super::msofd_array::fn_29813ffd(this, index.wrapping_add(1) as u32, 0xffff_ffff);
    let base = rd32(this, 0) as *mut u32;
    base.add(index as usize).write_unaligned(param_1);
    index
}

/// `msofd:29814a31` — cerca la chiave nella tabella hash o la inserisce,
/// usando la lista libera a blocchi da `0x10` byte.
pub unsafe fn fn_29814a31(this: *mut u8, param_1: u32) -> *mut u32 {
    let width = rd32(this, 4);
    let bucket = if width == 0 {
        0
    } else {
        (param_1 >> 4) % width
    };
    let mut table = rd32(this, 0) as *mut u32;
    if table.is_null() {
        super::msofd_array::fn_29814295(this, rd32(this, 4), 1);
        table = rd32(this, 0) as *mut u32;
    } else {
        let mut entry = table.add(bucket as usize).read_unaligned() as *mut u32;
        while !entry.is_null() {
            if entry.add(2).read_unaligned() == param_1 {
                return entry.add(3);
            }
            entry = entry.read_unaligned() as *mut u32;
        }
    }
    let entry = super::msofd::fn_29814d35(this) as *mut u32;
    entry.add(1).write_unaligned(bucket);
    entry.add(2).write_unaligned(param_1);
    let head = table.add(bucket as usize);
    entry.write_unaligned(head.read_unaligned());
    head.write_unaligned(entry as usize as u32);
    entry.add(3)
}

/// `msofd:2980571b` — propaga un decimale lungo l'intervallo richiesto,
/// partendo dall'elemento precedente quando il tipo è `1` o `3`.
pub unsafe fn fn_2980571b(
    this: *mut u8,
    param_1: i32,
    mut param_2: i32,
    param_3: *mut i32,
    mut param_4: i32,
) {
    let mut local_24 = [0u32; 4];
    let mut local_14 = [0u32; 3];
    if param_2 == param_4 {
        return;
    }
    if param_1 == 3 || param_1 == 1 {
        let source = if param_2 == 0 {
            super::msofd_1b64::fn_299063e1(local_24.as_mut_ptr() as *mut u8, 0, 0) as *const u8
        } else {
            local_1b66_vcall1(this, param_2 - 1).add(0x218) as *const u8
        };
        super::msofd::fn_29906468(local_14.as_mut_ptr() as *mut u8, source);
        let result = super::msofd::fn_299065de(
            local_14.as_ptr() as *const u8,
            local_24.as_mut_ptr(),
            param_3 as *const u8,
        );
        let target = local_1b66_vcall1(this, param_2).add(0x218);
        super::msofd::fn_29906468(target, result as *const u8);
        param_2 = param_2.wrapping_add(1);
    }
    let count = super::msofd::fn_298082b8(this) as i32;
    if count < param_4 {
        param_4 = super::msofd::fn_298082b8(this) as i32;
    }
    super::msofd_1b64::fn_299063e1(local_24.as_mut_ptr() as *mut u8, 0, 0);
    let zero = local_24.as_ptr() as *const u32;
    let other = param_3 as *const u32;
    let different = other.read_unaligned() != zero.read_unaligned()
        || other.add(1).read_unaligned() != zero.add(1).read_unaligned()
        || other.add(2).read_unaligned() != zero.add(2).read_unaligned();
    if different {
        while param_2 < param_4 {
            let object = local_1b66_vcall1(this, param_2).add(0x218);
            let result = super::msofd::fn_299065de(
                param_3 as *const u8,
                local_24.as_mut_ptr(),
                object as *const u8,
            );
            let target = local_1b66_vcall1(this, param_2).add(0x218);
            super::msofd::fn_29906468(target, result as *const u8);
            param_2 = param_2.wrapping_add(1);
        }
    }
}
