//! Traduzioni 1:1 da `msofd.dll`, lotto 1B-67.
//!
//! Solo corpi deducibili dal decompilato e con dipendenze gia' tradotte.
//! Le varianti `array_grow` restano in `msofd_array`; qui sono raccolti i
//! wrapper, gli inserimenti hash, gli inizializzatori decimali e il dispatcher
//! `29864cd6`. Nessun contenuto di tabella PE viene inventato.

#![allow(dead_code)]

use super::mfc::{rd32, wr32};

const QWORD_29949370_1B67: u64 = 0x4146_925e_0000_0000;

unsafe fn local_1b67_qword(this: *mut u8, offset: usize, value: u64) {
    (this.add(offset) as *mut u64).write_unaligned(value);
}

unsafe fn local_1b67_append(
    this: *mut u8,
    value: u32,
    resize: unsafe fn(*mut u8, u32, u32),
) -> i32 {
    let index = rd32(this, 4) as i32;
    resize(this, index.wrapping_add(1) as u32, 0xffff_ffff);
    (rd32(this, 0) as *mut u32)
        .add(index as usize)
        .write_unaligned(value);
    index
}

unsafe fn local_1b67_hash_insert(
    this: *mut u8,
    key: u32,
    reset: unsafe fn(*mut u8, u32, i32),
    allocate: unsafe fn(*mut u8) -> *mut u8,
    extra: usize,
) -> *mut u32 {
    let width = rd32(this, 4);
    let bucket = if width == 0 {
        0
    } else {
        (key >> 4) % width
    };
    let mut table = rd32(this, 0) as *mut u32;
    if table.is_null() {
        reset(this, rd32(this, 4), 1);
        table = rd32(this, 0) as *mut u32;
    } else {
        let mut entry = table.add(bucket as usize).read_unaligned() as *mut u32;
        while !entry.is_null() {
            if entry.add(2).read_unaligned() == key {
                return entry.add(extra);
            }
            entry = entry.read_unaligned() as *mut u32;
        }
    }
    let entry = allocate(this) as *mut u32;
    entry.add(1).write_unaligned(bucket);
    entry.add(2).write_unaligned(key);
    let head = table.add(bucket as usize);
    entry.write_unaligned(head.read_unaligned());
    head.write_unaligned(entry as usize as u32);
    entry.add(extra)
}

unsafe fn local_1b67_dispatch(function: usize, current: &mut *mut u8) -> i32 {
    let function: unsafe fn(*mut u8, *mut *mut u8) -> i32 = core::mem::transmute(function);
    let input = *current;
    function(input, current as *mut *mut u8)
}

/// `msofd:2980df13` — accoda al vettore a `+0xa4`.
pub unsafe fn fn_2980df13(this: *mut u8, param_1: u32) {
    super::msofd_1b66::fn_2981410b(this.add(0xa4), param_1);
}

/// `msofd:2980ff9a` — inserisce la chiave nella hash a `+0x18` e scrive il valore.
pub unsafe fn fn_2980ff9a(this: *mut u8, param_1: u32, param_2: u32) {
    let slot = super::msofd_1b66::fn_29814a31(this, param_1);
    slot.write_unaligned(param_2);
}

/// `msofd:29813ae9` — accoda usando il resize a `29814bd2`.
pub unsafe fn fn_29813ae9(this: *mut u8, param_1: u32) -> i32 {
    local_1b67_append(this, param_1, super::msofd_array::fn_29814bd2)
}

/// `msofd:298146b2` — accoda usando il resize a `29814557`.
pub unsafe fn fn_298146b2(this: *mut u8, param_1: u32) -> i32 {
    local_1b67_append(this, param_1, super::msofd_array::fn_29814557)
}

/// `msofd:2981485d` — accoda usando il resize a `29814e81`.
pub unsafe fn fn_2981485d(this: *mut u8, param_1: u32) -> i32 {
    local_1b67_append(this, param_1, super::msofd_array::fn_29814e81)
}

