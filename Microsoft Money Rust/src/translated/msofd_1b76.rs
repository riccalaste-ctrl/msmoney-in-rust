//! Traduzioni 1:1 da `msofd.dll`, lotto 1B-76.
//!
//! Il fronte pulito e' esaurito: le uniche funzioni con tutti i callee su disco
//! e senza dati assenti sono due normalizzatori numerici. Questo lotto chiude
//! `298ed611` (arrotondamento di una stringa decimale a 12 cifre), mentre
//! `298cd9d1` resta residuo per la doppia ramificazione BSTR descritta nel
//! piano.
//!
//! `298ed611` lavora su un buffer di 13 caratteri: copia `param_1 + 1` in un
//! buffer locale `local_30` da 16 `wchar_t`, elimina gli spazi iniziali, esegue
//! il riporto all'indietro con i cicli del decompilato (compreso il passaggio
//! `0` -> `9` quando il riporto e' attivo), riempie la coda con spazi e
//! ricopia. La scrittura `L'\ufffd'` ripetuta del decompilato e' il
//! `memset` a `0x20` parola per parola: viene resa con `fill` sugli stessi
//! byte, senza inventare costanti.
//!
//! Elisioni motivate: nessun prologo SEH, nessun import ordinale, nessuna
//! tabella o vtable. `_wcsnset`, `wcslen` e `wcscpy` sono le CRT del
//! decompilato, dichiarate con il nome originale; nessun nuovo simbolo CRT
//! viene aggiunto oltre a quelli gia' usati dai moduli precedenti.

#![allow(dead_code)]

extern "C" {
    #[link_name = "wcslen"]
    fn local_1b76_wcslen(text: *const u16) -> usize;
    #[link_name = "wcscpy"]
    fn local_1b76_wcscpy(dest: *mut u16, source: *const u16) -> *mut u16;
    #[link_name = "_wcsnset"]
    fn local_1b76_wcsnset(text: *mut u16, value: u16, count: usize) -> *mut u16;
}

/// `msofd:298ed611` — arrotonda la stringa decimale a 12 cifre.
pub unsafe fn fn_298ed611(param_1: *mut u16, _param_2: u32, param_3: *mut u16) {
    let mut local_30 = [0u16; 16];
    let mut local_c: i32 = 0;
    let mut local_8: *mut u16 = local_30.as_mut_ptr();
    let mut length = local_1b76_wcslen(param_1);
    if length >= 0xe {
        return;
    }
    local_1b76_wcscpy(local_30.as_mut_ptr(), param_1.add(1));
    length = local_1b76_wcslen(local_30.as_ptr());
    let mut local_10: i32 = 0xc;
    let has_third = !param_3.is_null();
    let mut carry_at: *mut u16 = core::ptr::null_mut();
    let round_flag: u32 = if has_third { 2 } else { 0 };
    let mut cursor = local_30.as_mut_ptr().add(length);
    let limit: i32 = round_flag as i32 - 1;
    while *local_30.as_ptr() == 0x20 {
        local_8 = local_8.add(1);
        length -= 1;
        local_10 -= 1;
        *local_30.as_mut_ptr() = *local_8;
    }
    let mut goto_done = false;
    let mut adjusted = false;
    'outer: loop {
        loop {
            cursor = if (local_8 as usize) < (cursor as usize) {
                cursor.sub(1)
            } else {
                core::ptr::null_mut()
            };
            if (cursor as usize) < (local_8 as usize) {
                goto_done = true;
                break 'outer;
            }
            if *cursor != 0x30 {
                break;
            }
            if 0 < limit {
                *cursor = cursor.read().wrapping_add(1);
                adjusted = true;
                break 'outer;
            }
            *cursor = 0x39;
        }
        if *cursor != 0x39 {
            break;
        }
        if limit < 0 {
            *cursor = cursor.read().wrapping_sub(1);
            adjusted = true;
            break 'outer;
        }
        local_c += 1;
        *cursor = 0x30;
        carry_at = cursor;
    }
    if !goto_done {
        if !adjusted {
            if round_flag == 1 || limit < 0 {
                *cursor = cursor.read().wrapping_sub(1);
            } else {
                *cursor = cursor.read().wrapping_add(1);
            }
        }
        carry_at = core::ptr::null_mut();
    }
    let full_length = local_1b76_wcslen(param_1);
    let mut tail = param_1.add(1);
    for _ in 0..(full_length as isize - 1) {
        *tail = 0x20;
        tail = tail.add(1);
    }
    if (length as i32) < 0xc && !carry_at.is_null() {
        let offset = (carry_at as isize).wrapping_sub(local_8 as isize);
        let size = (((length as isize).wrapping_mul(2).wrapping_sub(offset) >> 1) * 2 + 2) as usize;
        core::ptr::copy(
            carry_at as *const u8,
            (carry_at as *mut u8).add(2),
            size,
        );
        *carry_at = 0x31;
        let source = if *param_1 == 0x30 {
            local_30.as_ptr().add(1)
        } else {
            local_30.as_ptr()
        };
        local_1b76_wcscpy(param_1.add(1), source);
    } else {
        local_1b76_wcscpy(param_1.add(1), local_30.as_ptr());
        if local_c == 0xc {
            *param_1.offset(local_10 as isize) = 0x31;
        }
    }
    if *param_1 == 0x30 {
        let mut index: i32 = 1;
        let mut cursor = param_1;
        loop {
            cursor = cursor.add(1);
            if *cursor == 0x30 {
                *cursor = 0x20;
            } else if *cursor != 0x20 {
                break;
            }
            index += 1;
            if index >= 0xd {
                break;
            }
        }
        if index == 0xd {
            local_1b76_wcsnset(param_1.add(1), 0x39, 0xc);
            *param_1.add(0xd) = 0;
        }
    }
}
