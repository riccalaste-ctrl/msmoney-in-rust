//! Traduzioni 1:1 da `mpport.dll` (portafoglio), lotto 1B-37.
//!
//! Lotto: 30 funzioni `compila`, tutte leaf. I corpi scelti leggono o scrivono
//! solo campi a offset fisso del primo argomento, oppure sono helper scalari:
//! nessuna chiamata, vtable, tabella dati, globale o dereferenza di puntatori
//! annidati. Gli offset sono quelli del decompilato 32-bit.
//!
//! `mpport` offre 2.252 funzioni `da tradurre` e 81 candidati leaf prima del
//! filtro finale. Il lotto scelto e' un blocco omogeneo di 30 accessor diretti,
//! inizializzatori e helper scalari, senza allargare il criterio.

#![allow(dead_code)]

use super::mfc::{rd32, wr32};

/// `mpport:21227a2d` — routine vuota.
pub fn fn_21227a2d() {}

/// `mpport:21230815` — costante 1.
pub fn fn_21230815() -> u32 {
    1
}

/// `mpport:2121ce9e` — costante 1.
pub fn fn_2121ce9e() -> u32 {
    1
}

/// `mpport:2123080c` — flag booleano dalla dword a `+0x10`.
pub unsafe fn fn_2123080c(param_1: *const u8) -> bool {
    rd32(param_1, 0x10) != 0
}

/// `mpport:21203101` — bit 5 della dword a `+0x1f4`.
pub unsafe fn fn_21203101(param_1: *const u8) -> u32 {
    (rd32(param_1, 0x1f4) >> 5) & 1
}

/// `mpport:2122eeb3` — dword indicizzata a `this + index*4 + 0x218`.
pub unsafe fn fn_2122eeb3(this: *const u8, param_1: i32) -> u32 {
    let offset = (param_1 as isize).wrapping_mul(4).wrapping_add(0x218);
    *(this.offset(offset) as *const u32)
}

/// `mpport:2122eec1` — dword indicizzata a `this + index*4 + 0xd4`.
pub unsafe fn fn_2122eec1(this: *const u8, param_1: i32) -> u32 {
    let offset = (param_1 as isize).wrapping_mul(4).wrapping_add(0xd4);
    *(this.offset(offset) as *const u32)
}

/// `mpport:2122ef04` — vero se la dword indicizzata a `+0xd4` vale -1.
pub unsafe fn fn_2122ef04(this: *const u8, param_1: i32) -> bool {
    let offset = (param_1 as isize).wrapping_mul(4).wrapping_add(0xd4);
    *(this.offset(offset) as *const i32) == -1
}

/// `mpport:21232f57` — vero se la maschera `0x7fff0000` di `+4` non e' vuota.
pub unsafe fn fn_21232f57(param_1: *const u8) -> bool {
    (rd32(param_1, 4) & 0x7fff_0000) != 0
}

/// `mpport:2120b42e` — vero per un oggetto non nullo con bit 0 di `+8` spento.
pub unsafe fn fn_2120b42e(param_1: *const u8) -> u32 {
    if !param_1.is_null() && (*param_1.add(8) & 1) == 0 {
        1
    } else {
        0
    }
}

/// `mpport:2120eb30` — intervallo stretto `0x25..0x28` su una word.
pub fn fn_2120eb30(param_1: u16) -> u32 {
    if param_1 > 0x24 && param_1 < 0x29 {
        1
    } else {
        0
    }
}

/// `mpport:212288ea` — vero per i codici -2 e -7.
pub fn fn_212288ea(param_1: i32) -> u32 {
    if param_1 == -2 || param_1 == -7 {
        1
    } else {
        0
    }
}

/// `mpport:2120225c` — mappa 3/4/altro sui tre codici risorsa.
pub fn fn_2120225c(param_1: i32) -> u32 {
    if param_1 == 3 {
        0x6511
    } else if param_1 == 4 {
        0x6512
    } else {
        0x6513
    }
}

/// `mpport:21202094` — validazione dei valori del campo a `+4`.
pub unsafe fn fn_21202094(param_1: *const u8) -> u32 {
    let value = rd32(param_1, 4) as i32;
    if value != 0
        && (value < 5
            || (value > 8
                && (value < 10
                    || (value > 0xb && (value < 0xf || value > 0x10)))))
    {
        0
    } else {
        1
    }
}

/// `mpport:21202190` — compone i flag dai campi `+8` e `+0x28`.
pub unsafe fn fn_21202190(param_1: *const u8) -> u32 {
    let mut result = 0;
    if (rd32(param_1, 8) & 4) != 0 {
        result = 8;
    }
    let value = rd32(param_1, 0x28) as i32;
    if value == 1 {
        result |= 0x20;
    } else if value == 2 {
        result |= 0x10;
    } else if value == 3 {
        result |= 0x100;
    }
    if (rd32(param_1, 8) & 2) != 0 {
        result |= 4;
    }
    result
}

