//! Traduzioni 1:1 da `moneyreg`.
//!
//! Il modulo originale usa globals e callback di runtime. Qui gli handler sono
//! rappresentati da `AtomicUsize`/`AtomicU32`: la larghezza del puntatore segue
//! il target x64, mentre i valori logici restano quelli del decompilato.

#![allow(dead_code)]

use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};

static DAT_0040BE10: AtomicUsize = AtomicUsize::new(0);
static DAT_0040BE84: AtomicU32 = AtomicU32::new(0);

/// `moneyreg:00402c38` — `undefined4 FUN_00402c38(undefined4 param_1)`.
///
/// Installa il gestore e restituisce quello precedente. Nel binario 32-bit il
/// valore è un puntatore a funzione; qui la larghezza è quella del target.
pub fn fn_00402c38(param_1: usize) -> usize {
    DAT_0040BE10.swap(param_1, Ordering::Relaxed)
}

/// `moneyreg:00402c4e` — `undefined4 FUN_00402c4e(undefined4 param_1)`.
///
/// Chiama il gestore installato. Restituisce 1 solo se il gestore esiste e
/// risponde con un valore diverso da zero; altrimenti 0.
pub unsafe fn fn_00402c4e(param_1: u32) -> u32 {
    let handler = DAT_0040BE10.load(Ordering::Relaxed);
    if handler != 0 {
        let callback: unsafe extern "C" fn(u32) -> i32 = std::mem::transmute(handler);
        if callback(param_1) != 0 {
            return 1;
        }
    }
    0
}

/// `moneyreg:00403d96` — `undefined4 FUN_00403d96(undefined4 param_1)`.
///
/// Secondo setter/getter globale del runtime; conserva il valore precedente.
pub fn fn_00403d96(param_1: u32) -> u32 {
    DAT_0040BE84.swap(param_1, Ordering::Relaxed)
}

/// Record di eccezione letto da `FUN_00405cf5`.
#[repr(C)]
pub struct ExceptionRecord {
    pub magic: i32,
    pub field1: i32,
    pub field2: i32,
    pub field3: i32,
    pub field4: i32,
    pub field5: i32,
    pub field6: i32,
    pub field7: i32,
}

/// `moneyreg:00405cf5` — `undefined4 FUN_00405cf5(int *param_1)`.
///
/// Riconosce il record di eccezione MSVC con i quattro campi attesi.
pub unsafe fn fn_00405cf5(param_1: *mut *mut ExceptionRecord) -> u32 {
    let record = *param_1;
    if (*record).magic == -0x1f92_8c9d
        && (*record).field4 == 3
        && (*record).field5 == 0x1993_0520
        && (*record).field7 == 0
    {
        1
    } else {
        0
    }
}

/// Funzione senza argomenti usata dalle tabelle di callback.
pub type NoArgFn = unsafe extern "C" fn();

/// `moneyreg:0040421e` — `void FUN_0040421e(undefined4 *param_1, undefined4 *param_2)`.
///
/// Percorre l'intervallo e chiama ogni voce non nulla. Le voci sono puntatori a
/// funzioni senza argomenti, come nel decompilato.
pub unsafe fn fn_0040421e(param_1: *mut usize, param_2: *mut usize) {
    let mut cursor = param_1;
    while (cursor as usize) < (param_2 as usize) {
        let entry = *cursor;
        if entry != 0 {
            let callback: NoArgFn = std::mem::transmute(entry);
            callback();
        }
        cursor = cursor.add(1);
    }
}

// ---------------------------------------------------------------------------
// Lotto DBCS puro. La tabella `DAT_0040d240` e' in BSS e viene costruita a
// runtime da `FUN_004044eb`/`FUN_00404514`; qui e' uno stato esplicito, non una
// tabella inventata. Le funzioni che richiedono `GetCPInfo` o le API WideChar
// restano fuori da questo lotto.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct DbcsState {
    table: [u8; 0x101],
    upper: [u8; 0x100],
    dbcs: bool,
    codepage: u32,
    charset: u32,
    field130: u32,
    field134: u32,
    field138: u32,
}

