//! Traduzioni 1:1 da `pfplan.dll` (pianificazione), lotto 1B-84.
//!
//! `msofd` non offre piu' leaf C pure: l'unica residua e' `29924b12`, che
//! indicizza la tabella `u_ADDRACCT_299a6074` non recuperabile. Come previsto
//! dal piano, il lotto passa al modulo con il fronte pulito piu' ampio:
//! `pfplan` ha 50 leaf C pure e ne chiude 25 in un unico blocco.
//!
//! Restano fuori, documentati: `2a1e1cb3`, `2a1e0088`, `2a1e008f`, `2a1e0096`
//! (chiamate o salti indiretti), `2a1e0fdf` (aritmetica su vtable/RTTI),
//! `2a1dfc50` (`__allshl`, registro `EAX` nascosto) e `2a1e8997` (costante
//! `0xffffffd` ambigua nel decompilato).

#![allow(dead_code)]

// `oleaut32` esiste solo su Windows: senza la condizione il link dei bersagli
// Linux riceve `-loleaut32` e fallisce.
#[cfg_attr(windows, link(name = "oleaut32"))]
extern "system" {
    fn SysFreeString(bstr: *mut u16);
}

/// `pfplan:2a1b3b86` — scrive due dword a partire da `param_1`.
pub unsafe fn fn_2a1b3b86(param_1: *mut u32, _param_2: u32, param_3: u32, param_4: u32) {
    param_1.write_unaligned(param_3);
    param_1.add(1).write_unaligned(param_4);
}

/// `pfplan:2a1b3ba0` — duplicato di `2a1b3b86`.
pub unsafe fn fn_2a1b3ba0(param_1: *mut u32, _param_2: u32, param_3: u32, param_4: u32) {
    param_1.write_unaligned(param_3);
    param_1.add(1).write_unaligned(param_4);
}

/// `pfplan:2a1a1396` — libera il BSTR e azzera il campo.
pub unsafe fn fn_2a1a1396(param_1: *mut u32) {
    if *param_1 != 0 {
        SysFreeString(*param_1 as *mut u16);
    }
    *param_1 = 0;
}

/// `pfplan:2a1e93d4` — shift logico a destra di 96 bit.
pub unsafe fn fn_2a1e93d4(param_1: *mut u32) {
    let middle = param_1.add(1).read_unaligned();
    let high = param_1.add(2).read_unaligned();
    param_1
        .add(1)
        .write_unaligned((middle >> 1) | (high << 31));
    param_1.add(2).write_unaligned(high >> 1);
    let low = param_1.read_unaligned();
    param_1.write_unaligned((low >> 1) | (middle << 31));
}

/// `pfplan:2a1e18b2` — indirizzo della prima occorrenza wide, zero se assente.
pub unsafe fn fn_2a1e18b2(param_1: *mut i16, param_2: i16) -> u32 {
    let mut cursor = param_1;
    while *cursor != 0 && *cursor != param_2 {
        cursor = cursor.add(1);
    }
    let mask = !(0u32.wrapping_sub((*cursor != param_2) as u32));
    (cursor as usize as u32) & mask
}

/// `pfplan:2a1e5f9d` — vero se le prime tre dword sono tutte zero.
pub unsafe fn fn_2a1e5f9d(param_1: *const i32) -> u32 {
    for index in 0..3 {
        if param_1.add(index).read_unaligned() != 0 {
            return 0;
        }
    }
    1
}

/// `pfplan:2a1e161b` — lunghezza della stringa wide.
pub unsafe fn fn_2a1e161b(param_1: *const i16) -> i32 {
    let mut cursor = param_1;
    let mut value = *cursor;
    loop {
        cursor = cursor.add(1);
        if value == 0 {
            break;
        }
        value = *cursor;
    }
    (((cursor as isize - param_1 as isize) >> 1) as i32) - 1
}

/// `pfplan:2a1e1284` — somma la base con l'offset calcolato dalla struttura.
pub unsafe fn fn_2a1e1284(param_1: i32, param_2: *const i32) -> i32 {
    let mut extra = 0i32;
    let index = param_2.add(1).read_unaligned();
    if -1 < index {
        let table = (param_1.wrapping_add(index)) as *const u8;
        let inner = (table as *const i32).read_unaligned();
        let offset = param_2.add(2).read_unaligned();
        let value = ((inner.wrapping_add(offset)) as *const i32).read_unaligned();
        extra = index.wrapping_add(value);
    }
    param_2.read_unaligned().wrapping_add(extra)
}

