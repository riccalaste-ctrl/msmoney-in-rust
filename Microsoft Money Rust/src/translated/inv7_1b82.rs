//! Traduzioni 1:1 da `inv7.dll` (investimenti), lotto 1B-82.
//!
//! Quinto blocco consecutivo su `inv7`, stesso filtro stretto dei lotti
//! precedenti: leaf senza chiamate, vtable, SEH, tabelle o globali. Dai
//! candidati C residui sono stati scelti 16 corpi.
//!
//! Restano fuori, documentati: i metodi virtuali COM (`600bb937`, `600bbc33`,
//! `600889ab`, `600896e9`, `600ba437`, `60088f35`, `6001fec5`, `6008c243`,
//! `60088b1f`), il wrapper `600aaeee` (`DialogBoxParamA` + `PrintTransDialogProc`),
//! `60023e43` (`SBORROW4`, semantica di prestito signed non ricostruibile senza
//! ipotesi) e `6001787d` (globali `__rgbINF` e costanti double non nel corpus).

#![allow(dead_code)]

/// `inv7:6004f26a` — cerca la proprieta' del parser nella tabella del chiamante.
pub unsafe fn fn_6004f26a(param_1: i32, param_2: u32, param_3: *const u16) -> i32 {
    let mut entry = param_3 as *const u8;
    let mut index = 0i32;
    let mut remaining = (entry.add(12) as *const i32).read_unaligned();
    loop {
        if remaining == 0 {
            return -1;
        }
        let key = (entry.add(8) as *const i32).read_unaligned();
        let style = (entry as *const u16).read_unaligned() as u32;
        if param_2 == 0xffff_ffff {
            if key == param_1 && style != 0x62 && style != 99 {
                return index;
            }
        } else if key == param_1 && style == param_2 {
            return index;
        }
        index += 1;
        remaining = (entry.add(32) as *const i32).read_unaligned();
        entry = entry.add(20);
    }
}

/// `inv7:60019ac7` — arrotondamento al multiplo secondo la tabella dei passi.
pub unsafe fn fn_60019ac7(
    param_1: i32,
    param_2: i32,
    param_3: *const i32,
    param_4: i32,
) -> i32 {
    if param_2 == 0 {
        return param_1;
    }
    let mut value = param_3.read_unaligned();
    if value < param_2 {
        let factor = param_3.offset(value as isize).read_unaligned();
        value = (param_2.wrapping_sub(value).wrapping_add(1)).wrapping_mul(factor);
    } else {
        value = param_3.offset(param_2 as isize).read_unaligned();
    }
    let mut rounded = param_1;
    if param_4 != 0 {
        rounded = rounded.wrapping_sub(1).wrapping_add(value);
    }
    (rounded / value).wrapping_mul(value)
}

/// `inv7:600a4ebb` — segno della differenza fra i primi interi delle strutture.
pub unsafe fn fn_600a4ebb(param_1: *const i32, param_2: *const i32) -> i32 {
    let left = param_1.read_unaligned();
    let right = param_2.read_unaligned();
    let difference = left.wrapping_sub(right);
    if difference < 0 {
        return -1;
    }
    ((left != right) && -1 < difference) as i32
}

/// `inv7:600be07a` — raddoppia le `&` singole in una stringa.
pub unsafe fn fn_600be07a(param_1: *mut i8, param_2: *mut i8) -> *mut i8 {
    if param_1.is_null() || param_2.is_null() {
        return core::ptr::null_mut();
    }
    let mut source = param_1;
    let mut target = param_2;
    let mut character = *source;
    while character != 0 {
        *target = *source;
        let mut next = target.add(1);
        let after = source.add(1);
        if *after == 0x26 && *source.add(2) != 0x26 {
            *next = 0x26;
            next = target.add(2);
        }
        source = after;
        target = next;
        character = *source;
    }
    *target = 0;
    param_2
}

/// `inv7:60084aaa` — rimuove i tag `<...>` fermandosi a `param_3` caratteri.
pub unsafe fn fn_60084aaa(param_1: *mut i8, param_2: *mut i8, param_3: i32) {
    if param_2.is_null() {
        return;
    }
    let mut visible = true;
    let mut target = param_2;
    let mut source = param_1;
    while !source.is_null() {
        let character = *source;
        if character == 0 {
            break;
        }
        if visible {
            if character == 0x3c {
                visible = false;
            } else if (target as isize - param_2 as isize) < param_3 as isize {
                *target = character;
                target = target.add(1);
            }
        } else if character == 0x3e {
            visible = true;
        }
        source = source.add(1);
    }
    *target = 0;
}