static DBCS_STATE: Mutex<DbcsState> = Mutex::new(DbcsState {
    table: [0; 0x101],
    upper: [0; 0x100],
    dbcs: false,
    codepage: 0,
    charset: 0,
    field130: 0,
    field134: 0,
    field138: 0,
});

fn dbcs_state() -> MutexGuard<'static, DbcsState> {
    match DBCS_STATE.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

/// Tabella `DAT_0040b5a2` estratta da `MoneyReg.exe` (256 word, offset file
/// `0xb5a2`). Non e' ricostruita a mano: sono i byte del binario.
pub const DAT_0040B5A2: [u16; 0x100] = [
    0x0020, 0x0020, 0x0020, 0x0020, 0x0020, 0x0020, 0x0020, 0x0020, 0x0020, 0x0028, 0x0028, 0x0028, 0x0028, 0x0028, 0x0020, 0x0020,
    0x0020, 0x0020, 0x0020, 0x0020, 0x0020, 0x0020, 0x0020, 0x0020, 0x0020, 0x0020, 0x0020, 0x0020, 0x0020, 0x0020, 0x0020, 0x0020,
    0x0048, 0x0010, 0x0010, 0x0010, 0x0010, 0x0010, 0x0010, 0x0010, 0x0010, 0x0010, 0x0010, 0x0010, 0x0010, 0x0010, 0x0010, 0x0010,
    0x0084, 0x0084, 0x0084, 0x0084, 0x0084, 0x0084, 0x0084, 0x0084, 0x0084, 0x0084, 0x0010, 0x0010, 0x0010, 0x0010, 0x0010, 0x0010,
    0x0010, 0x0081, 0x0081, 0x0081, 0x0081, 0x0081, 0x0081, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001,
    0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0010, 0x0010, 0x0010, 0x0010, 0x0010,
    0x0010, 0x0082, 0x0082, 0x0082, 0x0082, 0x0082, 0x0082, 0x0002, 0x0002, 0x0002, 0x0002, 0x0002, 0x0002, 0x0002, 0x0002, 0x0002,
    0x0002, 0x0002, 0x0002, 0x0002, 0x0002, 0x0002, 0x0002, 0x0002, 0x0002, 0x0002, 0x0002, 0x0010, 0x0010, 0x0010, 0x0010, 0x0020,
    0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
    0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
    0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
    0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
    0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
    0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
    0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
    0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
];

/// `moneyreg:00402ec8` — `byte *FUN_00402ec8(byte *param_1)`.
/// Avanza di uno o due byte secondo il flag lead-byte (bit 2).
pub unsafe fn fn_00402ec8(param_1: *const u8) -> *const u8 {
    let state = dbcs_state();
    if state.table[*param_1 as usize + 1] & 4 != 0 {
        param_1.add(2)
    } else {
        param_1.add(1)
    }
}

/// `moneyreg:00402edf` — `void FUN_00402edf(byte *param_1, byte *param_2)`.
/// Copia il primo byte e, se lead-byte, anche il secondo.
pub unsafe fn fn_00402edf(param_1: *mut u8, param_2: *const u8) {
    *param_1 = *param_2;
    let state = dbcs_state();
    if state.table[*param_2 as usize + 1] & 4 != 0 {
        *param_1.add(1) = *param_2.add(1);
    }
}

/// `moneyreg:00402fdb` — `undefined4 FUN_00402fdb(byte, uint, byte)`.
/// Classificazione DBCS: combina il flag della tabella con la maschera dei
/// caratteri `DAT_0040b5a2`.
pub fn fn_00402fdb(param_1: u8, param_2: u32, param_3: u8) -> u32 {
    let state = dbcs_state();
    if state.table[param_1 as usize + 1] & param_3 == 0 {
        let value = if param_2 == 0 {
            0
        } else {
            u32::from(DAT_0040B5A2[param_1 as usize]) & param_2
        };
        if value == 0 {
            return 0;
        }
    }
    1
}