/// `pfplan:2a1e93a6` — shift logico a sinistra di 96 bit.
pub unsafe fn fn_2a1e93a6(param_1: *mut u32) {
    let low = param_1.read_unaligned();
    let middle = param_1.add(1).read_unaligned();
    let high = param_1.add(2).read_unaligned();
    param_1.write_unaligned(low.wrapping_mul(2));
    param_1
        .add(1)
        .write_unaligned(middle.wrapping_mul(2) | (low >> 31));
    param_1
        .add(2)
        .write_unaligned((high << 1) | (middle >> 31));
}

/// `pfplan:2a1e2b58` — variante di `2a1e1284` con base gia' sommata.
pub unsafe fn fn_2a1e2b58(param_1: i32, param_2: *const i32) -> i32 {
    let index = param_2.add(1).read_unaligned();
    let mut result = param_2.read_unaligned().wrapping_add(param_1);
    if -1 < index {
        let table = (param_1.wrapping_add(index)) as *const u8;
        let inner = (table as *const i32).read_unaligned();
        let offset = param_2.add(2).read_unaligned();
        let value = ((inner.wrapping_add(offset)) as *const i32).read_unaligned();
        result = result
            .wrapping_add(value)
            .wrapping_add(index);
    }
    result
}

/// `pfplan:2a1e9327` — somma a 32 bit con flag di riporto.
pub unsafe fn fn_2a1e9327(param_1: u32, param_2: u32, param_3: *mut u32) -> u32 {
    let sum = param_1.wrapping_add(param_2);
    let carry = if sum < param_1 || sum < param_2 { 1 } else { 0 };
    *param_3 = sum;
    carry
}

/// `pfplan:2a1b389d` — getter indicizzato dallo stato a `+0x2c`.
pub unsafe fn fn_2a1b389d(param_1: i32) -> u32 {
    let selector = (param_1.wrapping_add(0x2c) as *const i32).read_unaligned();
    if (0..=9).contains(&selector) {
        let pointer = (param_1.wrapping_add(0x30) as *const *const u32).read_unaligned();
        pointer.read_unaligned()
    } else {
        0
    }
}

/// `pfplan:2a1dfa66` — copia wide con terminatore.
pub unsafe fn fn_2a1dfa66(param_1: *mut i16, param_2: *const i16) {
    let mut target = param_1;
    let mut source = param_2;
    loop {
        let value = *source;
        *target = value;
        if value == 0 {
            break;
        }
        target = target.add(1);
        source = source.add(1);
    }
}

/// `pfplan:2a1e89d0` — conta le lettere ASCII iniziali.
pub unsafe fn fn_2a1e89d0(param_1: *const i8) -> i32 {
    let mut count = 0i32;
    let mut cursor = param_1;
    loop {
        let character = *cursor;
        cursor = cursor.add(1);
        if ((character < 0x41) || (0x5a < character))
            && ((character < 0x61) || (0x7a < character))
        {
            break;
        }
        count += 1;
    }
    count
}

/// `pfplan:2a1e5f76` — copia tre dword da `param_2` a `param_1`.
pub unsafe fn fn_2a1e5f76(param_1: i32, param_2: *const u32) {
    let target = param_1 as *mut u32;
    let mut source = param_2;
    for index in 0..3 {
        target.add(index).write_unaligned(source.read_unaligned());
        source = source.add(1);
    }
}

