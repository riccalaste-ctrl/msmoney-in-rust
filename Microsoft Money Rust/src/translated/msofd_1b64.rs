//! Traduzioni 1:1 da `msofd.dll`, lotto 1B-64.
//!
//! Solo corpi deducibili dal decompilato e con dipendenze già tradotte.
//! Le funzioni che richiedono tabelle PE non presenti nel corpus restano
//! fuori e sono elencate nel piano con il motivo esatto; qui non si inventano
//! contenuti di tabelle o vtable.

#![allow(dead_code)]

use super::mfc::{rd32, wr32};

/// `msofd:298e71cf` — azzera il campo `+0xe8` e rimuove il riferimento.
pub unsafe fn fn_298e71cf(this: *mut u8, param_1: *mut u8) -> u32 {
    super::msofd::fn_298cac90(param_1, 0);
    super::msofd::fn_298e4685(this.add(0x35c), param_1 as usize as u32);
    0
}

/// `msofd:29855705` — valida il puntatore e delega il QueryInterface.
pub unsafe fn fn_29855705(_param_1: u32, param_2: *mut u32) -> u32 {
    if param_2.is_null() {
        0x8000_4003
    } else {
        let mut interface: *mut u8 = core::ptr::null_mut();
        super::msofd::fn_29863e63(param_2 as *mut *const usize, &mut interface);
        0
    }
}

/// `msofd:29802975` — normalizza il flag di stato in una word `0/0xffff`.
pub unsafe fn fn_29802975(this: *mut u8, param_1: *mut u16) -> u32 {
    let mut result = 0;
    if rd32(this, 0x90) == 1 || rd32(this, 0x90) == 2 {
        result = super::msofd::fn_298076ac(this, param_1);
    } else {
        let value = super::msofd::fn_298082b8(this);
        let different = rd32(this, 0x8c) != value;
        *param_1 = (different as u16).wrapping_sub(1);
    }
    *param_1 = 0u16.wrapping_sub((*param_1 != 0) as u16);
    result
}

/// `msofd:298e6840` — svuota le due liste di puntatori a `+0x330` e `+0x340`.
pub unsafe fn fn_298e6840(this: *mut u8) {
    let count = rd32(this, 0x334) as i32;
    for index in 0..count {
        let slot = (rd32(this, 0x330) as *mut u8).add(index as usize * 0x10);
        let value = (slot as *mut u32).read_unaligned() as *mut u8;
        if !value.is_null() {
            fn_298e71cf(this, value);
            (slot as *mut u32).write_unaligned(0);
        }
    }
    let count = rd32(this, 0x344) as i32;
    for index in 0..count {
        let base = rd32(this, 0x340) as *mut u8;
        let slot = base.add(index as usize * 0x10);
        let value = (slot as *mut u32).read_unaligned() as *mut u8;
        if !value.is_null() {
            fn_298e71cf(this, value);
            (slot as *mut u32).write_unaligned(0);
        }
    }
}

/// `msofd:29814968` — cerca la chiave nella tabella hash o la inserisce.
pub unsafe fn fn_29814968(this: *mut u8, param_1: u32) -> *mut u32 {
    let width = rd32(this, 4);
    let bucket = if width == 0 {
        0
    } else {
        (param_1 >> 4) % width
    };
    let mut table = rd32(this, 0) as *mut u32;
    let mut entry = core::ptr::null_mut::<u32>();
    if !table.is_null() {
        entry = table.add(bucket as usize).read_unaligned() as *mut u32;
        while !entry.is_null() {
            if entry.add(2).read_unaligned() == param_1 {
                break;
            }
            entry = entry.read_unaligned() as *mut u32;
        }
    }
    if table.is_null() {
        super::msofd_array::fn_29813fab(this, width, 1);
        table = rd32(this, 0) as *mut u32;
    }
    if entry.is_null() {
        if table.is_null() {
            return core::ptr::null_mut();
        }
        entry = super::msofd::fn_29814ce0(this) as *mut u32;
        entry.add(1).write_unaligned(bucket);
        entry.add(2).write_unaligned(param_1);
        let head = table.add(bucket as usize);
        entry.write_unaligned(head.read_unaligned());
        head.write_unaligned(entry as usize as u32);
    }
    entry.add(3)
}

/// `msofd:29906cee` — costruisce un decimale da due interi con segno.
pub unsafe fn fn_29906cee(this: *mut u8, param_1: u32, param_2: u32) {
    let mut left = [0u32; 3];
    let mut right = [0u32; 3];
    let mut temporary = [0u32; 3];

    let sign = (param_1 as i32) >> 31;
    left[0] = (param_1 ^ sign as u32).wrapping_sub(sign as u32);
    super::msofd::fn_2990673f(
        left.as_ptr() as *const u8,
        temporary.as_mut_ptr(),
        10000,
    );
    super::msofd::fn_29906468(
        left.as_mut_ptr() as *mut u8,
        temporary.as_ptr() as *const u8,
    );
    if (param_1 as i32) < 0 {
        super::msofd::fn_299066f5(
            left.as_ptr() as *const u8,
            temporary.as_mut_ptr() as *mut i32,
        );
        super::msofd::fn_29906468(
            left.as_mut_ptr() as *mut u8,
            temporary.as_ptr() as *const u8,
        );
    }

    let sign = (param_2 as i32) >> 31;
    right[0] = (param_2 ^ sign as u32).wrapping_sub(sign as u32);
    if (param_2 as i32) < 0 {
        super::msofd::fn_299066f5(
            right.as_ptr() as *const u8,
            temporary.as_mut_ptr() as *mut i32,
        );
        super::msofd::fn_29906468(
            right.as_mut_ptr() as *mut u8,
            temporary.as_ptr() as *const u8,
        );
    }

    let result = super::msofd::fn_299065de(
        left.as_ptr() as *const u8,
        temporary.as_mut_ptr(),
        right.as_ptr() as *const u8,
    );
    super::msofd::fn_29906468(this, result as *const u8);
}

/// `msofd:299063e1` — inizializza il decimale e azzera il campo `+8`.
pub unsafe fn fn_299063e1(this: *mut u8, param_1: u32, param_2: u32) -> *mut u8 {
    fn_29906cee(this, param_1, param_2);
    wr32(this, 8, 0);
    this
}