/// `moneyreg:004044b8` — `undefined4 FUN_004044b8(int param_1)`.
/// Mappa i quattro code page noti sui flag usati dal runtime.
pub fn fn_004044b8(param_1: i32) -> u32 {
    if param_1 == 0x3a4 {
        return 0x411;
    }
    if param_1 == 0x3a8 {
        return 0x804;
    }
    if param_1 == 0x3b5 {
        return 0x412;
    }
    if param_1 != 0x3b6 {
        return 0;
    }
    0x404
}

/// `moneyreg:004053e0` — `int FUN_004053e0(char *param_1, int param_2)`.
/// Misura la stringa entro `param_2` byte; se non trova NUL restituisce il
/// limite, altrimenti la lunghezza.
pub unsafe fn fn_004053e0(param_1: *const u8, param_2: i32) -> i32 {
    let mut remaining = param_2;
    let mut cursor = param_1;
    while remaining != 0 {
        remaining -= 1;
        if *cursor == 0 {
            break;
        }
        cursor = cursor.add(1);
    }
    if *cursor != 0 {
        param_2
    } else {
        cursor.offset_from(param_1) as i32
    }
}

/// `moneyreg:00405f4a` — `int FUN_00405f4a(int param_1, int *param_2)`.
/// Somma il campo base e, quando `param_2[1] >= 0`, il valore puntato dalla
/// struttura a offset `param_2[1]`, piu' il suo campo `param_2[2]`.
pub unsafe fn fn_00405f4a(param_1: i32, param_2: *const i32) -> i32 {
    let field1 = *param_2.add(1);
    let mut value = param_1.wrapping_add(*param_2);
    if field1 >= 0 {
        let base = param_1.wrapping_add(field1);
        let pointer = *(base as *const i32);
        let field2 = *param_2.add(2);
        let target = (pointer.wrapping_add(field2)) as *const i32;
        value = value.wrapping_add(*target).wrapping_add(field1);
    }
    value
}

/// `moneyreg:004060a7` — `byte *FUN_004060a7(byte *param_1, byte *param_2)`.
/// Restituisce il byte precedente a `param_2`, arretrando di due se `param_2[-1]`
/// e' un lead-byte.
pub unsafe fn fn_004060a7(param_1: *const u8, param_2: *const u8) -> *const u8 {
    if (param_2 as usize) <= (param_1 as usize) {
        return std::ptr::null();
    }
    let state = dbcs_state();
    let mut end = param_2;
    if state.dbcs {
        let mut previous = param_2.sub(1);
        if state.table[*param_2.sub(1) as usize + 1] & 4 != 0 {
            return param_2.sub(2);
        }
        loop {
            previous = previous.sub(1);
            if (previous as usize) < (param_1 as usize) {
                break;
            }
            if state.table[*previous as usize + 1] & 4 == 0 {
                break;
            }
        }
        let trailing = ((end as usize).wrapping_sub(previous as usize)) & 1;
        end = end.sub(trailing);
    }
    end.sub(1)
}

/// `moneyreg:0040308f` — `byte *FUN_0040308f(byte *param_1, uint param_2)`.
/// `strchr` nella modalita' DBCS, con confronto a due byte per i lead-byte.
pub unsafe fn fn_0040308f(param_1: *const u8, param_2: u32) -> *const u8 {
    let state = dbcs_state();
    if !state.dbcs {
        let target = param_2 as u8;
        let mut cursor = param_1;
        while *cursor != 0 {
            if *cursor == target {
                return cursor;
            }
            cursor = cursor.add(1);
        }
        return if target == 0 { cursor } else { std::ptr::null() };
    }

    let mut cursor = param_1;
    loop {
        let first = *cursor as u16;
        if first == 0 {
            break;
        }
        if state.table[first as usize + 1] & 4 == 0 {
            if param_2 == u32::from(first) {
                return cursor;
            }
        } else {
            let second = *cursor.add(1);
            if second == 0 {
                return std::ptr::null();
            }
            if param_2 == ((u32::from(*cursor) << 8) | u32::from(second)) {
                return cursor;
            }
        }
        cursor = cursor.add(if state.table[*cursor as usize + 1] & 4 != 0 { 2 } else { 1 });
    }
    if param_2 == 0 { cursor } else { std::ptr::null() }
}