/// `msofd:29842778` — accoda il valore puntato usando il resize a `29817cc4`.
pub unsafe fn fn_29842778(this: *mut u8, param_1: *mut u32) -> i32 {
    let value = param_1.read_unaligned();
    local_1b67_append(this, value, super::msofd_array::fn_29817cc4)
}

/// `msofd:29902ba3` — accoda usando il resize a `29902d1f`.
pub unsafe fn fn_29902ba3(this: *mut u8, param_1: u32) -> i32 {
    local_1b67_append(this, param_1, super::msofd_array::fn_29902d1f)
}

/// `msofd:29814ab4` — inserimento hash con reset `29814414` e blocco `29814d8a`.
pub unsafe fn fn_29814ab4(this: *mut u8, param_1: u32) -> *mut u32 {
    local_1b67_hash_insert(
        this,
        param_1,
        super::msofd_array::fn_29814414,
        super::msofd::fn_29814d8a,
        3,
    )
}

/// `msofd:29814b37` — inserimento hash con reset `29814ddf` e blocco `29814e2c`.
pub unsafe fn fn_29814b37(this: *mut u8, param_1: u32) -> *mut u32 {
    local_1b67_hash_insert(
        this,
        param_1,
        super::msofd_array::fn_29814ddf,
        super::msofd::fn_29814e2c,
        3,
    )
}

/// `msofd:29902bf1` — inserimento hash con reset `29902c7d` e blocco `29902cca`.
pub unsafe fn fn_29902bf1(this: *mut u8, param_1: u32) -> *mut u32 {
    local_1b67_hash_insert(
        this,
        param_1,
        super::msofd_array::fn_29902c7d,
        super::msofd::fn_29902cca,
        3,
    )
}

/// `msofd:298df82e` — inserimento hash a blocchi da `0x30`, con chiave puntata.
pub unsafe fn fn_298df82e(this: *mut u8, param_1: *mut u32) -> *mut u32 {
    let key = param_1.read_unaligned();
    local_1b67_hash_insert(
        this,
        key,
        super::msofd_array::fn_298df934,
        super::msofd::fn_298df981,
        4,
    )
}

/// `msofd:29922cc9` — inserimento hash di un double, con blocco da `0x20`.
pub unsafe fn fn_29922cc9(this: *mut u8, param_1: *mut f64) -> *mut u32 {
    let key = param_1.read_unaligned();
    let mut bucket = 0u32;
    let found = super::msofd::fn_29922d64(this, param_1, &mut bucket) as *mut u32;
    if !found.is_null() {
        return found.add(4);
    }
    if rd32(this, 0) == 0 {
        super::msofd_array::fn_29922e72(this, rd32(this, 4), 1);
    }
    let entry = super::msofd::fn_29922ebf(this) as *mut u32;
    entry.add(1).write_unaligned(bucket);
    (entry.add(2) as *mut f64).write_unaligned(key);
    let table = rd32(this, 0) as *mut u32;
    let head = table.add(bucket as usize);
    entry.write_unaligned(head.read_unaligned());
    head.write_unaligned(entry as usize as u32);
    entry.add(4)
}

/// `msofd:2980de67` — accoda al vettore a `+0x94`.
pub unsafe fn fn_2980de67(this: *mut u8, param_1: u32) {
    super::msofd_1b67::fn_298146b2(this.add(0x94), param_1);
}

/// `msofd:2980ffac` — inserisce nella hash a `+0x18` e scrive il valore.
pub unsafe fn fn_2980ffac(this: *mut u8, param_1: u32, param_2: u32) {
    let slot = super::msofd_1b67::fn_29814ab4(this.add(0x18), param_1);
    slot.write_unaligned(param_2);
}

/// `msofd:2980ffc1` — inserisce solo per chiave diversa da zero.
pub unsafe fn fn_2980ffc1(this: *mut u8, param_1: u32, param_2: u32) {
    if param_1 != 0 {
        let slot = super::msofd_1b67::fn_29814b37(this.add(0x30), param_1);
        slot.write_unaligned(param_2);
    }
}

