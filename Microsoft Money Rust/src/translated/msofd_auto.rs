//! Traduzioni 1:1 generate da `tools/translate_batch.py`.
//!
//! Famiglia `com_qi`: wrapper COM che interrogano lo slot 0 della vtable
//! con l'IID indicato, applicano lo scostamento del decompilato
//! (byte = delta int * 4), rilasciano con lo slot 2 e, dove previsto,
//! controllano la dword a `+0x5c`. I marker IID sono statici: il contenuto
//! dei GUID non e' nel corpus e non viene inventato.
//!
//! Rigenerare con:
//! `python tools/translate_batch.py emit-com --module msofd --out src/translated/msofd_auto.rs`

#![allow(dead_code)]

use super::mfc::rd32;

#[allow(non_upper_case_globals)]
static DAT_29940420: [u8; 16] = [0; 16];
#[allow(non_upper_case_globals)]
static DAT_29940430: [u8; 16] = [0; 16];
#[allow(non_upper_case_globals)]
static DAT_29940480: [u8; 16] = [0; 16];
#[allow(non_upper_case_globals)]
static DAT_299404a0: [u8; 16] = [0; 16];
#[allow(non_upper_case_globals)]
static DAT_299404c0: [u8; 16] = [0; 16];
#[allow(non_upper_case_globals)]
static DAT_299404d0: [u8; 16] = [0; 16];
#[allow(non_upper_case_globals)]
static DAT_299404e0: [u8; 16] = [0; 16];
#[allow(non_upper_case_globals)]
static DAT_29940520: [u8; 16] = [0; 16];
#[allow(non_upper_case_globals)]
static DAT_29940680: [u8; 16] = [0; 16];
#[allow(non_upper_case_globals)]
static DAT_29940760: [u8; 16] = [0; 16];
#[allow(non_upper_case_globals)]
static DAT_299407e0: [u8; 16] = [0; 16];
#[allow(non_upper_case_globals)]
static DAT_29940860: [u8; 16] = [0; 16];
#[allow(non_upper_case_globals)]
static DAT_29940870: [u8; 16] = [0; 16];
#[allow(non_upper_case_globals)]
static DAT_299408e0: [u8; 16] = [0; 16];
#[allow(non_upper_case_globals)]
static DAT_29940ab0: [u8; 16] = [0; 16];
#[allow(non_upper_case_globals)]
static DAT_29940ac0: [u8; 16] = [0; 16];
#[allow(non_upper_case_globals)]
static DAT_29940ae0: [u8; 16] = [0; 16];
#[allow(non_upper_case_globals)]
static DAT_29940af0: [u8; 16] = [0; 16];
#[allow(non_upper_case_globals)]
static DAT_29940b70: [u8; 16] = [0; 16];
#[allow(non_upper_case_globals)]
static DAT_29940b80: [u8; 16] = [0; 16];
#[allow(non_upper_case_globals)]
static DAT_29940bd0: [u8; 16] = [0; 16];
#[allow(non_upper_case_globals)]
static DAT_29940be0: [u8; 16] = [0; 16];
#[allow(non_upper_case_globals)]
static DAT_29940c00: [u8; 16] = [0; 16];
#[allow(non_upper_case_globals)]
static DAT_29940c10: [u8; 16] = [0; 16];

/// `msofd:298a9883` — wrapper COM, IID `DAT_299408e0`, base `-0x35` int.
pub unsafe fn fn_298a9883(param_1: *mut u8, param_2: *mut i32) -> i32 {
    let mut local: *mut u8 = core::ptr::null_mut();
    *param_2 = 0;
    let vtable = *(param_1 as *const *const usize);
    let query: unsafe extern "system" fn(*mut u8, *const u8, *mut *mut u8) -> i32 =
        core::mem::transmute(*vtable);
    let result = query(param_1, DAT_299408e0.as_ptr(), &mut local);
    if result >= 0 {
        let adjusted = local.wrapping_sub(0xd4);
        *param_2 = adjusted as usize as i32;
        let vtable = *(local as *const *const usize);
        let release: unsafe extern "system" fn(*mut u8) -> u32 =
            core::mem::transmute(*vtable.add(2));
        release(local);
        if rd32(adjusted, 0x5c) != 0 {
            return -0x7ff5_ec5b;
        }
    }
    result
}