/// `moneyreg:00403409` — `int FUN_00403409(byte *param_1, byte *param_2)`.
/// `strcmp` in modalita' DBCS; restituisce -1/1 al primo carattere diverso.
pub unsafe fn fn_00403409(param_1: *const u8, param_2: *const u8) -> i32 {
    let state = dbcs_state();
    if !state.dbcs {
        let mut left = param_1;
        let mut right = param_2;
        while *left != 0 && *left == *right {
            left = left.add(1);
            right = right.add(1);
        }
        return i32::from(*left) - i32::from(*right);
    }

    let mut left = param_1;
    let mut right = param_2;
    loop {
        let first = *left;
        let mut left_value = u16::from(first);
        let mut next_left = left.add(1);
        if state.table[first as usize + 1] & 4 != 0 {
            let second = *next_left;
            if second == 0 {
                left_value = 0;
            } else {
                next_left = left.add(2);
                left_value = (u16::from(first) << 8) | u16::from(second);
            }
        }

        let right_first = *right;
        let mut right_value = u16::from(right_first);
        let mut next_right = right.add(1);
        if state.table[right_first as usize + 1] & 4 != 0 {
            let second = *next_right;
            if second == 0 {
                right_value = 0;
            } else {
                next_right = right.add(2);
                right_value = (u16::from(right_first) << 8) | u16::from(second);
            }
        }

        if right_value != left_value {
            return if right_value < left_value { -1 } else { 1 };
        }
        right = next_right;
        left = next_left;
        if left_value == 0 {
            return 0;
        }
    }
}

unsafe fn strncpy_bytes(dest: *mut u8, source: *const u8, count: usize) {
    let mut index = 0usize;
    while index < count {
        let byte = *source.add(index);
        *dest.add(index) = byte;
        index += 1;
        if byte == 0 {
            break;
        }
    }
    if index < count {
        std::ptr::write_bytes(dest.add(index), 0, count - index);
    }
}

/// `moneyreg:00402dec` — `byte *FUN_00402dec(byte *param_1, byte *param_2, uint param_3)`.
/// `strncpy` DBCS: copia una unita' da due byte solo se la tabella marca il
/// primo byte come lead-byte; il resto viene azzerato.
pub unsafe fn fn_00402dec(param_1: *mut u8, param_2: *const u8, param_3: u32) -> *mut u8 {
    let state = dbcs_state();
    if !state.dbcs {
        strncpy_bytes(param_1, param_2, param_3 as usize);
        return param_1;
    }

    let mut remaining = param_3;
    let mut dest = param_1;
    let mut source = param_2;
    let mut next = dest;
    if remaining != 0 {
        loop {
            let first = *source;
            remaining = remaining.wrapping_sub(1);
            let lead = state.table[first as usize + 1] & 4 != 0;
            *dest = first;
            if !lead {
                next = dest.add(1);
                source = source.add(1);
                if first == 0 {
                    break;
                }
            } else {
                next = dest.add(1);
                if remaining == 0 {
                    *dest = 0;
                    break;
                }
                let second = *source.add(1);
                remaining = remaining.wrapping_sub(1);
                *next = second;
                next = dest.add(2);
                source = source.add(2);
                if second == 0 {
                    *dest = 0;
                    break;
                }
            }
            dest = next;
            if remaining == 0 {
                break;
            }
        }
    }
    if remaining != 0 {
        std::ptr::write_bytes(next, 0, remaining as usize);
    }
    param_1
}

/// `moneyreg:004044eb` — `void FUN_004044eb(void)`.
/// Azzera la tabella DBCS e i metadati di code page.
pub fn fn_004044eb() {
    let mut state = dbcs_state();
    state.table = [0; 0x101];
    state.upper = [0; 0x100];
    state.codepage = 0;
    state.dbcs = false;
    state.charset = 0;
    state.field130 = 0;
    state.field134 = 0;
    state.field138 = 0;
}

/// `moneyreg:004050c2` — `undefined4 FUN_004050c2(int *param_1)`.
/// Avanza il cursore di 4 byte e legge la word precedente.
pub unsafe fn fn_004050c2(param_1: *mut i32) -> u32 {
    let previous = *param_1;
    *param_1 = previous.wrapping_add(4);
    *(previous as *const u32)
}

