//! Traduzioni 1:1 generate da `tools/translate_batch.py`.
//!
//! Famiglia `array_grow`: ridimensionamento di buffer a passo fisso, con
//! inizializzatore e distruttore opzionali. `29904b1f` e' l'allocatore con
//! hook usato da tutte le funzioni della famiglia. Il modulo raccoglie le
//! varianti dei lotti 1B-65 e 1B-66.
//!
//! Rigenerare con:
//! `python tools/translate_batch.py emit-array --module msofd --out src/translated/msofd_array.rs`

#![allow(dead_code)]

use super::mfc::{rd32, wr32};

#[allow(non_upper_case_globals)]
static DAT_29948b48_1B65: [u8; 4] = [0; 4];

unsafe fn local_init_29856d09(ptr: *mut u8, count: u32) {
    super::msofd::fn_29856d09(ptr as *mut u32, count);
}

unsafe fn local_init_298df7c8(ptr: *mut u8, count: u32) {
    super::msofd::fn_298df7c8(ptr, count as i32);
}

unsafe fn local_init_298faf1d(ptr: *mut u8, count: u32) {
    super::msofd::fn_298faf1d(ptr as *mut u32, count as i32);
}

unsafe fn local_init_298faf64(ptr: *mut u8, count: u32) {
    super::msofd::fn_298faf64(ptr, count as i32);
}

unsafe fn local_init_29902f53(ptr: *mut u8, count: u32) {
    super::msofd::fn_29902f53(ptr as *mut u32, count);
}

unsafe fn local_destroy_29902c5b(ptr: *mut u8, count: u32) {
    super::msofd::fn_29902c5b(ptr as usize as u32, count as i32);
}

unsafe fn local_array_init(
    init: Option<unsafe fn(*mut u8, u32)>,
    ptr: *mut u8,
    count: u32,
    elem: usize,
) {
    if count == 0 {
        return;
    }
    if let Some(function) = init {
        function(ptr, count);
    } else {
        core::ptr::write_bytes(ptr, 0, count as usize * elem);
    }
}

unsafe fn local_array_destroy_vtable(ptr: *mut u8, count: u32, elem: usize) {
    for index in 0..count {
        let item = ptr.add(index as usize * elem);
        let vtable = *(item as *const *const usize);
        let destroy: unsafe extern "system" fn(*mut u8, u32) -> u32 =
            core::mem::transmute(*vtable);
        destroy(item, 0);
    }
}

unsafe fn local_array_resize(
    this: *mut u8,
    count: u32,
    hint: i32,
    elem: usize,
    init: Option<unsafe fn(*mut u8, u32)>,
    destroy: Option<unsafe fn(*mut u8, u32)>,
    destroy_vtable: bool,
) {
    if hint != -1 {
        wr32(this, 0xc, hint as u32);
    }
    let used = rd32(this, 4);
    let capacity = rd32(this, 8);
    let old = rd32(this, 0) as usize as *mut u8;
    if count == 0 {
        if !old.is_null() {
            if destroy_vtable {
                local_array_destroy_vtable(old, used, elem);
            } else if let Some(function) = destroy {
                function(old, used);
            }
            super::msofd::fn_29904b62(old);
            wr32(this, 0, 0);
        }
        wr32(this, 8, 0);
        wr32(this, 4, 0);
        return;
    }
    if old.is_null() {
        let fresh = fn_29904b1f((count as usize).wrapping_mul(elem)) as usize as *mut u8;
        wr32(this, 0, fresh as usize as u32);
        if !fresh.is_null() {
            local_array_init(init, fresh, count, elem);
            wr32(this, 8, count);
        }
        wr32(this, 4, count);
        return;
    }
    if capacity < count {
        let step = if hint == 0 {
            let candidate = (used as i32) / 8;
            if candidate < 4 {
                4
            } else if candidate > 0x400 {
                0x400
            } else {
                candidate
            }
        } else {
            hint
        };
        let mut next = step.wrapping_add(capacity as i32);
        if next < count as i32 {
            next = count as i32;
        }
        let fresh = fn_29904b1f((next as usize).wrapping_mul(elem)) as usize as *mut u8;
        if !fresh.is_null() {
            core::ptr::copy_nonoverlapping(old, fresh, used as usize * elem);
            local_array_init(init, fresh.add(used as usize * elem), count - used, elem);
            super::msofd::fn_29904b62(old);
            wr32(this, 0, fresh as usize as u32);
            wr32(this, 4, count);
            wr32(this, 8, next as u32);
        }
        return;
    }
    if used < count {
        local_array_init(init, old.add(used as usize * elem), count - used, elem);
    } else if count < used {
        if destroy_vtable {
            local_array_destroy_vtable(old.add(count as usize * elem), used - count, elem);
        } else if let Some(function) = destroy {
            function(old.add(count as usize * elem), used - count);
        }
    }
    wr32(this, 4, count);
}

unsafe fn local_array_reset(this: *mut u8, count: u32, hint: i32, elem: usize, set_capacity: bool) {
    let old = rd32(this, 0) as usize as *mut u8;
    if !old.is_null() {
        super::msofd::fn_29904b62(old);
        wr32(this, 0, 0);
    }
    if hint != 0 {
        let fresh = fn_29904b1f((count as usize).wrapping_mul(elem)) as usize as *mut u8;
        wr32(this, 0, fresh as usize as u32);
        if !fresh.is_null() {
            core::ptr::write_bytes(fresh, 0, count as usize * elem);
            if set_capacity {
                wr32(this, 8, count);
            }
        }
    }
    wr32(this, 4, count);
}

unsafe fn local_array_compact(this: *mut u8, elem: usize) {
    let used = rd32(this, 4);
    if used == rd32(this, 8) {
        return;
    }
    let old = rd32(this, 0) as usize as *mut u8;
    let fresh = if used == 0 {
        core::ptr::null_mut()
    } else {
        fn_29904b1f((used as usize).wrapping_mul(elem)) as usize as *mut u8
    };
    if !fresh.is_null() && !old.is_null() {
        core::ptr::copy_nonoverlapping(old, fresh, used as usize * elem);
    }
    super::msofd::fn_29904b62(old);
    wr32(this, 0, fresh as usize as u32);
    wr32(this, 8, used);
}

/// `msofd:29904b1f` — alloca con fallback sull'hook globale.
pub unsafe fn fn_29904b1f(param_1: usize) -> u32 {
    let base = DAT_29948b48_1B65.as_ptr() as usize;
    let mut hook = base;
    loop {
        let allocated = super::msofd::fn_29904b56(param_1);
        if allocated != 0 {
            return allocated;
        }
        if hook == base {
            let slot = super::msofd::fn_299245b1();
            hook = (slot as *const u32).read_unaligned() as usize;
        }
        if hook == 0 {
            return 0;
        }
        let handler: unsafe extern "system" fn(usize) -> u32 = core::mem::transmute(hook);
        if handler(param_1) == 0 {
            return 0;
        }
    }
}
// @@WRAPPERS@@