/// `msofd:298acba2` — wrapper COM, IID `DAT_29940680`, base `-0x35` int.
pub unsafe fn fn_298acba2(param_1: *mut u8, param_2: *mut i32) -> i32 {
    let mut local: *mut u8 = core::ptr::null_mut();
    *param_2 = 0;
    let vtable = *(param_1 as *const *const usize);
    let query: unsafe extern "system" fn(*mut u8, *const u8, *mut *mut u8) -> i32 =
        core::mem::transmute(*vtable);
    let result = query(param_1, DAT_29940680.as_ptr(), &mut local);
    if result >= 0 {
        let adjusted = local.wrapping_sub(0xd4);
        *param_2 = adjusted as usize as i32;
        let vtable = *(local as *const *const usize);
        let release: unsafe extern "system" fn(*mut u8) -> u32 =
            core::mem::transmute(*vtable.add(2));
        release(local);
        if rd32(adjusted, 0x5c) != 0 {
            return -0x7ff5_ec5b;
        }
    }
    result
}

/// `msofd:298af50b` — wrapper COM, IID `DAT_29940520`, base `-0x36` int.
pub unsafe fn fn_298af50b(param_1: *mut u8, param_2: *mut i32) -> i32 {
    let mut local: *mut u8 = core::ptr::null_mut();
    *param_2 = 0;
    let vtable = *(param_1 as *const *const usize);
    let query: unsafe extern "system" fn(*mut u8, *const u8, *mut *mut u8) -> i32 =
        core::mem::transmute(*vtable);
    let result = query(param_1, DAT_29940520.as_ptr(), &mut local);
    if result >= 0 {
        let adjusted = local.wrapping_sub(0xd8);
        *param_2 = adjusted as usize as i32;
        let vtable = *(local as *const *const usize);
        let release: unsafe extern "system" fn(*mut u8) -> u32 =
            core::mem::transmute(*vtable.add(2));
        release(local);
        if rd32(adjusted, 0x5c) != 0 {
            return -0x7ff5_ec5b;
        }
    }
    result
}

/// `msofd:298b119d` — wrapper COM, IID `DAT_29940760`, base `-0xb8` int.
pub unsafe fn fn_298b119d(param_1: *mut u8, param_2: *mut i32) -> i32 {
    let mut local: *mut u8 = core::ptr::null_mut();
    *param_2 = 0;
    let vtable = *(param_1 as *const *const usize);
    let query: unsafe extern "system" fn(*mut u8, *const u8, *mut *mut u8) -> i32 =
        core::mem::transmute(*vtable);
    let result = query(param_1, DAT_29940760.as_ptr(), &mut local);
    if result >= 0 {
        let adjusted = local.wrapping_sub(0x2e0);
        *param_2 = adjusted as usize as i32;
        let vtable = *(local as *const *const usize);
        let release: unsafe extern "system" fn(*mut u8) -> u32 =
            core::mem::transmute(*vtable.add(2));
        release(local);
    }
    result
}

/// `msofd:298b3aca` — wrapper COM, IID `DAT_29940c00`, base `-0x35` int.
pub unsafe fn fn_298b3aca(param_1: *mut u8, param_2: *mut i32) -> i32 {
    let mut local: *mut u8 = core::ptr::null_mut();
    *param_2 = 0;
    let vtable = *(param_1 as *const *const usize);
    let query: unsafe extern "system" fn(*mut u8, *const u8, *mut *mut u8) -> i32 =
        core::mem::transmute(*vtable);
    let result = query(param_1, DAT_29940c00.as_ptr(), &mut local);
    if result >= 0 {
        let adjusted = local.wrapping_sub(0xd4);
        *param_2 = adjusted as usize as i32;
        let vtable = *(local as *const *const usize);
        let release: unsafe extern "system" fn(*mut u8) -> u32 =
            core::mem::transmute(*vtable.add(2));
        release(local);
        if rd32(adjusted, 0x5c) != 0 {
            return -0x7ff5_ec5b;
        }
    }
    result
}

/// `msofd:298b4c9e` — wrapper COM, IID `DAT_29940c10`, base `-0xb8` int.
pub unsafe fn fn_298b4c9e(param_1: *mut u8, param_2: *mut i32) -> i32 {
    let mut local: *mut u8 = core::ptr::null_mut();
    *param_2 = 0;
    let vtable = *(param_1 as *const *const usize);
    let query: unsafe extern "system" fn(*mut u8, *const u8, *mut *mut u8) -> i32 =
        core::mem::transmute(*vtable);
    let result = query(param_1, DAT_29940c10.as_ptr(), &mut local);
    if result >= 0 {
        let adjusted = local.wrapping_sub(0x2e0);
        *param_2 = adjusted as usize as i32;
        let vtable = *(local as *const *const usize);
        let release: unsafe extern "system" fn(*mut u8) -> u32 =
            core::mem::transmute(*vtable.add(2));
        release(local);
    }
    result
}