/// `moneyreg:004050cf` — `undefined8 FUN_004050cf(int *param_1)`.
/// Avanza il cursore di 8 byte e legge la qword precedente.
pub unsafe fn fn_004050cf(param_1: *mut i32) -> u64 {
    let previous = *param_1;
    *param_1 = previous.wrapping_add(8);
    *(previous as *const u64)
}

/// `moneyreg:004050df` — `undefined4 FUN_004050df(int *param_1)`.
/// Avanza di 4 byte, legge una word e la combina con la parte alta del cursore.
pub unsafe fn fn_004050df(param_1: *mut i32) -> u32 {
    let previous = *param_1;
    let cursor = previous.wrapping_add(4);
    *param_1 = cursor;
    let low = u32::from(*(previous as *const u16));
    (cursor as u32 & 0xffff_0000) | low
}

/// `moneyreg:00401590` — inizializzatore del buffer di 0x29 dword.
#[repr(C)]
pub struct St00401590 {
    pub vtable: *const u8,
    pub field1: u32,
    pub field2: u32,
    pub field3: u32,
    pub data: [u32; 0x20],
    pub field24: u32,
    pub field25: u32,
    pub field26: u32,
    pub field27: u32,
    pub field28: u32,
}

static VTABLE_0040A14C: u8 = 0;

/// `moneyreg:00401590` — `undefined4 *FUN_00401590(undefined4 *param_1)`.
/// Inizializza i campi e riempie le 32 dword centrali con `0x80000000`.
pub unsafe fn fn_00401590(param_1: *mut St00401590) -> *mut St00401590 {
    (*param_1).field1 = 0;
    (*param_1).field2 = 0;
    (*param_1).field3 = 0;
    (*param_1).field24 = 0;
    (*param_1).field26 = 0;
    (*param_1).field27 = 0;
    (*param_1).field28 = 0;
    (*param_1).vtable = std::ptr::addr_of!(VTABLE_0040A14C);
    (*param_1).field25 = 1;
    for value in (*param_1).data.iter_mut() {
        *value = 0x8000_0000;
    }
    param_1
}

// ---------------------------------------------------------------------------
// Secondo blocco portabile: CRT-like, tabelle statiche e getter di lista.
// Le tabelle sotto sono estratte da MoneyReg.exe; i tre stati BSS sono
// espliciti e non vengono inizializzati con valori inventati.
// ---------------------------------------------------------------------------

pub const DAT_0040B850: usize = 10;
pub const DAT_0040B7D0: [i32; 30] = [
    -1073741819, 11, 0, -1073741795, 4, 0, -1073741674, 4, 0, -1073741683, 8, 0,
    -1073741682, 8, 0, -1073741681, 8, 0, -1073741680, 8, 0, -1073741679, 8, 0,
    -1073741678, 8, 0, -1073741677, 8, 0,
];

pub const DAT_0040BBA0: [u32; 90] = [
    1, 22, 2, 2, 3, 2, 4, 24, 5, 13, 6, 9,
    7, 12, 8, 12, 9, 12, 10, 7, 11, 8, 12, 22,
    13, 22, 15, 2, 16, 13, 17, 18, 18, 2, 33, 13,
    53, 2, 65, 13, 67, 2, 80, 17, 82, 13, 83, 13,
    87, 22, 89, 11, 108, 13, 109, 32, 112, 28, 114, 9,
    6, 22, 128, 10, 129, 10, 130, 9, 131, 22, 132, 13,
    145, 41, 158, 13, 161, 2, 164, 11, 167, 13, 183, 17,
    206, 2, 215, 11, 1816, 12,
];

/// `moneyreg:004062ac` — cerca `param_1` nel primo campo della tabella.
pub unsafe fn fn_004062ac(param_1: i32) -> *const i32 {
    for index in 0..DAT_0040B850 {
        let entry = DAT_0040B7D0.as_ptr().add(index * 3);
        if *entry == param_1 {
            return entry;
        }
    }
    std::ptr::null()
}

