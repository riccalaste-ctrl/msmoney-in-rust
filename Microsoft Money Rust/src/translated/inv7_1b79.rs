//! Traduzioni 1:1 da `inv7.dll` (investimenti), lotto 1B-79.
//!
//! Secondo blocco consecutivo su `inv7`, con lo stesso filtro stretto di 1B-78:
//! leaf senza chiamate, vtable, SEH, tabelle o globali. Dai 130 candidati
//! residui sono stati scelti 19 corpi.
//!
//! Restano fuori, documentati: `600b61a3` e `600b17bb` (`DialogBoxParamA` con
//! risorsa e `*DialogProc` non tradotti), `600d37f0` (chiamata indiretta al
//! puntatore `param_2`), `600cba5d`/`600cb95a` (`this` nascosto sullo stack) e
//! i metodi virtuali COM `6001fbe5`/`6008e821`.
//!
//! Gli offset sono quelli del decompilato 32-bit; i ritorni `undefined1`/`bool`
//! restano a 8 bit, `undefined4`/`int` a 32 bit.

#![allow(dead_code)]

/// `inv7:60054543` — vero per gli stili trigger 0x62 e 99.
pub fn fn_60054543(param_1: i32) -> u8 {
    if param_1 == 0x62 || param_1 == 99 {
        1
    } else {
        0
    }
}

/// `inv7:6009877b` — vero per gli identificativi valuta 0..0x2c.
pub fn fn_6009877b(param_1: i32) -> u32 {
    if -1 < param_1 && param_1 < 0x2d {
        1
    } else {
        0
    }
}

/// `inv7:600bfb55` — converte una minuscola ASCII in maiuscola.
pub fn fn_600bfb55(param_1: i8) -> i8 {
    let mut value = param_1;
    if 0x60 < value && value < 0x7b {
        value = value.wrapping_sub(0x20);
    }
    value
}

/// `inv7:600c42eb` — duplicato di `_IsValidCurrencyId`.
pub fn fn_600c42eb(param_1: i32) -> u32 {
    if -1 < param_1 && param_1 < 0x2d {
        1
    } else {
        0
    }
}

/// `inv7:600be24c` — vero per le lettere ASCII.
pub fn fn_600be24c(param_1: i8) -> u32 {
    if ((param_1 < 0x61) || (0x7a < param_1)) && ((param_1 < 0x41) || (0x5a < param_1)) {
        0
    } else {
        1
    }
}

/// `inv7:600bd92d` — normalizza un anno a quattro cifre.
pub fn fn_600bd92d(param_1: i32) -> i32 {
    let mut value = param_1;
    if value < 100 {
        if 0x1e < value {
            return value + 0x76c;
        }
        value += 2000;
    }
    value
}

/// `inv7:6003f1d8` — vero per un campo prerequisito qualificante.
pub unsafe fn fn_6003f1d8(param_1: *const u8) -> u32 {
    if !param_1.is_null()
        && (*param_1.add(8) & 1) == 0
        && (param_1.add(0x14) as *const i32).read_unaligned() != 1
    {
        1
    } else {
        0
    }
}

/// `inv7:600be231` — vero per spazio, tabulazione, newline e carriage return.
pub fn fn_600be231(param_1: i8) -> u32 {
    if param_1 == 0x20 || param_1 == 0x09 || param_1 == 0x0a || param_1 == 0x0d {
        1
    } else {
        0
    }
}

/// `inv7:6006985a` — limita `param_1` fra `param_2` e `param_3`.
pub fn fn_6006985a(mut param_1: i32, param_2: i32, param_3: i32) -> i32 {
    if param_3 <= param_1 {
        param_1 = param_3;
    }
    if param_1 <= param_2 {
        param_1 = param_2;
    }
    param_1
}

/// `inv7:6001462b` — rimappa il tipo transazione 8 da 1 a 0x11.
pub unsafe fn fn_6001462b(param_1: *mut u8) {
    if (param_1.add(0x328) as *const i32).read_unaligned() == 8 && *param_1.add(0x32c) == 1 {
        *param_1.add(0x32c) = 0x11;
    }
}

/// `inv7:600be711` — divisione intera con correzione per i negativi.
pub fn fn_600be711(param_1: i32, param_2: i32) -> i32 {
    let mut quotient = param_1 / param_2;
    if param_1 < 0 && 0 < param_1 % param_2 {
        quotient += 1;
    }
    quotient
}

/// `inv7:600bdeaa` — vero per i tipi numerici 2..6.
pub unsafe fn fn_600bdeaa(param_1: *const i16) -> u32 {
    let value = param_1.read_unaligned();
    if value == 2 || value == 3 || value == 4 || value == 5 || value == 6 {
        1
    } else {
        0
    }
}

/// `inv7:600bfb79` — vero per lettere ASCII e per `:`.
pub fn fn_600bfb79(param_1: i8) -> i32 {
    if ((param_1 < 0x41) || (0x5a < param_1))
        && ((param_1 < 0x61) || (0x7a < param_1))
        && param_1 != 0x3a
    {
        0
    } else {
        1
    }
}

/// `inv7:60019dc6` — giorno della settimana giuliano da giorno giuliano.
pub fn fn_60019dc6(param_1: i32) -> i32 {
    let mut day = param_1 % 7;
    if 4 < day {
        day = 5;
    }
    day.wrapping_add((param_1 / 7).wrapping_mul(5))
}

/// `inv7:6005b189` — mappa l'allineamento sull'indice della list view.
pub fn fn_6005b189(param_1: i32) -> i32 {
    if param_1 == 0 {
        return 0;
    }
    if param_1 != 1 {
        return 1;
    }
    2
}

/// `inv7:600be27c` — indirizzo della prima occorrenza, zero se assente.
pub unsafe fn fn_600be27c(param_1: *mut i8, param_2: i8) -> u32 {
    let mut cursor = param_1;
    while *cursor != 0 && *cursor != param_2 {
        cursor = cursor.add(1);
    }
    let mask = !(0u32.wrapping_sub((*cursor != param_2) as u32));
    (cursor as usize as u32) & mask
}

/// `inv7:600a8977` — legge le due colonne correnti dell'oggetto di stampa.
pub unsafe fn fn_600a8977(param_1: *mut u8, param_2: *mut u32, param_3: *mut u32) {
    let index = (param_1.add(0xa4) as *const i32).read_unaligned() as isize;
    let base = param_1.offset(index * 8);
    *param_2 = (base.add(0xac) as *const u32).read_unaligned();
    *param_3 = (base.add(0xb0) as *const u32).read_unaligned();
}

/// `inv7:600d2030` — imposta i due codici e il flag al terzo posto.
pub unsafe fn fn_600d2030(param_1: *mut u32, param_2: u32, param_3: u32) {
    param_1.write_unaligned(param_2);
    param_1.add(2).write_unaligned(1);
    param_1.add(1).write_unaligned(param_3);
}

/// `inv7:600d21e0` — 0 se la testina e' `MDIC`, altrimenti 2.
pub unsafe fn fn_600d21e0(param_1: *const i32) -> u8 {
    let flag = (param_1.read_unaligned() == 0x4349_444d) as u32;
    (flag.wrapping_sub(1) & 2) as u8
}