/// `msofd:298b73f4` — wrapper COM, IID `DAT_29940860`, base `-0x35` int.
pub unsafe fn fn_298b73f4(param_1: *mut u8, param_2: *mut i32) -> i32 {
    let mut local: *mut u8 = core::ptr::null_mut();
    *param_2 = 0;
    let vtable = *(param_1 as *const *const usize);
    let query: unsafe extern "system" fn(*mut u8, *const u8, *mut *mut u8) -> i32 =
        core::mem::transmute(*vtable);
    let result = query(param_1, DAT_29940860.as_ptr(), &mut local);
    if result >= 0 {
        let adjusted = local.wrapping_sub(0xd4);
        *param_2 = adjusted as usize as i32;
        let vtable = *(local as *const *const usize);
        let release: unsafe extern "system" fn(*mut u8) -> u32 =
            core::mem::transmute(*vtable.add(2));
        release(local);
        if rd32(adjusted, 0x5c) != 0 {
            return -0x7ff5_ec5b;
        }
    }
    result
}

/// `msofd:298b89de` — wrapper COM, IID `DAT_29940870`, base `-0xb8` int.
pub unsafe fn fn_298b89de(param_1: *mut u8, param_2: *mut i32) -> i32 {
    let mut local: *mut u8 = core::ptr::null_mut();
    *param_2 = 0;
    let vtable = *(param_1 as *const *const usize);
    let query: unsafe extern "system" fn(*mut u8, *const u8, *mut *mut u8) -> i32 =
        core::mem::transmute(*vtable);
    let result = query(param_1, DAT_29940870.as_ptr(), &mut local);
    if result >= 0 {
        let adjusted = local.wrapping_sub(0x2e0);
        *param_2 = adjusted as usize as i32;
        let vtable = *(local as *const *const usize);
        let release: unsafe extern "system" fn(*mut u8) -> u32 =
            core::mem::transmute(*vtable.add(2));
        release(local);
    }
    result
}

/// `msofd:298bb21f` — wrapper COM, IID `DAT_299407e0`, base `-0x35` int.
pub unsafe fn fn_298bb21f(param_1: *mut u8, param_2: *mut i32) -> i32 {
    let mut local: *mut u8 = core::ptr::null_mut();
    *param_2 = 0;
    let vtable = *(param_1 as *const *const usize);
    let query: unsafe extern "system" fn(*mut u8, *const u8, *mut *mut u8) -> i32 =
        core::mem::transmute(*vtable);
    let result = query(param_1, DAT_299407e0.as_ptr(), &mut local);
    if result >= 0 {
        let adjusted = local.wrapping_sub(0xd4);
        *param_2 = adjusted as usize as i32;
        let vtable = *(local as *const *const usize);
        let release: unsafe extern "system" fn(*mut u8) -> u32 =
            core::mem::transmute(*vtable.add(2));
        release(local);
        if rd32(adjusted, 0x5c) != 0 {
            return -0x7ff5_ec5b;
        }
    }
    result
}

/// `msofd:298bc3f3` — wrapper COM, IID `DAT_299404a0`, base `-0xb8` int.
pub unsafe fn fn_298bc3f3(param_1: *mut u8, param_2: *mut i32) -> i32 {
    let mut local: *mut u8 = core::ptr::null_mut();
    *param_2 = 0;
    let vtable = *(param_1 as *const *const usize);
    let query: unsafe extern "system" fn(*mut u8, *const u8, *mut *mut u8) -> i32 =
        core::mem::transmute(*vtable);
    let result = query(param_1, DAT_299404a0.as_ptr(), &mut local);
    if result >= 0 {
        let adjusted = local.wrapping_sub(0x2e0);
        *param_2 = adjusted as usize as i32;
        let vtable = *(local as *const *const usize);
        let release: unsafe extern "system" fn(*mut u8) -> u32 =
            core::mem::transmute(*vtable.add(2));
        release(local);
    }
    result
}

