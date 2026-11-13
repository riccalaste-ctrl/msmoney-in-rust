//! Traduzioni 1:1 da `inv7.dll` (investimenti), lotto 1B-83.
//!
//! Sesto blocco consecutivo su `inv7`, stesso filtro stretto dei lotti
//! precedenti. Esaurite le leaf sotto i 700 byte, il lotto passa alle leaf
//! lunghe (700..3000 byte): dai 23 candidati residui sono stati scelti 8 corpi.
//!
//! Restano fuori, documentati: i metodi virtuali COM (`60088ad4`, `6008c075`,
//! `6004fdd2`, `6008852d`, `6008c011`, `6008bfd3`, `6008a1be`, `60088844`),
//! le funzioni con callback indiretta (`600bef60`, `600d48f0`), quelle con
//! `__rgbINF` o costanti double globali (`60017c99`, `60017b35`, `6003eecf`,
//! `60017969`) e `6008922d` (`IDispatch::Invoke` via vtable).

#![allow(dead_code)]

/// Legge la cifra ASCII all'offset indicato.
unsafe fn read_digit(source: *const i8, offset: usize) -> i32 {
    *source.add(offset) as i32
}

/// `inv7:600d3a71` — prepara lo stato RC4 con la chiave fornita.
pub unsafe fn fn_600d3a71(param_1: *mut u8, param_2: i32, param_3: *const i8) {
    let mut value = 0x0302_0100u32;
    for index in 0..0x40 {
        (param_1 as *mut u32).add(index).write_unaligned(value);
        value = value.wrapping_add(0x0404_0404);
    }
    *param_1.add(0x100) = 0;
    *param_1.add(0x101) = 0;
    let mut key_index = 0i32;
    let mut j = 0u8;
    for index in 0..0x100usize {
        let character = *param_1.add(index) as i8;
        let key = *param_3.add(key_index as usize);
        key_index += 1;
        j = (j as i32 + key as i32 + character as i32) as u8;
        *param_1.add(index) = *param_1.add(j as usize);
        *param_1.add(j as usize) = character as u8;
        if key_index == param_2 {
            key_index = 0;
        }
    }
}

/// `inv7:600a87b9` — mappa il rettangolo sulla pagina corrente di stampa.
pub unsafe fn fn_600a87b9(param_1: *mut u8, param_2: *mut i32) -> i32 {
    let top = param_2.add(1).read_unaligned();
    let page_top = (param_1.add(0x74) as *const i32).read_unaligned();
    let page_bottom = (param_1.add(0x70) as *const i32).read_unaligned();
    let limit = (param_1.add(0x28) as *const i32)
        .read_unaligned()
        .wrapping_sub(page_bottom)
        .wrapping_add(page_top);
    if page_top <= top {
        if param_2.add(3).read_unaligned() <= limit {
            let delta = page_bottom.wrapping_sub(page_top);
            param_2
                .add(1)
                .write_unaligned(top.wrapping_add(delta));
            let bottom = param_2.add(3).read_unaligned();
            param_2.add(3).write_unaligned(bottom.wrapping_add(delta));
            return 1;
        }
        if page_top <= top && top <= limit {
            let mut height = limit.wrapping_sub(top);
            let stored = (param_1.add(0x78) as *const i32).read_unaligned();
            if height <= stored {
                height = stored;
            }
            (param_1.add(0x78) as *mut i32).write_unaligned(height);
        }
    }
    0
}

/// `inv7:6004f5e2` — decodifica in place le sequenze `%HH`.
pub unsafe fn fn_6004f5e2(param_1: *mut i8) {
    let mut source = param_1;
    let mut target = param_1;
    let mut character = *source;
    while character != 0 {
        if *source == 0x25 {
            let high_character = *source.add(1);
            let low_character = *source.add(2);
            let high_digit = if 0x41 <= high_character && high_character <= 0x46 {
                high_character.wrapping_sub(0x37)
            } else if 0x61 <= high_character && high_character <= 0x66 {
                high_character.wrapping_sub(0x57)
            } else {
                high_character.wrapping_sub(0x30)
            };
            let low_digit = if 0x41 <= low_character && low_character <= 0x46 {
                low_character.wrapping_sub(0x37)
            } else if 0x61 <= low_character && low_character <= 0x66 {
                low_character.wrapping_sub(0x57)
            } else {
                low_character.wrapping_sub(0x30)
            };
            let high = high_digit.wrapping_mul(0x10);
            *target = high.wrapping_add(low_digit);
            source = source.add(3);
        } else {
            *target = *source;
            source = source.add(1);
        }
        target = target.add(1);
        character = *source;
    }
    *target = 0;
}