/// `inv7:600a881b` — mappa il punto sulla pagina corrente di stampa.
pub unsafe fn fn_600a881b(param_1: *mut u8, param_2: *mut i32) -> i32 {
    let y = param_2.add(1).read_unaligned();
    let top = (param_1.add(0x74) as *const i32).read_unaligned();
    if y < top {
        return 0;
    }
    let bottom = (param_1.add(0x70) as *const i32).read_unaligned();
    let limit = (param_1.add(0x28) as *const i32)
        .read_unaligned()
        .wrapping_sub(bottom)
        .wrapping_add(top);
    if limit < y {
        return 0;
    }
    param_2
        .add(1)
        .write_unaligned(y.wrapping_add(bottom.wrapping_sub(top)));
    1
}

/// `inv7:600be430` — copia `param_3` byte gestendo l'overlap all'indietro.
pub unsafe fn fn_600be430(param_1: *mut u8, param_2: *mut u8, param_3: i32) -> *mut u8 {
    if (param_2 as usize) < (param_1 as usize) {
        let mut target = param_1.offset(param_3 as isize - 1);
        let mut source = param_2.offset(param_3 as isize - 1);
        let mut count = param_3;
        while count != 0 {
            *target = *source;
            target = target.sub(1);
            source = source.sub(1);
            count -= 1;
        }
    } else if param_3 != 0 {
        let mut target = param_1;
        let mut source = param_2;
        let mut count = param_3;
        loop {
            *target = *source;
            target = target.add(1);
            source = source.add(1);
            count -= 1;
            if count == 0 {
                break;
            }
        }
    }
    param_1
}

/// `inv7:600c7377` — confronto wide senza distinzione di maiuscole.
pub unsafe fn fn_600c7377(param_1: *const u16, param_2: *const u16) -> i32 {
    let mut left_ptr = param_1;
    let mut right_ptr = param_2;
    let mut folded;
    let mut right;
    loop {
        let left = left_ptr.read_unaligned();
        folded = if 0x41 <= left && left <= 0x5a {
            left.wrapping_add(0x20)
        } else {
            left
        };
        right = right_ptr.read_unaligned();
        if right < 0x5b && 0x40 < right {
            right = right.wrapping_add(0x20);
        }
        left_ptr = left_ptr.add(1);
        right_ptr = right_ptr.add(1);
        if folded == 0 || folded != right {
            break;
        }
    }
    folded as i32 - right as i32
}

/// `inv7:60022e46` — vero se il punto cade nell'ellisse.
pub unsafe fn fn_60022e46(
    param_1: *const i32,
    param_2: i32,
    param_3: i32,
    param_4: i32,
    param_5: i32,
) -> i32 {
    let x = param_1.read_unaligned();
    let y = param_1.add(1).read_unaligned();
    let vertical = param_5 as f64;
    let horizontal = param_4 as f64;
    let dx = (x.wrapping_sub(param_2)) as f64 * vertical;
    let dy = (y.wrapping_sub(param_3)) as f64 * horizontal;
    if dx * dx + dy * dy < horizontal * horizontal * vertical * vertical {
        1
    } else {
        0
    }
}

/// `inv7:60085c5f` — duplica gli apici singoli in una stringa wide.
pub unsafe fn fn_60085c5f(param_1: *mut u16, param_2: *const u16) {
    let mut target = param_1;
    let mut source = param_2;
    let mut character = *source;
    while character != 0 {
        *target = character;
        let mut next = target.add(1);
        if *source == 0x27 {
            *next = 0x27;
            next = target.add(2);
        }
        source = source.add(1);
        target = next;
        character = *source;
    }
    *target = 0;
}

/// `inv7:600be6c1` — prima occorrenza di `param_2` in `param_1`.
pub unsafe fn fn_600be6c1(param_1: *mut i8, param_2: *mut i8) -> *mut i8 {
    if *param_2 == 0 {
        return param_1;
    }
    let mut start = param_1;
    while *start != 0 {
        let mut needle = param_2;
        let mut haystack = start;
        while *needle != 0 && *haystack == *needle {
            haystack = haystack.add(1);
            needle = needle.add(1);
        }
        if *needle == 0 {
            return start;
        }
        start = start.add(1);
    }
    core::ptr::null_mut()
}