/// `msofd:298beb49` — wrapper COM, IID `DAT_29940ae0`, base `-0x35` int.
pub unsafe fn fn_298beb49(param_1: *mut u8, param_2: *mut i32) -> i32 {
    let mut local: *mut u8 = core::ptr::null_mut();
    *param_2 = 0;
    let vtable = *(param_1 as *const *const usize);
    let query: unsafe extern "system" fn(*mut u8, *const u8, *mut *mut u8) -> i32 =
        core::mem::transmute(*vtable);
    let result = query(param_1, DAT_29940ae0.as_ptr(), &mut local);
    if result >= 0 {
        let adjusted = local.wrapping_sub(0xd4);
        *param_2 = adjusted as usize as i32;
        let vtable = *(local as *const *const usize);
        let release: unsafe extern "system" fn(*mut u8) -> u32 =
            core::mem::transmute(*vtable.add(2));
        release(local);
        if rd32(adjusted, 0x5c) != 0 {
            return -0x7ff5_ec5b;
        }
    }
    result
}

/// `msofd:298bfbeb` — wrapper COM, IID `DAT_29940af0`, base `-0xb8` int.
pub unsafe fn fn_298bfbeb(param_1: *mut u8, param_2: *mut i32) -> i32 {
    let mut local: *mut u8 = core::ptr::null_mut();
    *param_2 = 0;
    let vtable = *(param_1 as *const *const usize);
    let query: unsafe extern "system" fn(*mut u8, *const u8, *mut *mut u8) -> i32 =
        core::mem::transmute(*vtable);
    let result = query(param_1, DAT_29940af0.as_ptr(), &mut local);
    if result >= 0 {
        let adjusted = local.wrapping_sub(0x2e0);
        *param_2 = adjusted as usize as i32;
        let vtable = *(local as *const *const usize);
        let release: unsafe extern "system" fn(*mut u8) -> u32 =
            core::mem::transmute(*vtable.add(2));
        release(local);
    }
    result
}

/// `msofd:298c2861` — wrapper COM, IID `DAT_29940bd0`, base `-0x35` int.
pub unsafe fn fn_298c2861(param_1: *mut u8, param_2: *mut i32) -> i32 {
    let mut local: *mut u8 = core::ptr::null_mut();
    *param_2 = 0;
    let vtable = *(param_1 as *const *const usize);
    let query: unsafe extern "system" fn(*mut u8, *const u8, *mut *mut u8) -> i32 =
        core::mem::transmute(*vtable);
    let result = query(param_1, DAT_29940bd0.as_ptr(), &mut local);
    if result >= 0 {
        let adjusted = local.wrapping_sub(0xd4);
        *param_2 = adjusted as usize as i32;
        let vtable = *(local as *const *const usize);
        let release: unsafe extern "system" fn(*mut u8) -> u32 =
            core::mem::transmute(*vtable.add(2));
        release(local);
        if rd32(adjusted, 0x5c) != 0 {
            return -0x7ff5_ec5b;
        }
    }
    result
}

/// `msofd:298c3941` — wrapper COM, IID `DAT_29940be0`, base `-0xb8` int.
pub unsafe fn fn_298c3941(param_1: *mut u8, param_2: *mut i32) -> i32 {
    let mut local: *mut u8 = core::ptr::null_mut();
    *param_2 = 0;
    let vtable = *(param_1 as *const *const usize);
    let query: unsafe extern "system" fn(*mut u8, *const u8, *mut *mut u8) -> i32 =
        core::mem::transmute(*vtable);
    let result = query(param_1, DAT_29940be0.as_ptr(), &mut local);
    if result >= 0 {
        let adjusted = local.wrapping_sub(0x2e0);
        *param_2 = adjusted as usize as i32;
        let vtable = *(local as *const *const usize);
        let release: unsafe extern "system" fn(*mut u8) -> u32 =
            core::mem::transmute(*vtable.add(2));
        release(local);
    }
    result
}

/// `msofd:298c647c` — wrapper COM, IID `DAT_29940b70`, base `-0x35` int.
pub unsafe fn fn_298c647c(param_1: *mut u8, param_2: *mut i32) -> i32 {
    let mut local: *mut u8 = core::ptr::null_mut();
    *param_2 = 0;
    let vtable = *(param_1 as *const *const usize);
    let query: unsafe extern "system" fn(*mut u8, *const u8, *mut *mut u8) -> i32 =
        core::mem::transmute(*vtable);
    let result = query(param_1, DAT_29940b70.as_ptr(), &mut local);
    if result >= 0 {
        let adjusted = local.wrapping_sub(0xd4);
        *param_2 = adjusted as usize as i32;
        let vtable = *(local as *const *const usize);
        let release: unsafe extern "system" fn(*mut u8) -> u32 =
            core::mem::transmute(*vtable.add(2));
        release(local);
        if rd32(adjusted, 0x5c) != 0 {
            return -0x7ff5_ec5b;
        }
    }
    result
}