/// `pfplan:2a1cac37` — azzera il campo a `+0x1c` di ogni record da 9 dword.
pub unsafe fn fn_2a1cac37(param_1: i32, param_2: i32) {
    if 0 < param_2 {
        let mut cursor = (param_1.wrapping_add(0x1c)) as *mut i32;
        let mut remaining = param_2;
        loop {
            if *cursor != 0 {
                *cursor = 0;
            }
            cursor = cursor.add(9);
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
}

/// `pfplan:2a1b3928` — getter condizionato dallo stato a `+0x2c`.
pub unsafe fn fn_2a1b3928(param_1: i32) -> u32 {
    let selector = (param_1.wrapping_add(0x2c) as *const i32).read_unaligned();
    if selector != 0
        && selector != 1
        && selector != 5
        && selector != 6
        && selector != 7
        && selector != 9
    {
        return 0;
    }
    let pointer = (param_1.wrapping_add(0x30) as *const i32).read_unaligned();
    ((pointer.wrapping_add(4)) as *const u32).read_unaligned()
}

/// `pfplan:2a1e4ace` — lunghezza wide limitata a `param_2`.
pub unsafe fn fn_2a1e4ace(param_1: *const i16, param_2: i32) -> i32 {
    let mut remaining = param_2;
    let mut cursor = param_1;
    loop {
        if remaining == 0 {
            break;
        }
        remaining -= 1;
        if *cursor == 0 {
            break;
        }
        cursor = cursor.add(1);
    }
    if *cursor != 0 {
        return param_2;
    }
    ((cursor as isize - param_1 as isize) >> 1) as i32
}

/// `pfplan:2a1e6ad4` — lunghezza ANSI limitata a `param_2`.
pub unsafe fn fn_2a1e6ad4(param_1: *const i8, param_2: i32) -> i32 {
    let mut remaining = param_2;
    let mut cursor = param_1;
    loop {
        if remaining == 0 {
            break;
        }
        remaining -= 1;
        if *cursor == 0 {
            break;
        }
        cursor = cursor.add(1);
    }
    if *cursor != 0 {
        return param_2;
    }
    (cursor as isize - param_1 as isize) as i32
}

/// `pfplan:2a1eb632` — duplicato ANSI di `2a1e6ad4`.
pub unsafe fn fn_2a1eb632(param_1: *const i8, param_2: i32) -> i32 {
    let mut remaining = param_2;
    let mut cursor = param_1;
    loop {
        if remaining == 0 {
            break;
        }
        remaining -= 1;
        if *cursor == 0 {
            break;
        }
        cursor = cursor.add(1);
    }
    if *cursor != 0 {
        return param_2;
    }
    (cursor as isize - param_1 as isize) as i32
}

/// `pfplan:2a1ea251` — copia al massimo `*param_3` caratteri.
pub unsafe fn fn_2a1ea251(param_1: *mut i8, param_2: *mut *mut i8, param_3: *mut i32) {
    let mut source = param_1;
    let mut remaining = param_3.read_unaligned();
    while remaining != 0 && *source != 0 {
        let target = param_2.read_unaligned();
        *target = *source;
        param_2.write_unaligned(target.add(1));
        remaining -= 1;
        param_3.write_unaligned(remaining);
        source = source.add(1);
    }
}

/// `pfplan:2a1e0986` — confronto wide limitato, differenza grezza.
pub unsafe fn fn_2a1e0986(param_1: *const u16, param_2: *const u16, param_3: i32) -> i32 {
    if param_3 == 0 {
        return 0;
    }
    let mut left = param_1;
    let mut right = param_2;
    let mut remaining = param_3;
    loop {
        remaining -= 1;
        if remaining == 0 || *left == 0 || *left != *right {
            break;
        }
        left = left.add(1);
        right = right.add(1);
    }
    (*left as u32).wrapping_sub(*right as u32) as i32
}

/// `pfplan:2a1dfa3c` — accoda una stringa wide a un'altra.
pub unsafe fn fn_2a1dfa3c(param_1: *mut i16, param_2: *const i16) {
    let mut target = param_1;
    while *target != 0 {
        target = target.add(1);
    }
    let mut source = param_2;
    loop {
        let value = *source;
        *target = value;
        target = target.add(1);
        source = source.add(1);
        if value == 0 {
            break;
        }
    }
}

/// `pfplan:2a1e0951` — confronto wide normalizzato a -1/0/1.
pub unsafe fn fn_2a1e0951(param_1: *const u16, param_2: *const u16) -> i32 {
    let mut left = param_1;
    let mut right = param_2;
    let mut right_value = *right;
    let mut difference;
    loop {
        difference = (*left as i32) - (right_value as i32);
        if difference != 0 || right_value == 0 {
            break;
        }
        left = left.add(1);
        right = right.add(1);
        right_value = *right;
    }
    if difference < 0 {
        -1
    } else if 0 < difference {
        1
    } else {
        0
    }
}

/// `pfplan:2a1cae55` — cerca il valore nei record da 9 dword.
pub unsafe fn fn_2a1cae55(param_1: *mut i32, param_2: i32, param_3: i32) -> *mut i32 {
    let mut index = 0i32;
    let mut cursor = param_1;
    if 0 < param_2 {
        loop {
            if *cursor == param_3 {
                break;
            }
            index += 1;
            cursor = cursor.add(9);
            if index >= param_2 {
                break;
            }
        }
    }
    if index != param_2 {
        param_1.add((index * 9) as usize)
    } else {
        core::ptr::null_mut()
    }
}