/// `inv7:600be4e0` — conversione decimale con segno.
pub unsafe fn fn_600be4e0(param_1: *mut i8) -> i32 {
    let mut cursor = param_1;
    loop {
        let character = *cursor;
        if character != 0x20 && character != 0x0d && character != 0x0a && character != 0x09 {
            break;
        }
        cursor = cursor.add(1);
    }
    let first = *cursor as i32;
    let mut digits = cursor.add(1);
    let negative = first == 0x2d;
    let mut digit;
    if negative || first == 0x2b {
        digit = *digits as i32;
        digits = cursor.add(2);
    } else {
        digit = first;
    }
    let mut value = 0i32;
    while 0x2f < digit && digit < 0x3a {
        value = digit
            .wrapping_sub(0x30)
            .wrapping_add(value.wrapping_mul(10));
        let character = *digits;
        digits = digits.add(1);
        digit = character as i32;
    }
    if negative {
        value = value.wrapping_neg();
    }
    value
}

/// `inv7:600d4818` — accoda `param_3` byte rispettando il limite di 0x100.
pub unsafe fn fn_600d4818(param_1: *mut i32, param_2: *mut u32, param_3: u32) {
    let count = param_1.read_unaligned();
    let available = 0x100u32.wrapping_sub(count as u32);
    if available == 0 {
        return;
    }
    let size = if available < param_3 { available } else { param_3 };
    let base = (param_1 as *mut u8).offset(count as isize + 4);
    let source = param_2 as *const u8;
    let mut index = 0usize;
    let mut words = size >> 2;
    while words != 0 {
        let word = (source.add(index) as *const u32).read_unaligned();
        (base.add(index) as *mut u32).write_unaligned(word);
        index += 4;
        words -= 1;
    }
    let mut remainder = size & 3;
    while remainder != 0 {
        *base.add(index) = *source.add(index);
        index += 1;
        remainder -= 1;
    }
    param_1.write_unaligned(count.wrapping_add(size as i32));
}

/// `inv7:600d3a10` — cifra o decifra RC4 sul buffer fornito.
pub unsafe fn fn_600d3a10(param_1: *mut u8, mut param_2: i32, param_3: *mut u8) {
    let state = param_1;
    let mut i = *state.add(0x100) as u32;
    let mut j = *state.add(0x101) as u32;
    let mut data = param_3;
    while param_2 != 0 {
        i = i.wrapping_add(1) & 0xff;
        let first = *state.add(i as usize);
        j = j.wrapping_add(first as u32) & 0xff;
        let second = *state.add(j as usize) as i8;
        *state.add(i as usize) = second as u8;
        *state.add(j as usize) = first;
        let index = (first as i32).wrapping_add(second as i32) as u8;
        *data ^= *state.add(index as usize);
        data = data.add(1);
        param_2 -= 1;
    }
    *state.add(0x100) = i as u8;
    *state.add(0x101) = j as u8;
}

/// `inv7:6003f2ce` — somma i campi ROI investimento/rendimento.
pub unsafe fn fn_6003f2ce(param_1: *mut u8, param_2: *const f64, param_3: i32) {
    if param_1.is_null() || param_2.is_null() {
        return;
    }
    if param_3 != -1 {
        let index = param_3 as isize;
        let low = param_1.offset(index * 8) as *mut f64;
        low.write_unaligned(low.read_unaligned() + *param_2.offset(index));
        let high = param_1.offset(index * 8 + 0x38) as *mut f64;
        high.write_unaligned(high.read_unaligned() + *param_2.offset(index + 7));
        return;
    }
    let mut source = param_2;
    let mut low = param_1 as *mut f64;
    let mut high = param_1.add(0x38) as *mut f64;
    for _ in 0..7 {
        low.write_unaligned(low.read_unaligned() + source.read_unaligned());
        high.write_unaligned(high.read_unaligned() + source.add(7).read_unaligned());
        source = source.add(1);
        low = low.add(1);
        high = high.add(1);
    }
}

/// `inv7:6009df4e` — confronto a piu' chiavi per l'ordinamento liste.
pub fn fn_6009df4e(
    param_1: i32,
    param_2: i32,
    param_3: u8,
    param_4: u8,
    param_5: u8,
    param_6: u8,
) -> i32 {
    let difference = param_1.wrapping_sub(param_2);
    if difference == 0 {
        if param_3 != 5 && param_3 != 1 {
            if param_4 == 5 {
                return 1;
            }
            if param_4 == 1 {
                return 1;
            }
            if param_5 == param_6 {
                return 0;
            }
            return param_5 as i32 - param_6 as i32;
        }
        return -1;
    }
    difference
}
