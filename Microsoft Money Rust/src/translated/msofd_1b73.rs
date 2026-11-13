//! Traduzioni 1:1 da `msofd.dll`, lotto 1B-73.
//!
//! Il lotto sfrutta la ricorsione sui callee lasciata aperta da 1B-72:
//!
//! - catena `299053d8` (1B-72) -> `29905369`/`2990539f` -> `29905f39`: i due
//!   wrapper azzerano la testa dell'oggetto e delegano alla conversione ANSI;
//!   il loro chiamante `29905f39` scrive il valore nel registro;
//! - `29906c48` usa `29906a2b` (1B-72) e `29906468` per copiare il quoziente
//!   dei due `CY` in `this`;
//! - `29908533`/`2990855c` prendono la sezione critica dal global `299bdb20`
//!   e ne pubblicano l'oggetto nel global `299bc150`.
//!
//! Il corpus elenca `29924fb0` fra i callee dei due wrapper: e' il thunk CRT
//! `_EH_prolog`. Il corpo non contiene altre chiamate e il prologo SEH non ha
//! effetti osservabili nel modello Rust (nessun `__try`/`__except`), quindi
//! viene eliso e il simbolo CRT non viene dichiarato.
//!
//! Regole di fedelta':
//!
//! - gli offset `0x214`, `0x210`, `0x207`, `0x1c`, `0x10`, `0x8` sono quelli
//!   stampati dal decompilato;
//! - il global `299bc150` e' modellato come `static mut` puntatore: i due
//!   corpi lo scrivono soltanto, quindi il valore iniziale non e' osservato;
//! - il campo da 4 byte a `+0x10` resta un handle `u32`, come nel resto dei
//!   moduli tradotti; il puntatore intero serve solo alla chiamata API;
//! - `RegSetValueExA`/`RegSetValueExW` sono import di advapi32 e `LSTATUS` e'
//!   `i32`, come dichiarato dal decompilato.

#![allow(dead_code)]

use super::mfc::{rd32, wr32};

static mut MSOFD_1B73_GLOBAL_299BC150: *mut u8 = core::ptr::null_mut();

#[link(name = "advapi32")]
extern "system" {
    fn RegSetValueExA(
        hkey: *mut u8,
        value_name: *const u8,
        reserved: u32,
        value_type: u32,
        data: *const u8,
        data_size: u32,
    ) -> i32;
    fn RegSetValueExW(
        hkey: *mut u8,
        value_name: *const u16,
        reserved: u32,
        value_type: u32,
        data: *const u8,
        data_size: u32,
    ) -> i32;
}

/// `msofd:29905369` — azzera la testa e delega a `299053d8` con lunghezza -1.
pub unsafe fn fn_29905369(this: *mut u8, param_1: *const u16) -> *mut u8 {
    wr32(this, 0, 0);
    wr32(this, 4, 0);
    super::msofd_1b72::fn_299053d8(this, param_1, -1);
    this
}

/// `msofd:2990539f` — salva la codepage a `+0` e delega a `299053d8`.
pub unsafe fn fn_2990539f(this: *mut u8, param_1: u32, param_2: *const u16) -> *mut u8 {
    wr32(this, 4, 0);
    wr32(this, 0, param_1);
    super::msofd_1b72::fn_299053d8(this, param_2, -1);
    this
}

/// `msofd:29905f39` — scrive un valore nel registro convertendo nome e dato.
pub unsafe fn fn_29905f39(
    param_1: *mut u8,
    param_2: *const u16,
    param_3: u32,
    param_4: u32,
    param_5: *const u16,
    param_6: u32,
) -> i32 {
    let global = super::msofd::fn_299245b1();
    if (global.add(4) as *const u32).read_unaligned() == 0 {
        let mut name_object = [0u8; 0x214];
        fn_29905369(name_object.as_mut_ptr(), param_2);
        let name = (name_object.as_ptr().add(4) as *const *const u8).read_unaligned();
        let status = if param_4 == 1 || param_4 == 2 || param_4 == 7 {
            let mut value_object = [0u8; 0x214];
            super::msofd_1b72::fn_299053d8(
                value_object.as_mut_ptr(),
                param_5,
                (param_6 >> 1) as i32,
            );
            let data = (value_object.as_ptr().add(4) as *const *const u8).read_unaligned();
            let size = (value_object.as_ptr().add(0x210) as *const u32).read_unaligned() + 1;
            let status = RegSetValueExA(param_1, name, param_3, param_4, data, size);
            super::msofd::fn_29905257(value_object.as_mut_ptr());
            status
        } else {
            RegSetValueExA(
                param_1,
                name,
                param_3,
                param_4,
                param_5 as *const u8,
                param_6,
            )
        };
        super::msofd::fn_29905257(name_object.as_mut_ptr());
        status
    } else {
        RegSetValueExW(
            param_1,
            param_2,
            param_3,
            param_4,
            param_5 as *const u8,
            param_6,
        )
    }
}

/// `msofd:29906c48` — se i due `CY` sono interi, copia il quoziente in `this`.
pub unsafe fn fn_29906c48(this: *mut u8, param_1: *mut u8) -> *mut u8 {
    if rd32(this, 8) == 0 && rd32(param_1, 8) == 0 {
        let mut buffer = [0u32; 4];
        let result = super::msofd_1b72::fn_29906a2b(this, buffer.as_mut_ptr(), param_1);
        super::msofd::fn_29906468(this, result as *const u8);
        return this;
    }
    param_1
}

/// `msofd:29908533` — pubblica l'oggetto e blocca la sezione critica.
pub unsafe fn fn_29908533(param_1: *mut u8) {
    if rd32(param_1, 0x10) == 0 {
        let global = super::msofd::fn_299245b1();
        let critical_section = (global.add(0x1c) as *const *mut u8).read_unaligned();
        super::msofd_1b68::fn_29924765(critical_section);
        wr32(param_1, 0x10, critical_section as usize as u32);
        MSOFD_1B73_GLOBAL_299BC150 = param_1;
    }
}

/// `msofd:2990855c` — rilascia la sezione critica e azzera il global.
pub unsafe fn fn_2990855c(param_1: *mut u8) {
    if rd32(param_1, 0x10) != 0 {
        let global = super::msofd::fn_299245b1();
        let critical_section = (global.add(0x1c) as *const *mut u8).read_unaligned();
        super::msofd_1b68::fn_29924770(critical_section);
        wr32(param_1, 0x10, 0);
    }
    MSOFD_1B73_GLOBAL_299BC150 = core::ptr::null_mut();
}