/// `inv7:60048b57` — separa tipo, proprieta' e flag del codice proprieta'.
pub unsafe fn fn_60048b57(
    param_1: u32,
    param_2: *mut u32,
    param_3: *mut u32,
    param_4: *mut i32,
    param_5: *mut i32,
) {
    let flagged = (param_1 & 0x8000_0000) != 0;
    let value = if flagged {
        param_1 ^ 0x8000_0000
    } else {
        param_1
    };
    if value < 1000 {
        if !param_4.is_null() {
            *param_4 = 1;
        }
        if !param_2.is_null() {
            *param_2 = value;
        }
        if !param_3.is_null() {
            *param_3 = 0;
        }
    } else {
        if !param_4.is_null() {
            *param_4 = 0;
        }
        if !param_2.is_null() {
            *param_2 = value / 1000 - 1;
        }
        if !param_3.is_null() {
            *param_3 = value % 1000;
        }
    }
    if !param_5.is_null() {
        *param_5 = (!flagged) as i32;
    }
}

/// `inv7:600d204c` — checksum a parole XOR con coda byte a byte.
pub unsafe fn fn_600d204c(
    _param_1: u32,
    param_2: u32,
    param_3: *const u32,
    param_4: u32,
    param_5: u32,
) -> u64 {
    let mut checksum = param_5;
    let mut data = param_3 as *const u8;
    if 3 < param_4 as i32 {
        if 0xf < param_4 as i32 {
            let mut blocks = param_4 >> 4;
            while blocks != 0 {
                let first = (data as *const u32).read_unaligned();
                let second = (data.add(4) as *const u32).read_unaligned();
                let third = (data.add(8) as *const u32).read_unaligned();
                let fourth = (data.add(12) as *const u32).read_unaligned();
                data = data.add(16);
                checksum = checksum ^ first ^ third ^ second ^ fourth;
                blocks -= 1;
            }
        }
        let mut words = (param_4 >> 2) & 3;
        while words != 0 {
            checksum ^= (data as *const u32).read_unaligned();
            data = data.add(4);
            words -= 1;
        }
    }
    let tail = param_4 & 3;
    if tail == 3 {
        checksum ^= (*data as u32) << 16;
        data = data.add(1);
        checksum ^= (*data as u32) << 8;
        data = data.add(1);
        checksum ^= *data as u32;
    } else if tail == 2 {
        checksum ^= (*data as u32) << 8;
        data = data.add(1);
        checksum ^= *data as u32;
    } else if tail == 1 {
        checksum ^= *data as u32;
    }
    ((param_2 as u64) << 32) | checksum as u64
}