/// `msofd:29812c2f` — accoda al vettore annidato e incrementa il contatore.
pub unsafe fn fn_29812c2f(this: *mut u8, param_1: u32) {
    super::msofd_1b67::fn_2980de67(rd32(this, 0xc) as *mut u8, param_1);
    let counter = rd32(this, 0xa4).wrapping_add(1);
    wr32(this, 0xa4, counter);
}

/// `msofd:29812c88` — sceglie il vettore annidato o quello a `+0xa8`.
pub unsafe fn fn_29812c88(this: *mut u8, param_1: u32) {
    if rd32(this, 4) == 0 {
        super::msofd_1b67::fn_2980df13(rd32(this, 0xc) as *mut u8, param_1);
    } else {
        super::msofd_1b66::fn_2981410b(this.add(0xa8), param_1);
    }
}

/// `msofd:29815e9a` — cambia l'elemento selezionato e aggiorna i due indici.
pub unsafe fn fn_29815e9a(this: *mut u8, mut param_1: u32) {
    let current = rd32(this, 0x10);
    if current == param_1 {
        return;
    }
    let mut old = current;
    let remove_old = if old == 0xffff_ffff {
        if rd32(this, 4) == 0 {
            old = rd32(this, 0);
            true
        } else {
            false
        }
    } else {
        true
    };
    if remove_old {
        let object = super::msofd::fn_29810081(rd32(this, 0xc) as *mut u8, old) as *mut u8;
        if !object.is_null() {
            super::msofd::fn_29812caa(object, this as usize as i32);
        }
    }
    wr32(this, 0x10, param_1);
    if param_1 == 0xffff_ffff {
        if rd32(this, 4) != 0 {
            return;
        }
        param_1 = rd32(this, 0);
    }
    let object = super::msofd::fn_29810081(rd32(this, 0xc) as *mut u8, param_1) as *mut u8;
    if !object.is_null() {
        super::msofd_1b67::fn_29812c88(object, this as usize as u32);
    }
}

/// `msofd:29901d84` — legge i campi e accoda le stringhe non vuote.
pub unsafe fn fn_29901d84(param_1: *mut u8, param_2: *mut u8) -> u32 {
    let mut local = [0u8; 0x104];
    super::msofd::fn_2981bd03(param_1);
    local[0] = 0;
    let mut status = super::msofd::fn_2981bd17(param_1);
    while status != -0xd05 {
        if status == -0x8ae {
            let text = super::msofd::fn_2981bd29(param_1, local.as_mut_ptr(), 0x81);
            super::msofd_1b67::fn_29902ba3(param_2, text as usize as u32);
            super::msofd::fn_2981bd17(param_1);
        }
        super::msofd::fn_2981bd29(param_1, local.as_mut_ptr(), 0x81);
        super::msofd::fn_2981bd17(param_1);
        super::msofd::fn_2981bd17(param_1);
        super::msofd::fn_2981bd20(param_1 as usize as u32);
        super::msofd::fn_2981bd20(param_1 as usize as u32);
        super::msofd::fn_2981bd17(param_1);
        status = super::msofd::fn_2981bd17(param_1);
    }
    super::msofd::fn_2981bd03(param_1);
    rd32(param_2, 4)
}