/// `moneyreg:0040911c` — cerca `param_1` nel secondo campo della tabella.
pub unsafe fn fn_0040911c(param_1: i32) -> *const i32 {
    for index in 0..DAT_0040B850 {
        let entry = DAT_0040B7D0.as_ptr().add(index * 3);
        if *entry.add(1) == param_1 {
            return entry;
        }
    }
    std::ptr::null()
}

#[repr(C)]
pub struct Node00401860 {
    pub next: *mut Node00401860,
    pub value: i32,
    pub key: i32,
}

#[repr(C)]
pub struct St00401860 {
    pub prefix: [u8; 0x90],
    pub count: i32,
    pub first: *mut Node00401860,
}

/// `moneyreg:00401860` — ennesimo valore della lista filtrata per `param_1`.
pub unsafe fn fn_00401860(this: *const St00401860, param_1: i32, param_2: i32) -> i32 {
    if param_2 < 0 || param_2 >= (*this).count {
        return 0;
    }
    let mut node = (*this).first;
    let mut index = 0;
    while !node.is_null() {
        if param_1 == -1 || (*node).key == param_1 {
            if index == param_2 {
                return (*node).value;
            }
            index += 1;
        }
        node = (*node).next;
    }
    0
}

/// `moneyreg:00403b3e` — scansione `strrchr` DBCS; il risultato e' scartato
/// dal decompilato, quindi la funzione non ha valore di ritorno.
pub unsafe fn fn_00403b3e(param_1: *const u8, param_2: u32) {
    let state = dbcs_state();
    if !state.dbcs {
        let mut cursor = param_1;
        while *cursor != 0 {
            cursor = cursor.add(1);
        }
        return;
    }

    let mut cursor = param_1;
    let mut last: *const u8 = std::ptr::null();
    loop {
        let first = *cursor;
        if first == 0 {
            break;
        }
        if state.table[first as usize + 1] & 4 == 0 {
            if param_2 == u32::from(first) {
                last = cursor;
            }
            cursor = cursor.add(1);
        } else {
            let second = *cursor.add(1);
            if second == 0 {
                break;
            }
            if param_2 == ((u32::from(first) << 8) | u32::from(second)) {
                last = cursor;
            }
            cursor = cursor.add(2);
        }
    }
    let _ = last;
}

/// `moneyreg:00403c2f` — separa unita', percorso, nome e estensione.
pub unsafe fn fn_00403c2f(
    mut param_1: *const u8,
    param_2: *mut u8,
    param_3: *mut u8,
    param_4: *mut u8,
    param_5: *mut u8,
) {
    let mut dot: *const u8 = std::ptr::null();
    let length = fn_004060f0(param_1);
    if length == 0 || *param_1.add(1) != b':' {
        if !param_2.is_null() {
            *param_2 = 0;
        }
    } else {
        if !param_2.is_null() {
            fn_00402dec(param_2, param_1, 2);
            *param_2.add(2) = 0;
        }
        param_1 = param_1.add(2);
    }

    let state = *dbcs_state();
    let mut separator: *const u8 = std::ptr::null();
    let mut cursor = param_1;
    if *param_1 != 0 {
        loop {
            let first = *cursor;
            if state.table[first as usize + 1] & 4 == 0 {
                if first == b'/' || first == b'\\' {
                    separator = cursor.add(1);
                } else if first == b'.' {
                    dot = cursor;
                }
            } else {
                cursor = cursor.add(1);
            }
            cursor = cursor.add(1);
            if *cursor == 0 {
                break;
            }
        }
    }

    if separator.is_null() {
        separator = param_1;
        if !param_3.is_null() {
            *param_3 = 0;
        }
    } else if !param_3.is_null() {
        let mut count = (separator as usize - param_1 as usize) as u32;
        if count > 0xfe {
            count = 0xff;
        }
        fn_00402dec(param_3, param_1, count);
        *param_3.add(count as usize) = 0;
    }

    if dot.is_null() || dot < separator {
        if !param_4.is_null() {
            let mut count = (cursor as usize - separator as usize) as u32;
            if count >= 0xff {
                count = 0xff;
            }
            fn_00402dec(param_4, separator, count);
            *param_4.add(count as usize) = 0;
        }
        if !param_5.is_null() {
            *param_5 = 0;
        }
    } else {
        if !param_4.is_null() {
            let mut count = (dot as usize - separator as usize) as u32;
            if count > 0xfe {
                count = 0xff;
            }
            fn_00402dec(param_4, separator, count);
            *param_4.add(count as usize) = 0;
        }
        if !param_5.is_null() {
            let mut count = (cursor as usize - dot as usize) as u32;
            if count >= 0xff {
                count = 0xff;
            }
            fn_00402dec(param_5, dot, count);
            *param_5.add(count as usize) = 0;
        }
    }
}

