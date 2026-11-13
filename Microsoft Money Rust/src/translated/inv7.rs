//! Traduzioni 1:1 da `inv7.dll` (investimenti), lotto 1B-78.
//!
//! Il fronte pulito di `msofd` e' esaurito: `298fc70e` resta bloccato dalla
//! stringa CSP troncata e `29924b12` dipende dalla tabella
//! `u_ADDRACCT_299a6074`, il cui contenuto non e' nel corpus. Come per
//! `mpport` dopo `mnyob99` (lotto 1B-37), il lotto passa al successivo modulo
//! Money con un pool stretto sufficiente: `inv7` aveva 5.183 residui e 154 leaf
//! pure; ne sono scelti 23 senza allargare il criterio (nessuna chiamata,
//! vtable o globale).
//!
//! Restano fuori, documentati: `600c1064` (`FOpBinary`, indicizza la tabella
//! globale di puntatori `__mpiopfBinary__...`) e `600c15a9` (`GetDecimalChar`,
//! legge `g_chDecimal`, il cui valore non e' nel corpus).
//!
//! Gli offset sono quelli del decompilato 32-bit; i ritorni `undefined1`/`bool`
//! restano a 8 bit, `undefined4`/`int` a 32 bit, `undefined8` a 64 bit.

#![allow(dead_code)]

/// `inv7:60019db4` — giorno giuliano da giorno della settimana giuliano.
pub fn fn_60019db4(param_1: i32) -> i32 {
    param_1.wrapping_add((param_1 / 5).wrapping_mul(2))
}

/// `inv7:6003f342` — scrive un elemento da 8 byte a `param_1 + param_2*8`.
pub unsafe fn fn_6003f342(param_1: *mut u8, param_2: i32, param_3: u64) {
    (param_1.offset(param_2 as isize * 8) as *mut u64).write_unaligned(param_3);
}

/// `inv7:6003f354` — scrive un elemento da 8 byte a `param_1 + 0x38 + param_2*8`.
pub unsafe fn fn_6003f354(param_1: *mut u8, param_2: i32, param_3: u64) {
    (param_1.offset(0x38 + param_2 as isize * 8) as *mut u64).write_unaligned(param_3);
}

/// `inv7:6004f680` — vero per i tipi di fondo 2 e 4.
pub fn fn_6004f680(param_1: i32) -> u32 {
    if param_1 == 2 || param_1 == 4 {
        1
    } else {
        0
    }
}

/// `inv7:6005322d` — vero se il primo carattere e' `S`.
pub unsafe fn fn_6005322d(param_1: *const i8) -> u8 {
    (*param_1 == 0x53) as u8
}

/// `inv7:6005323a` — vero se il primo carattere e' `M`.
pub unsafe fn fn_6005323a(param_1: *const i8) -> u8 {
    (*param_1 == 0x4d) as u8
}

/// `inv7:60069b30` — vero per i codici freccia 0x25..0x28.
pub fn fn_60069b30(param_1: u16) -> u32 {
    if 0x24 < param_1 && param_1 < 0x29 {
        1
    } else {
        0
    }
}

/// `inv7:60069ef0` — massimo numero di voci di menu per risoluzione.
pub fn fn_60069ef0(param_1: i32) -> i32 {
    if param_1 < 500 {
        0x14
    } else {
        let flag = if 600 < param_1 { 1i32 } else { 0 };
        (flag.wrapping_sub(1) & 0xffff_fffb_u32 as i32).wrapping_add(0x1e)
    }
}

/// `inv7:6006a495` — converte la palette in `0x02RRGGBB`.
pub fn fn_6006a495(param_1: u32) -> u32 {
    let red = (param_1 >> 16) & 0xff;
    let green = (param_1 >> 8) & 0xff;
    let blue = param_1 & 0xff;
    (0x0200_0000 | (red << 16) | (green << 8)) | blue
}

/// `inv7:6006a4b9` — identita' usata per aggiungere il broker nullo alla versione QRS.
pub fn fn_6006a4b9(param_1: u8) -> u8 {
    param_1
}

/// `inv7:6006a58c` — trasla un punto di due interi.
pub unsafe fn fn_6006a58c(param_1: *mut i32, param_2: i32, param_3: i32) {
    param_1.write_unaligned(param_1.read_unaligned().wrapping_add(param_2));
    param_1
        .add(1)
        .write_unaligned(param_1.add(1).read_unaligned().wrapping_add(param_3));
}

/// `inv7:6006a59e` — carica gli 8 byte iniziali.
pub unsafe fn fn_6006a59e(param_1: *const u64) -> u64 {
    param_1.read_unaligned()
}

/// `inv7:6006a5aa` — combina `param_1[3]` (alto) e `param_1[0]` (basso).
pub unsafe fn fn_6006a5aa(param_1: *const u32) -> u64 {
    let high = param_1.add(3).read_unaligned() as u64;
    let low = param_1.read_unaligned() as u64;
    (high << 32) | low
}

/// `inv7:6006a5b6` — combina la dword a `+4` (alta) e quella a `+8` (bassa).
pub unsafe fn fn_6006a5b6(param_1: *const u8) -> u64 {
    let high = (param_1.add(4) as *const u32).read_unaligned() as u64;
    let low = (param_1.add(8) as *const u32).read_unaligned() as u64;
    (high << 32) | low
}

/// `inv7:600932ca` — vero per `A` e `a`.
pub fn fn_600932ca(param_1: i8) -> i32 {
    if param_1 == 0x41 || param_1 == 0x61 {
        1
    } else {
        0
    }
}

/// `inv7:600a8c5d` — copia la dword a `+0x64` in `+0x70`.
pub unsafe fn fn_600a8c5d(param_1: *mut u8) {
    let value = (param_1.add(0x64) as *const u32).read_unaligned();
    (param_1.add(0x70) as *mut u32).write_unaligned(value);
}

/// `inv7:600bdcad` — vero per gli anni bisestili.
pub fn fn_600bdcad(param_1: i32) -> u32 {
    if ((param_1 % 100 == 0) || (param_1 % 4 != 0)) && (param_1 % 400 != 0) {
        0
    } else {
        1
    }
}

/// `inv7:600be267` — vero per le cifre ASCII.
pub fn fn_600be267(param_1: i8) -> u32 {
    if 0x2f < param_1 && param_1 < 0x3a {
        1
    } else {
        0
    }
}

/// `inv7:600be68e` — valore assoluto intero.
pub fn fn_600be68e(param_1: i32) -> i32 {
    if param_1 < 0 {
        param_1.wrapping_neg()
    } else {
        param_1
    }
}

/// `inv7:600be760` — arrotondamento `ROUND` del decompilato (meta' lontano da zero).
pub fn fn_600be760(param_1: f64) -> f64 {
    param_1.round()
}

/// `inv7:600be95f` — esponente di un double a partire dalla word alta.
pub unsafe fn fn_600be95f(param_1: *const u8) -> i32 {
    let raw = (param_1.add(6) as *const u16).read_unaligned();
    (((raw & 0x7ff0) >> 4) as i32) - 0x3ff
}

/// `inv7:600bfb64` — vero per spazio e `$`.
pub fn fn_600bfb64(param_1: i8) -> i32 {
    if param_1 == 0x20 || param_1 == 0x24 {
        1
    } else {
        0
    }
}

/// `inv7:600c1070` — cifra esadecimale minuscola da 0..15.
pub fn fn_600c1070(param_1: i32) -> u8 {
    if param_1 < 10 {
        (param_1 as u8).wrapping_add(b'0')
    } else {
        (param_1 as u8).wrapping_add(b'W')
    }
}
