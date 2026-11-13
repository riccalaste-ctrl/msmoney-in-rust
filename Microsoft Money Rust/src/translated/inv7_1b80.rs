//! Traduzioni 1:1 da `inv7.dll` (investimenti), lotto 1B-80.
//!
//! Terzo blocco consecutivo su `inv7`, con lo stesso filtro stretto di
//! 1B-78/1B-79: leaf senza chiamate, vtable, SEH, tabelle o globali. Dai 104
//! candidati residui sono stati scelti 11 corpi.
//!
//! Restano fuori, documentati: i metodi virtuali COM con `this` o parametro
//! `out` nascosti sullo stack (`6008a89e`, `600d042b`, `600ab1e6`, `600ab4b5`,
//! `600ab49e`, `600bbc4a`, `600c802f`, `600c8010`), i sette `AddRef` con
//! `this` nascosto e i metodi virtuali `600bb92f`, `600bb9e2`, `600bbca8`,
//! `600bb90a`.
//!
//! Gli offset sono quelli del decompilato 32-bit; i ritorni `undefined1`/`bool`
//! restano a 8 bit, `undefined4`/`int` a 32 bit.

#![allow(dead_code)]

/// `inv7:600be29e` — indirizzo dell'ultima occorrenza, zero se assente.
pub unsafe fn fn_600be29e(param_1: *mut i8, param_2: i8) -> u32 {
    let mut cursor = param_1;
    loop {
        if *cursor == 0 {
            break;
        }
        cursor = cursor.add(1);
    }
    while cursor != param_1 && *cursor != param_2 {
        cursor = cursor.sub(1);
    }
    let mask = !(0u32.wrapping_sub((*cursor != param_2) as u32));
    (cursor as usize as u32) & mask
}

/// `inv7:600679ea` — vero per cifre, controlli e `+`..`.` nei numeri.
pub fn fn_600679ea(param_1: i8) -> i32 {
    let mut valid = 1;
    if ((param_1 < 0x30) || (0x39 < param_1))
        && param_1 != 0x03
        && param_1 != 0x08
        && param_1 != 0x16
        && param_1 != 0x18
        && (param_1 < 0x2b || 0x2e < param_1)
    {
        valid = 0;
    }
    valid
}

/// `inv7:600be4b2` — confronto lessicografico di `param_3` byte.
pub unsafe fn fn_600be4b2(mut param_1: *mut i8, mut param_2: *mut i8, param_3: u32) -> i32 {
    let mut index = 0u32;
    if param_3 != 0 {
        loop {
            let left = *param_1;
            let right = *param_2;
            if left != right {
                return left as i32 - right as i32;
            }
            param_1 = param_1.add(1);
            param_2 = param_2.add(1);
            index += 1;
            if index >= param_3 {
                break;
            }
        }
    }
    0
}

/// `inv7:60067bca` — vero per cifre, controlli, spazio e `+`..`/`.
pub fn fn_60067bca(param_1: i8) -> i32 {
    let mut valid = 1;
    if ((param_1 < 0x30) || (0x39 < param_1))
        && param_1 != 0x03
        && param_1 != 0x08
        && param_1 != 0x16
        && param_1 != 0x18
        && param_1 != 0x20
        && (param_1 < 0x2b || 0x2f < param_1)
    {
        valid = 0;
    }
    valid
}

/// `inv7:600a901a` — azzera 0x92 dword del blocco subtotali 0 o 1.
pub unsafe fn fn_600a901a(param_1: *mut u8, param_2: i32) {
    let base = if param_2 == 0 {
        param_1.add(0x288)
    } else if param_2 == 1 {
        param_1.add(0x4d0)
    } else {
        return;
    };
    for index in 0..0x92 {
        (base as *mut u32).add(index).write_unaligned(0);
    }
}

/// `inv7:60022aac` — intervallo minimo/massimo con l'ordine del decompilato.
pub fn fn_60022aac(param_1: i32, param_2: i32, mut param_3: i32) -> i32 {
    let bound = if param_2 <= param_1 { param_1 } else { param_2 };
    if bound <= param_3 {
        param_3 = param_2;
        if param_2 <= param_1 {
            param_3 = param_1;
        }
    }
    param_3
}

/// `inv7:600a8b6c` — avanza di `param_2` righe il cursore di stampa.
pub unsafe fn fn_600a8b6c(param_1: *mut u8, mut param_2: i32) {
    if 0 < param_2 {
        loop {
            let position = (param_1.add(0x64) as *const i32).read_unaligned();
            let step = (param_1.add(0x68) as *const i32).read_unaligned();
            (param_1.add(0x64) as *mut i32).write_unaligned(position.wrapping_add(step));
            param_2 -= 1;
            if param_2 == 0 {
                break;
            }
        }
    }
}

/// `inv7:600be348` — confronto limitato a `param_3` caratteri.
pub unsafe fn fn_600be348(mut param_1: *mut i8, mut param_2: *mut i8, param_3: i32) -> i32 {
    let mut index = 0i32;
    if 0 < param_3 {
        loop {
            let left = *param_1;
            let right = *param_2;
            if left != right || left == 0 || right == 0 {
                return left as i32 - right as i32;
            }
            param_1 = param_1.add(1);
            param_2 = param_2.add(1);
            index += 1;
            if index >= param_3 {
                break;
            }
        }
    }
    0
}

/// `inv7:6006faed` — vero per cifre, controlli e separatori di data.
pub fn fn_6006faed(param_1: i8) -> i32 {
    let mut valid = 1;
    if ((param_1 < 0x30) || (0x39 < param_1))
        && param_1 != 0x03
        && param_1 != 0x08
        && param_1 != 0x16
        && param_1 != 0x18
        && param_1 != 0x2c
        && param_1 != 0x20
        && param_1 != 0x2f
        && param_1 != 0x2d
        && param_1 != 0x2e
    {
        valid = 0;
    }
    valid
}

/// `inv7:60048b34` — compone il codice proprieta' a 32 bit.
pub fn fn_60048b34(param_1: i32, mut param_2: i32, param_3: i32) -> u32 {
    if -1 < param_3 {
        param_2 = param_2
            .wrapping_add(1)
            .wrapping_mul(1000)
            .wrapping_add(param_3);
    }
    if param_1 == 0 {
        param_2 |= 0x8000_0000_u32 as i32;
    }
    param_2 as u32
}

/// `inv7:600bf4af` — massimo comun divisore euclideo.
pub fn fn_600bf4af(param_1: i32, mut param_2: i32) -> i32 {
    let mut remainder = if param_1 <= param_2 { param_2 } else { param_1 };
    if param_1 < param_2 {
        param_2 = param_1;
    }
    remainder %= param_2;
    loop {
        let divisor = remainder;
        if divisor == 0 {
            break;
        }
        remainder = param_2 % divisor;
        param_2 = divisor;
    }
    param_2
}