/// `msofd:299122c5` — inizializza i campi decimali e i blocchi a `+0x170..0x5e8`.
pub unsafe fn fn_299122c5(this: *mut u8) {
    wr32(this, 0xd4, 0);
    local_1b67_qword(this, 0xe8, QWORD_29949370_1B67);
    local_1b67_qword(this, 0xe0, QWORD_29949370_1B67);
    wr32(this, 0xfc, 0xffff_ffff);
    wr32(this, 0xf8, 0xffff_ffff);
    local_1b67_qword(this, 0xd8, QWORD_29949370_1B67);
    wr32(this, 0x100, 0xffff_ffff);
    wr32(this, 0xf4, 0);
    wr32(this, 0xf0, 0);
    wr32(this, 0x108, 0);
    wr32(this, 0x110, 0);
    wr32(this, 0x10c, 0);
    wr32(this, 0x120, 0);
    wr32(this, 0x11c, 0);
    wr32(this, 0x118, 0);
    wr32(this, 0x114, 0);

    let value = super::msofd::fn_29906517(this.add(0x3a0), 0.0);
    super::msofd::fn_29906468(this.add(0x300), value);

    local_1b67_qword(this, 0x138, 0);
    local_1b67_qword(this, 0x130, 0);
    local_1b67_qword(this, 0x128, 0);
    local_1b67_qword(this, 0x150, 0);
    local_1b67_qword(this, 0x148, 0);
    local_1b67_qword(this, 0x140, 0);
    local_1b67_qword(this, 0x168, 0);
    local_1b67_qword(this, 0x160, 0);
    local_1b67_qword(this, 0x158, 0);

    let value = super::msofd::fn_29906517(this.add(0x190), 0.0);
    super::msofd::fn_29906468(this.add(0x180), value);
    super::msofd::fn_29906468(this.add(0x170), this.add(0x180));
    let value = super::msofd::fn_29906517(this.add(0x1c0), 0.0);
    super::msofd::fn_29906468(this.add(0x1b0), value);
    super::msofd::fn_29906468(this.add(0x1a0), this.add(0x1b0));
    let value = super::msofd::fn_29906517(this.add(0x1f0), 0.0);
    super::msofd::fn_29906468(this.add(0x1e0), value);
    super::msofd::fn_29906468(this.add(0x1d0), this.add(0x1e0));
    let value = super::msofd::fn_29906517(this.add(0x220), 0.0);
    super::msofd::fn_29906468(this.add(0x210), value);
    super::msofd::fn_29906468(this.add(0x200), this.add(0x210));
    let value = super::msofd::fn_29906517(this.add(0x250), 0.0);
    super::msofd::fn_29906468(this.add(0x240), value);
    super::msofd::fn_29906468(this.add(0x230), this.add(0x240));
    let value = super::msofd::fn_29906517(this.add(0x280), 0.0);
    super::msofd::fn_29906468(this.add(0x270), value);
    super::msofd::fn_29906468(this.add(0x260), this.add(0x270));
    super::msofd::fn_29906517(this.add(0x2f0), 0.0);

    let value = super::msofd::fn_29906517(this.add(0x330), 0.0);
    super::msofd::fn_29906468(this.add(0x320), value);
    super::msofd::fn_29906468(this.add(0x310), this.add(0x320));
    let value = super::msofd::fn_29906517(this.add(0x3d0), 0.0);
    super::msofd::fn_29906468(this.add(0x3c0), value);
    super::msofd::fn_29906468(this.add(0x3b0), this.add(0x3c0));
    let value = super::msofd::fn_29906517(this.add(0x460), 0.0);
    super::msofd::fn_29906468(this.add(0x450), value);
    super::msofd::fn_29906468(this.add(0x440), this.add(0x450));
    let value = super::msofd::fn_29906517(this.add(0x490), 0.0);
    super::msofd::fn_29906468(this.add(0x480), value);
    super::msofd::fn_29906468(this.add(0x470), this.add(0x480));
    super::msofd::fn_29906517(this.add(0x4a0), 0.0);

    let value = super::msofd::fn_29906517(this.add(0x4d0), 0.0);
    super::msofd::fn_29906468(this.add(0x4c0), value);
    super::msofd::fn_29906468(this.add(0x4b0), this.add(0x4c0));
    super::msofd::fn_29906517(this.add(0x4e0), 0.0);
    let value = super::msofd::fn_29906517(this.add(0x510), 0.0);
    super::msofd::fn_29906468(this.add(0x500), value);
    super::msofd::fn_29906468(this.add(0x4f0), this.add(0x500));
    let value = super::msofd::fn_29906517(this.add(0x540), 0.0);
    super::msofd::fn_29906468(this.add(0x530), value);
    super::msofd::fn_29906468(this.add(0x520), this.add(0x530));
    let value = super::msofd::fn_29906517(this.add(0x570), 0.0);
    super::msofd::fn_29906468(this.add(0x560), value);
    super::msofd::fn_29906468(this.add(0x550), this.add(0x560));
    let value = super::msofd::fn_29906517(this.add(0x5a0), 0.0);
    super::msofd::fn_29906468(this.add(0x590), value);
    super::msofd::fn_29906468(this.add(0x580), this.add(0x590));
    let value = super::msofd::fn_29906517(this.add(0x5d0), 0.0);
    super::msofd::fn_29906468(this.add(0x5c0), value);
    super::msofd::fn_29906468(this.add(0x5b0), this.add(0x5c0));

    local_1b67_qword(this, 0x5e0, 0);
    wr32(this, 0x104, 0);
    local_1b67_qword(this, 0x5e8, QWORD_29949370_1B67);
}

