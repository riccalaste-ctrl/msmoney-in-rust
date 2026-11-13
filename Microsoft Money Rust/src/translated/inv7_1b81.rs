//! Traduzioni 1:1 da `inv7.dll` (investimenti), lotto 1B-81.
//!
//! Quarto blocco consecutivo su `inv7`, stesso filtro stretto dei lotti
//! precedenti: leaf senza chiamate, vtable, SEH, tabelle o globali. Dai
//! candidati C residui sono stati scelti 14 corpi.
//!
//! Restano fuori, documentati: i wrapper `DialogBoxParamA` (`600b61a3`,
//! `600b17bb`, `60016cd4`, `60044ac5`), i salti indiretti (`600d37f0`,
//! `600da616`, `600da60c`), i metodi virtuali (`6001fbe5`, `6008e821`,
//! `600bb92f`), `600335a4` (costanti double globali con simboli sovrapposti) e
//! `600be382` (il decompilato perde il valore di ritorno dichiarando `void`).

#![allow(dead_code)]

/// `inv7:60020eb8` — vero se i due puntatori a serie coincidono.
pub unsafe fn fn_60020eb8(param_1: *const *const u8, param_2: *const *const u8) -> u32 {
    (param_1.read_unaligned() == param_2.read_unaligned()) as u32
}

/// `inv7:60028870` — segno della differenza fra due interi puntati.
pub unsafe fn fn_60028870(param_1: *const i32, param_2: *const i32) -> i32 {
    let left = param_1.read_unaligned();
    let right = param_2.read_unaligned();
    if left < right {
        -1
    } else {
        (left != right) as i32
    }
}

/// `inv7:60022acf` — vero se `param_1` e' compreso fra `param_2` e `param_3`.
pub fn fn_60022acf(param_1: i32, param_2: i32, param_3: i32) -> i32 {
    if param_2 <= param_1 && param_1 <= param_3 {
        1
    } else {
        0
    }
}

/// `inv7:600d3af0` — inizializza lo stato MD5.
pub unsafe fn fn_600d3af0(param_1: *mut u32) {
    param_1.write_unaligned(0);
    param_1.add(1).write_unaligned(0);
    param_1.add(2).write_unaligned(0x6745_2301);
    param_1.add(3).write_unaligned(0xefcd_ab89);
    param_1.add(4).write_unaligned(0x98ba_dcfe);
    param_1.add(5).write_unaligned(0x1032_5476);
}

/// `inv7:600492b1` — stub dichiarato che restituisce sempre -1.
pub unsafe fn fn_600492b1(_param_1: *mut u8, _param_2: *mut u8) -> i32 {
    -1
}

/// `inv7:60033300` — identificativo del pulsante di conferma.
pub fn fn_60033300(param_1: i32) -> i32 {
    if param_1 != 0 {
        if param_1 == 1 {
            return 0x501;
        }
        if param_1 == 2 {
            return 0x503;
        }
        if param_1 == 3 {
            return 0x504;
        }
    }
    0x500
}

/// `inv7:600545a6` — vero per gli stili che richiedono l'elenco operazioni completo.
pub fn fn_600545a6(param_1: i32) -> u8 {
    if param_1 != 0
        && param_1 != 0x12
        && param_1 != 0x13
        && param_1 != 0x14
        && param_1 != 6
        && param_1 != 0x62
        && param_1 != 99
    {
        0
    } else {
        1
    }
}

/// `inv7:6006767f` — segno di un double rispetto a zero.
pub fn fn_6006767f(param_1: f64) -> i32 {
    if param_1 == 0.0 {
        return 0;
    }
    if 0.0 < param_1 {
        return 1;
    }
    -1
}

/// `inv7:60067d6d` — rimuove tutte le occorrenze di `param_3` dalla stringa.
pub unsafe fn fn_60067d6d(param_1: *mut i8, param_2: *mut i8, param_3: i8) {
    let mut source = param_1;
    let mut target = if param_2.is_null() { param_1 } else { param_2 };
    while *source != 0 {
        if *source != param_3 {
            *target = *source;
            target = target.add(1);
        }
        source = source.add(1);
    }
    *target = 0;
}

/// `inv7:600d48b0` — inizializza lo stato SHA-1 comune.
pub unsafe fn fn_600d48b0(param_1: *mut u32) {
    param_1.add(5).write_unaligned(0);
    param_1.add(6).write_unaligned(0);
    param_1.write_unaligned(0x6745_2301);
    param_1.add(1).write_unaligned(0xefcd_ab89);
    param_1.add(2).write_unaligned(0x98ba_dcfe);
    param_1.add(3).write_unaligned(0x1032_5476);
    param_1.add(4).write_unaligned(0xc3d2_e1f0);
}

/// `inv7:60019aa1` — azzera tutti i campi di `SYSTEMTIME`.
pub unsafe fn fn_60019aa1(param_1: *mut u16) {
    for index in 0..8 {
        param_1.add(index).write_unaligned(0);
    }
}

/// `inv7:600c1081` — valore esadecimale del carattere, -1 se non valido.
pub fn fn_600c1081(param_1: i8) -> i32 {
    if 0x2f < param_1 && param_1 < 0x3a {
        return param_1 as i32 - 0x30;
    }
    if 0x60 < param_1 && param_1 < 0x67 {
        return param_1 as i32 - 0x57;
    }
    if 0x40 < param_1 && param_1 < 0x47 {
        return param_1 as i32 - 0x37;
    }
    -1
}

/// `inv7:6003f237` — copia l'elemento ROI investimento e rendimento.
pub unsafe fn fn_6003f237(param_1: *mut u8, param_2: *mut u8, param_3: i32) {
    if !param_1.is_null() && !param_2.is_null() {
        let offset = param_3 as isize * 8;
        let value = (param_2.offset(offset) as *const u64).read_unaligned();
        (param_1.offset(offset) as *mut u64).write_unaligned(value);
        let second = offset + 0x38;
        let value = (param_2.offset(second) as *const u64).read_unaligned();
        (param_1.offset(second) as *mut u64).write_unaligned(value);
    }
}

/// `inv7:600be2ff` — copia al massimo `param_3` caratteri, fermandosi al NUL.
pub unsafe fn fn_600be2ff(param_1: *mut u8, mut param_2: *const i8, param_3: i32) {
    let mut index = 0i32;
    if 0 < param_3 {
        loop {
            let value = *param_2;
            *param_1.offset(index as isize) = value as u8;
            if value == 0 {
                return;
            }
            param_2 = param_2.add(1);
            index += 1;
            if index >= param_3 {
                break;
            }
        }
    }
}