/// `moneyreg:00403f10` — `strcmp` byte a byte.
pub unsafe fn fn_00403f10(left: *const u8, right: *const u8) -> i32 {
    let mut a = left;
    let mut b = right;
    while *a != 0 && *a == *b {
        a = a.add(1);
        b = b.add(1);
    }
    if *a < *b { -1 } else if *a > *b { 1 } else { 0 }
}

/// `moneyreg:004046d0` — `strncpy`; riempie il resto con NUL.
pub unsafe fn fn_004046d0(dest: *mut u8, source: *const u8, count: usize) -> *mut u8 {
    strncpy_bytes(dest, source, count);
    dest
}

/// `moneyreg:00405100` — `strchr`.
pub unsafe fn fn_00405100(text: *const u8, value: i32) -> *const u8 {
    let target = value as u8;
    let mut cursor = text;
    loop {
        if *cursor == target {
            return cursor;
        }
        if *cursor == 0 {
            return std::ptr::null();
        }
        cursor = cursor.add(1);
    }
}

/// `moneyreg:004055f0` — primo carattere di `param_1` presente nell'insieme
/// descritto da `param_2`.
pub unsafe fn fn_004055f0(param_1: *const u8, param_2: *const u8) -> *const u8 {
    let mut set = [0u8; 32];
    let mut source = param_2;
    while *source != 0 {
        let value = *source;
        set[(value >> 3) as usize] |= 1 << (value & 7);
        source = source.add(1);
    }
    let mut cursor = param_1;
    loop {
        let value = *cursor;
        if value == 0 {
            return std::ptr::null();
        }
        if set[(value >> 3) as usize] >> (value & 7) & 1 != 0 {
            return cursor;
        }
        cursor = cursor.add(1);
    }
}

/// `moneyreg:00406080` — `strrchr`.
pub unsafe fn fn_00406080(text: *const u8, value: i32) -> *const u8 {
    let target = value as u8;
    let mut last: *const u8 = std::ptr::null();
    let mut cursor = text;
    loop {
        if *cursor == target {
            last = cursor;
        }
        if *cursor == 0 {
            return last;
        }
        cursor = cursor.add(1);
    }
}

/// `moneyreg:004060f0` — `strlen`.
pub unsafe fn fn_004060f0(text: *const u8) -> usize {
    let mut cursor = text;
    while *cursor != 0 {
        cursor = cursor.add(1);
    }
    cursor.offset_from(text) as usize
}

/// `moneyreg:00408310` — `__aulldiv`: (param_2:param_1) / (param_4:param_3).
pub fn fn_00408310(param_1: u32, param_2: u32, param_3: u32, param_4: u32) -> u64 {
    let numerator = (u64::from(param_2) << 32) | u64::from(param_1);
    let denominator = (u64::from(param_4) << 32) | u64::from(param_3);
    numerator / denominator
}

/// `moneyreg:00408380` — `__aullrem`: resto della divisione a 64 bit.
pub fn fn_00408380(param_1: u32, param_2: u32, param_3: u32, param_4: u32) -> u64 {
    let numerator = (u64::from(param_2) << 32) | u64::from(param_1);
    let denominator = (u64::from(param_4) << 32) | u64::from(param_3);
    numerator % denominator
}