/// `msofd:29912862` — inizializza e imposta i campi decimali della prima variante.
pub unsafe fn fn_29912862(
    this: *mut u8,
    param_2: u32,
    param_3: u32,
    param_4: u32,
    param_5: u64,
    param_6: u32,
    param_7: u64,
    param_8: u64,
    param_9: u32,
) -> u32 {
    super::msofd_1b67::fn_299122c5(this);
    wr32(this, 0x110, 0);
    wr32(this, 0x10c, param_2);
    local_1b67_qword(this, 0xe0, param_5);
    wr32(this, 0xf8, param_4);
    local_1b67_qword(this, 0xd8, param_7);
    wr32(this, 0xfc, param_3);
    local_1b67_qword(this, 0xe8, param_8);
    wr32(this, 0x108, param_6);
    wr32(this, 0x100, param_9);
    0
}

/// `msofd:299128c3` — inizializza e imposta i campi decimali della seconda variante.
pub unsafe fn fn_299128c3(
    this: *mut u8,
    param_2: u32,
    param_3: u32,
    param_4: u32,
    param_5: u64,
    param_6: u32,
    param_7: u64,
    param_8: u64,
    param_9: u32,
) -> u32 {
    super::msofd_1b67::fn_299122c5(this);
    wr32(this, 0x110, 0);
    wr32(this, 0x10c, param_2);
    local_1b67_qword(this, 0xe0, param_5);
    wr32(this, 0xf0, param_4);
    local_1b67_qword(this, 0xd8, param_7);
    wr32(this, 0xf4, param_3);
    local_1b67_qword(this, 0xe8, param_8);
    wr32(this, 0x108, param_6);
    wr32(this, 0x100, param_9);
    0
}