/// `mpport:21230de8` — copia la dword da `+0x60` a `+0x6c`.
pub unsafe fn fn_21230de8(this: *mut u8) {
    wr32(this, 0x6c, rd32(this, 0x60));
}

/// `mpport:212096f7` — setter della dword a `+0x4a0`.
pub unsafe fn fn_212096f7(this: *mut u8, param_1: u32) {
    wr32(this, 0x4a0, param_1);
}

/// `mpport:212287bb` — setter della dword a `+0x8c`.
pub unsafe fn fn_212287bb(this: *mut u8, param_1: u32) {
    wr32(this, 0x8c, param_1);
}

/// `mpport:2122f0e6` — setter delle dword a `+0xa0` e `+0xa4`.
pub unsafe fn fn_2122f0e6(this: *mut u8, param_1: u32, param_2: u32) {
    wr32(this, 0xa0, param_1);
    wr32(this, 0xa4, param_2);
}

/// `mpport:21228e53` — setter delle dword a `+0` e `+4`.
pub unsafe fn fn_21228e53(this: *mut u8, param_1: u32, param_2: u32) {
    wr32(this, 0, param_1);
    wr32(this, 4, param_2);
}

/// `mpport:2120b5af` — base piu' `param_2 * 0x10`, aritmetica a 32 bit.
pub fn fn_2120b5af(param_1: i32, param_2: i32) -> i32 {
    param_2.wrapping_mul(0x10).wrapping_add(param_1)
}

/// `mpport:2120b5bb` — base piu' `(param_2 + 7) * 0x10`, a 32 bit.
pub fn fn_2120b5bb(param_1: i32, param_2: i32) -> i32 {
    param_2
        .wrapping_add(7)
        .wrapping_mul(0x10)
        .wrapping_add(param_1)
}

/// `mpport:2122eef3` — riempie con -1 le 0x51 dword da `+0xd4`.
pub unsafe fn fn_2122eef3(this: *mut u8) {
    let mut ptr = this.add(0xd4);
    for _ in 0..0x51 {
        *(ptr as *mut u32) = 0xffff_ffff;
        ptr = ptr.add(4);
    }
}

/// `mpport:21202503` — azzera il bit 0 delle 0x51 dword a passo 0x84 da `+8`.
pub unsafe fn fn_21202503(this: *mut u8) {
    let mut ptr = this.add(8);
    for _ in 0..0x51 {
        let value = *(ptr as *const u32);
        *(ptr as *mut u32) = value & 0xffff_fffe;
        ptr = ptr.add(0x21 * 4);
    }
}

/// `mpport:21202515` — scrive -1 nelle 0x51 dword a passo 0x84 da `+0x18`.
pub unsafe fn fn_21202515(this: *mut u8) {
    let mut ptr = this.add(0x18);
    for _ in 0..0x51 {
        *(ptr as *mut u32) = 0xffff_ffff;
        ptr = ptr.add(0x21 * 4);
    }
}

/// `mpport:21202527` — azzera le 0x51 dword a passo 0x84 da `+0x34`.
pub unsafe fn fn_21202527(this: *mut u8) {
    let mut ptr = this.add(0x34);
    for _ in 0..0x51 {
        *(ptr as *mut u32) = 0;
        ptr = ptr.add(0x21 * 4);
    }
}

/// `mpport:2122a8b0` — scrive 0..0x50 nelle 0x51 dword da `+0x218`.
pub unsafe fn fn_2122a8b0(this: *mut u8) {
    let mut ptr = this.add(0x218);
    for value in 0..0x51i32 {
        *(ptr as *mut i32) = value;
        ptr = ptr.add(4);
    }
}

/// `mpport:2123115d` — azzera 0xa2 dword a `+0x260` o `+0x4e8`.
pub unsafe fn fn_2123115d(this: *mut u8, param_2: i32) {
    let offset = if param_2 == 0 {
        0x260
    } else if param_2 == 1 {
        0x4e8
    } else {
        return;
    };
    let mut ptr = this.add(offset);
    for _ in 0..0xa2 {
        *(ptr as *mut u32) = 0;
        ptr = ptr.add(4);
    }
}

/// `mpport:21230d5b` — somma `+0x64` a `+0x60` per `param_2` volte.
pub unsafe fn fn_21230d5b(this: *mut u8, param_2: i32) {
    let mut count = param_2;
    while count > 0 {
        let value = this.add(0x60) as *mut i32;
        let increment = *(this.add(100) as *const i32);
        *value = (*value).wrapping_add(increment);
        count -= 1;
    }
}

/// `mpport:21202067` — inizializza i campi scalari e i flag dell'oggetto.
pub unsafe fn fn_21202067(this: *mut u8) {
    wr32(this, 4, 0xffff_ffff);
    wr32(this, 0x10, 0);
    *this.add(0x40) = 0;
    wr32(this, 0x20, 0);
    wr32(this, 0x28, 0);
    wr32(this, 0x34, 0);
    wr32(this, 0x14, 1);
    let flags = rd32(this, 8);
    wr32(this, 8, (flags & 0xffff_cfe9) | 0x20);
}