/// `moneyreg:00408400` — `memset`.
pub unsafe fn fn_00408400(dest: *mut u8, value: i32, size: usize) -> *mut u8 {
    let byte = value as u8;
    let mut index = 0usize;
    while index < size {
        *dest.add(index) = byte;
        index += 1;
    }
    dest
}

/// `moneyreg:00408880` — `strcpy`.
pub unsafe fn fn_00408880(dest: *mut u8, source: *const u8) -> *mut u8 {
    let mut index = 0usize;
    loop {
        let value = *source.add(index);
        *dest.add(index) = value;
        if value == 0 {
            return dest;
        }
        index += 1;
    }
}

/// `moneyreg:00408890` — `strcat`.
pub unsafe fn fn_00408890(dest: *mut u8, source: *const u8) -> *mut u8 {
    let base = fn_004060f0(dest);
    fn_00408880(dest.add(base), source);
    dest
}

#[derive(Clone, Copy)]
struct D020State {
    count: u32,
    blocks: [usize; 8],
}

static D020_STATE: Mutex<D020State> = Mutex::new(D020State {
    count: 0,
    blocks: [0; 8],
});

fn d020_state() -> MutexGuard<'static, D020State> {
    match D020_STATE.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

static DAT_0040BE24: AtomicU32 = AtomicU32::new(0);
static DAT_0040BE28: AtomicU32 = AtomicU32::new(0);

/// `moneyreg:004081c0` — bit 0x40 della tabella `DAT_0040d020`.
pub fn fn_004081c0(param_1: u32) -> u8 {
    let state = d020_state();
    if state.count <= param_1 {
        return 0;
    }
    let block = state.blocks[(param_1 >> 5) as usize];
    if block == 0 {
        return 0;
    }
    let address = block + 4 + (param_1 as usize & 0x1f) * 8;
    unsafe { *(address as *const u8) & 0x40 }
}

/// `moneyreg:004089f9` — selezione del codice di errore dai codici Win32.
pub fn fn_004089f9(param_1: u32) {
    DAT_0040BE28.store(param_1, Ordering::Relaxed);
    for pair in DAT_0040BBA0.chunks_exact(2) {
        if pair[0] == param_1 {
            DAT_0040BE24.store(pair[1], Ordering::Relaxed);
            return;
        }
    }
    if param_1 > 0x12 && param_1 < 0x25 {
        DAT_0040BE24.store(0xd, Ordering::Relaxed);
    } else if param_1 < 0xbc || param_1 > 0xca {
        DAT_0040BE24.store(0x16, Ordering::Relaxed);
    } else {
        DAT_0040BE24.store(8, Ordering::Relaxed);
    }
}

/// `moneyreg:00408be6` — valore associato a un handle della tabella D020.
pub fn fn_00408be6(param_1: u32) -> u32 {
    let state = d020_state();
    if state.count > param_1 {
        let block = state.blocks[(param_1 >> 5) as usize];
        if block != 0 {
            let address = block + (param_1 as usize & 0x1f) * 8;
            if unsafe { *(address as *const u8) & 1 } != 0 {
                return unsafe { *(address as *const u32) };
            }
        }
    }
    DAT_0040BE28.store(0, Ordering::Relaxed);
    DAT_0040BE24.store(9, Ordering::Relaxed);
    0xffff_ffff
}

#[derive(Clone, Copy)]
struct AllocState {
    base: usize,
    count: u32,
}

static ALLOC_STATE: Mutex<AllocState> = Mutex::new(AllocState { base: 0, count: 0 });

/// `moneyreg:00406ca0` — cerca un blocco da 0x100000 byte nella tabella
/// allocatore. Lo stato e' esplicito e parte vuoto, come la BSS originale.
pub fn fn_00406ca0(param_1: i32) -> usize {
    let state = match ALLOC_STATE.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    if state.base == 0 {
        return 0;
    }
    let end = state.base + state.count as usize * 0x14;
    let mut cursor = state.base;
    while cursor < end {
        let block = unsafe { *((cursor + 0xc) as *const i32) };
        if (param_1.wrapping_sub(block) as u32) < 0x100000 {
            return cursor;
        }
        cursor += 0x14;
    }
    0
}