/// `msofd:298c7669` — wrapper COM, IID `DAT_29940b80`, base `-0xb8` int.
pub unsafe fn fn_298c7669(param_1: *mut u8, param_2: *mut i32) -> i32 {
    let mut local: *mut u8 = core::ptr::null_mut();
    *param_2 = 0;
    let vtable = *(param_1 as *const *const usize);
    let query: unsafe extern "system" fn(*mut u8, *const u8, *mut *mut u8) -> i32 =
        core::mem::transmute(*vtable);
    let result = query(param_1, DAT_29940b80.as_ptr(), &mut local);
    if result >= 0 {
        let adjusted = local.wrapping_sub(0x2e0);
        *param_2 = adjusted as usize as i32;
        let vtable = *(local as *const *const usize);
        let release: unsafe extern "system" fn(*mut u8) -> u32 =
            core::mem::transmute(*vtable.add(2));
        release(local);
    }
    result
}

/// `msofd:298c9f19` — wrapper COM, IID `DAT_299404c0`, base `-0x66` int.
pub unsafe fn fn_298c9f19(param_1: *mut u8, param_2: *mut i32) -> i32 {
    let mut local: *mut u8 = core::ptr::null_mut();
    *param_2 = 0;
    let vtable = *(param_1 as *const *const usize);
    let query: unsafe extern "system" fn(*mut u8, *const u8, *mut *mut u8) -> i32 =
        core::mem::transmute(*vtable);
    let result = query(param_1, DAT_299404c0.as_ptr(), &mut local);
    if result >= 0 {
        let adjusted = local.wrapping_sub(0x198);
        *param_2 = adjusted as usize as i32;
        let vtable = *(local as *const *const usize);
        let release: unsafe extern "system" fn(*mut u8) -> u32 =
            core::mem::transmute(*vtable.add(2));
        release(local);
        if rd32(adjusted, 0x5c) != 0 {
            return -0x7ff5_ec5b;
        }
    }
    result
}

/// `msofd:298d2332` — wrapper COM, IID `DAT_299404d0`, base `-0xcb` int.
pub unsafe fn fn_298d2332(param_1: *mut u8, param_2: *mut i32) -> i32 {
    let mut local: *mut u8 = core::ptr::null_mut();
    *param_2 = 0;
    let vtable = *(param_1 as *const *const usize);
    let query: unsafe extern "system" fn(*mut u8, *const u8, *mut *mut u8) -> i32 =
        core::mem::transmute(*vtable);
    let result = query(param_1, DAT_299404d0.as_ptr(), &mut local);
    if result >= 0 {
        let adjusted = local.wrapping_sub(0x32c);
        *param_2 = adjusted as usize as i32;
        let vtable = *(local as *const *const usize);
        let release: unsafe extern "system" fn(*mut u8) -> u32 =
            core::mem::transmute(*vtable.add(2));
        release(local);
    }
    result
}

/// `msofd:298d5cff` — wrapper COM, IID `DAT_299404e0`, base `-0xda` int.
pub unsafe fn fn_298d5cff(param_1: *mut u8, param_2: *mut i32) -> i32 {
    let mut local: *mut u8 = core::ptr::null_mut();
    *param_2 = 0;
    let vtable = *(param_1 as *const *const usize);
    let query: unsafe extern "system" fn(*mut u8, *const u8, *mut *mut u8) -> i32 =
        core::mem::transmute(*vtable);
    let result = query(param_1, DAT_299404e0.as_ptr(), &mut local);
    if result >= 0 {
        let adjusted = local.wrapping_sub(0x368);
        *param_2 = adjusted as usize as i32;
        let vtable = *(local as *const *const usize);
        let release: unsafe extern "system" fn(*mut u8) -> u32 =
            core::mem::transmute(*vtable.add(2));
        release(local);
    }
    result
}