/// `inv7:600cec5b` — converte la stringa data `aaaammggHHMM` in `SYSTEMTIME`.
pub unsafe fn fn_600cec5b(param_1: *mut u16, param_2: *const i8) {
    for index in 0..8 {
        param_1.add(index).write_unaligned(0);
    }
    let mut year = (read_digit(param_2, 0).wrapping_mul(1000).wrapping_add(0x4480)) as u16;
    year = (read_digit(param_2, 1)
        .wrapping_mul(100)
        .wrapping_sub(0x12c0)
        .wrapping_add(year as i32)) as u16;
    year = ((year as i32)
        .wrapping_sub(0x1e0)
        .wrapping_add(read_digit(param_2, 2).wrapping_mul(10))) as u16;
    year = (read_digit(param_2, 3)
        .wrapping_sub(0x30)
        .wrapping_add(year as i32)) as u16;
    param_1.write_unaligned(year);
    let mut month = (read_digit(param_2, 4).wrapping_mul(10).wrapping_sub(0x1e0)) as u16;
    month = (read_digit(param_2, 5)
        .wrapping_sub(0x30)
        .wrapping_add(month as i32)) as u16;
    param_1.add(1).write_unaligned(month);
    let mut day = (read_digit(param_2, 6).wrapping_mul(10).wrapping_sub(0x1e0)) as u16;
    day = (read_digit(param_2, 7)
        .wrapping_sub(0x30)
        .wrapping_add(day as i32)) as u16;
    param_1.add(3).write_unaligned(day);
    let mut hour = (read_digit(param_2, 8).wrapping_mul(10).wrapping_sub(0x1e0)) as u16;
    hour = (read_digit(param_2, 9)
        .wrapping_sub(0x30)
        .wrapping_add(hour as i32)) as u16;
    param_1.add(4).write_unaligned(hour);
    let mut minute = (read_digit(param_2, 10).wrapping_mul(10).wrapping_sub(0x1e0)) as u16;
    minute = (read_digit(param_2, 11)
        .wrapping_sub(0x30)
        .wrapping_add(minute as i32)) as u16;
    param_1.add(5).write_unaligned(minute);
}

/// `inv7:600657bd` — rimuove la voce di menu e compatta i blocchi successivi.
pub unsafe fn fn_600657bd(param_1: *mut i32, param_2: i32, param_3: i32) -> u32 {
    let mut index = 0i32;
    let mut item = param_1;
    if 0 < param_3 {
        loop {
            if *item == param_2 {
                if index < param_3 - 1 {
                    let mut remaining = (param_3 - 1) - index;
                    let mut cursor = param_1.add((index * 0x11 + 3) as usize);
                    loop {
                        let saved2 = *cursor.add(2);
                        let saved0 = *cursor;
                        let saved1 = *cursor.add(1);
                        let saved3 = *cursor.add(3);
                        let mut source = cursor.add(0xe);
                        let mut target = cursor.sub(3);
                        for _ in 0..0x11 {
                            *target = *source;
                            source = source.add(1);
                            target = target.add(1);
                        }
                        *cursor = saved0;
                        *cursor.add(1) = saved1;
                        *cursor.add(2) = saved2;
                        *cursor.add(3) = saved3;
                        cursor = cursor.add(0x11);
                        remaining -= 1;
                        if remaining == 0 {
                            break;
                        }
                    }
                    return 1;
                }
                return 1;
            }
            index += 1;
            item = item.add(0x11);
            if index >= param_3 {
                break;
            }
        }
    }
    0
}

/// `inv7:60058f7d` — confronto strutturale fra due oggetti `CFmla`.
pub unsafe fn fn_60058f7d(param_1: *const u8, param_2: *const u8) -> u8 {
    if param_1.is_null() && param_2.is_null() {
        return 1;
    }
    if param_1.is_null() || param_2.is_null() {
        return 0;
    }
    let count = (param_1.add(0x200) as *const i32).read_unaligned();
    if count != (param_2.add(0x200) as *const i32).read_unaligned() {
        return 0;
    }
    if (param_1.add(0x204) as *const i32).read_unaligned()
        != (param_2.add(0x204) as *const i32).read_unaligned()
    {
        return 0;
    }
    let mut index = 0i32;
    if 0 < count {
        loop {
            let first = param_1.offset(index as isize * 0x20);
            let second = param_2.offset(index as isize * 0x20);
            let kind = (first as *const i32).read_unaligned();
            if kind != (second as *const i32).read_unaligned() {
                return 0;
            }
            if kind == 0 {
                let left = (first.add(8) as *const f64).read_unaligned();
                let right = (second.add(8) as *const f64).read_unaligned();
                if left != right {
                    return 0;
                }
            }
            if kind == 1
                && (first.add(4) as *const i32).read_unaligned()
                    != (second.add(4) as *const i32).read_unaligned()
            {
                return 0;
            }
            index += 1;
            if index >= count {
                break;
            }
        }
    }
    1
}