/// `msofd:29864cd6` — dispatcher su `param_1` verso i parser dei tipi.
pub unsafe fn fn_29864cd6(
    param_1: i32,
    param_2: *mut u8,
    param_3: *mut i32,
    param_4: *mut u32,
) {
    *param_3 = 0;
    if !param_4.is_null() {
        *param_4 = 0xffff_ffff;
    }
    let mut current = param_2;
    let result = match param_1 {
        -0xfdb => local_1b67_dispatch(super::msofd_auto::fn_298b3aca as *const () as usize, &mut current),
        -0xfd9 => local_1b67_dispatch(super::msofd::fn_2986ce9e as *const () as usize, &mut current),
        -0xfd7 => local_1b67_dispatch(super::msofd_auto::fn_298c2861 as *const () as usize, &mut current),
        -0xfd6 => local_1b67_dispatch(super::msofd_auto::fn_298c647c as *const () as usize, &mut current),
        -0xfd5 => local_1b67_dispatch(super::msofd::fn_2989d73e as *const () as usize, &mut current),
        -0xfd4 => local_1b67_dispatch(super::msofd::fn_2982d4fa as *const () as usize, &mut current),
        -0xfd3 => local_1b67_dispatch(super::msofd_auto::fn_298beb49 as *const () as usize, &mut current),
        -0xfd2 => local_1b67_dispatch(super::msofd::fn_29877787 as *const () as usize, &mut current),
        -0xfd1 => local_1b67_dispatch(super::msofd_auto::fn_298f1e85 as *const () as usize, &mut current),
        -0xfcf => local_1b67_dispatch(super::msofd::fn_29885dbd as *const () as usize, &mut current),
        -0xfce => local_1b67_dispatch(super::msofd::fn_29898cd9 as *const () as usize, &mut current),
        -0xfcd => local_1b67_dispatch(super::msofd::fn_298349a4 as *const () as usize, &mut current),
        -0xfcc => local_1b67_dispatch(super::msofd::fn_2983119d as *const () as usize, &mut current),
        -0xfc9 => local_1b67_dispatch(super::msofd_auto::fn_298f641b as *const () as usize, &mut current),
        -0xfc4 => local_1b67_dispatch(super::msofd_auto::fn_298c9f19 as *const () as usize, &mut current),
        -0xfc3 => local_1b67_dispatch(super::msofd_auto::fn_298bb21f as *const () as usize, &mut current),
        -0xfc2 => local_1b67_dispatch(super::msofd_auto::fn_298b73f4 as *const () as usize, &mut current),
        -0xfbf => local_1b67_dispatch(super::msofd::fn_298943ba as *const () as usize, &mut current),
        -0xfbc => local_1b67_dispatch(super::msofd_auto::fn_298af50b as *const () as usize, &mut current),
        -0xfbb => local_1b67_dispatch(super::msofd_auto::fn_298a9883 as *const () as usize, &mut current),
        -0xfba => local_1b67_dispatch(super::msofd::fn_298a547d as *const () as usize, &mut current),
        -0xfb9 => local_1b67_dispatch(super::msofd::fn_298a11ef as *const () as usize, &mut current),
        -0xfb8 => local_1b67_dispatch(super::msofd::fn_2988cf13 as *const () as usize, &mut current),
        -0xfb7 => local_1b67_dispatch(super::msofd::fn_298895f4 as *const () as usize, &mut current),
        -0xfb6 => local_1b67_dispatch(super::msofd::fn_298821a6 as *const () as usize, &mut current),
        -0xfb5 => local_1b67_dispatch(super::msofd::fn_2987de3b as *const () as usize, &mut current),
        -0xfb4 => local_1b67_dispatch(super::msofd::fn_29879694 as *const () as usize, &mut current),
        -0xfb3 => local_1b67_dispatch(super::msofd::fn_2987193f as *const () as usize, &mut current),
        -0xfb1 => local_1b67_dispatch(super::msofd::fn_29860728 as *const () as usize, &mut current),
        -0xfb0 => local_1b67_dispatch(super::msofd::fn_2985c86b as *const () as usize, &mut current),
        -0xfaf => local_1b67_dispatch(super::msofd::fn_2985aa4e as *const () as usize, &mut current),
        -0xfae => local_1b67_dispatch(super::msofd::fn_29857ba1 as *const () as usize, &mut current),
        -0xfac => local_1b67_dispatch(super::msofd::fn_2984e2b5 as *const () as usize, &mut current),
        -0xfaa => local_1b67_dispatch(super::msofd::fn_298482a8 as *const () as usize, &mut current),
        -0xfa8 => local_1b67_dispatch(super::msofd::fn_29843854 as *const () as usize, &mut current),
        -0xfa5 => local_1b67_dispatch(super::msofd::fn_2983c73f as *const () as usize, &mut current),
        -0xfa2 => local_1b67_dispatch(super::msofd::fn_29829ad6 as *const () as usize, &mut current),
        -0xfa1 => local_1b67_dispatch(super::msofd::fn_298274d9 as *const () as usize, &mut current),
        -4000 => local_1b67_dispatch(super::msofd::fn_2981e79f as *const () as usize, &mut current),
        _ if param_1 < 1 => return,
        _ => local_1b67_dispatch(super::msofd::fn_2985278c as *const () as usize, &mut current),
    };
    *param_3 = current as usize as i32;
    if !param_4.is_null() && result >= 0 {
        *param_4 = rd32(*param_3 as usize as *mut u8, 0x6c);
    }
}