/// `msofd:298f1e85` — wrapper COM, IID `DAT_29940ab0`, base `-0x35` int.
pub unsafe fn fn_298f1e85(param_1: *mut u8, param_2: *mut i32) -> i32 {
    let mut local: *mut u8 = core::ptr::null_mut();
    *param_2 = 0;
    let vtable = *(param_1 as *const *const usize);
    let query: unsafe extern "system" fn(*mut u8, *const u8, *mut *mut u8) -> i32 =
        core::mem::transmute(*vtable);
    let result = query(param_1, DAT_29940ab0.as_ptr(), &mut local);
    if result >= 0 {
        let adjusted = local.wrapping_sub(0xd4);
        *param_2 = adjusted as usize as i32;
        let vtable = *(local as *const *const usize);
        let release: unsafe extern "system" fn(*mut u8) -> u32 =
            core::mem::transmute(*vtable.add(2));
        release(local);
        if rd32(adjusted, 0x5c) != 0 {
            return -0x7ff5_ec5b;
        }
    }
    result
}

/// `msofd:298f371a` — wrapper COM, IID `DAT_29940ac0`, base `-0xb8` int.
pub unsafe fn fn_298f371a(param_1: *mut u8, param_2: *mut i32) -> i32 {
    let mut local: *mut u8 = core::ptr::null_mut();
    *param_2 = 0;
    let vtable = *(param_1 as *const *const usize);
    let query: unsafe extern "system" fn(*mut u8, *const u8, *mut *mut u8) -> i32 =
        core::mem::transmute(*vtable);
    let result = query(param_1, DAT_29940ac0.as_ptr(), &mut local);
    if result >= 0 {
        let adjusted = local.wrapping_sub(0x2e0);
        *param_2 = adjusted as usize as i32;
        let vtable = *(local as *const *const usize);
        let release: unsafe extern "system" fn(*mut u8) -> u32 =
            core::mem::transmute(*vtable.add(2));
        release(local);
    }
    result
}

/// `msofd:298f641b` — wrapper COM, IID `DAT_29940420`, base `-0x58` int.
pub unsafe fn fn_298f641b(param_1: *mut u8, param_2: *mut i32) -> i32 {
    let mut local: *mut u8 = core::ptr::null_mut();
    *param_2 = 0;
    let vtable = *(param_1 as *const *const usize);
    let query: unsafe extern "system" fn(*mut u8, *const u8, *mut *mut u8) -> i32 =
        core::mem::transmute(*vtable);
    let result = query(param_1, DAT_29940420.as_ptr(), &mut local);
    if result >= 0 {
        let adjusted = local.wrapping_sub(0x160);
        *param_2 = adjusted as usize as i32;
        let vtable = *(local as *const *const usize);
        let release: unsafe extern "system" fn(*mut u8) -> u32 =
            core::mem::transmute(*vtable.add(2));
        release(local);
        if rd32(adjusted, 0x5c) != 0 {
            return -0x7ff5_ec5b;
        }
    }
    result
}

/// `msofd:298f84e9` — wrapper COM, IID `DAT_29940430`, base `-0xb8` int.
pub unsafe fn fn_298f84e9(param_1: *mut u8, param_2: *mut i32) -> i32 {
    let mut local: *mut u8 = core::ptr::null_mut();
    *param_2 = 0;
    let vtable = *(param_1 as *const *const usize);
    let query: unsafe extern "system" fn(*mut u8, *const u8, *mut *mut u8) -> i32 =
        core::mem::transmute(*vtable);
    let result = query(param_1, DAT_29940430.as_ptr(), &mut local);
    if result >= 0 {
        let adjusted = local.wrapping_sub(0x2e0);
        *param_2 = adjusted as usize as i32;
        let vtable = *(local as *const *const usize);
        let release: unsafe extern "system" fn(*mut u8) -> u32 =
            core::mem::transmute(*vtable.add(2));
        release(local);
    }
    result
}

/// `msofd:29912699` — wrapper COM, IID `DAT_29940480`, base `-0x17c` int.
pub unsafe fn fn_29912699(param_1: *mut u8, param_2: *mut i32) -> i32 {
    let mut local: *mut u8 = core::ptr::null_mut();
    *param_2 = 0;
    let vtable = *(param_1 as *const *const usize);
    let query: unsafe extern "system" fn(*mut u8, *const u8, *mut *mut u8) -> i32 =
        core::mem::transmute(*vtable);
    let result = query(param_1, DAT_29940480.as_ptr(), &mut local);
    if result >= 0 {
        let adjusted = local.wrapping_sub(0x5f0);
        *param_2 = adjusted as usize as i32;
        let vtable = *(local as *const *const usize);
        let release: unsafe extern "system" fn(*mut u8) -> u32 =
            core::mem::transmute(*vtable.add(2));
        release(local);
        if rd32(adjusted, 0x5c) != 0 {
            return -0x7ff5_ec5b;
        }
    }
    result
}
