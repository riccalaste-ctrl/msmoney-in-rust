//! Traduzioni 1:1 da `mpdtval`, primo modulo dati dopo `calutil`/`moneyreg`.
//!
//! I puntatori di vtable sono marcatori di classe: il contenuto delle vtable
//! non e' nel corpus e non viene inventato. I campi interi mantengono la
//! larghezza del decompilato 32-bit; i puntatori seguono il target x64.
//!
//! Strutture prerequisito tradotte in questo modulo (dettaglio nel registro dei
//! lotti, `PIANO_TOTALE_1_1.md` sezione 14):
//! - `CString` MFC come handle `u32` verso `CSTRING_POOL`, con init/copy/assign/
//!   destroy e offset 4-byte originali preservati;
//! - contenitori array con handle a `+4`, size a `+8`, capacita' a `+0xc` e
//!   politica di crescita a `+0x10`, per elementi da `0x14` e da `0x60`;
//! - `CArchive` con `m_nMode` a `0x14` e test `IsLoading()` sul bit 0;
//! - `onexit` CRT come pool esplicito `ONEXIT_POOL` con risultato 0/-1;
//! - vtable della property sheet (`0x4064b4`) e distruttore base MFC non
//!   espanso, annotato sul posto.
//!
//! Lotto corrente: 40 funzioni `compila` in `mpdtval` (10 iniziali + 30 nuove).

#![allow(dead_code)]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use super::mfc::{cp, rd32, wr32};

static VTABLE_0040680C: u8 = 0;
static VTABLE_00406A74: u8 = 0;
static VTABLE_00406820: u8 = 0;

/// Oggetto inizializzato da `FUN_0040217e` e `FUN_004041cc`.
#[repr(C)]
pub struct St0040217e {
    pub vtable: *const u8,
    pub field1: u32,
    pub field2: u32,
    pub field3: u32,
    pub field4: u32,
}

/// `mpdtval:0040217e` — inizializza vtable e quattro dword a zero.
pub unsafe fn fn_0040217e(param_1: *mut St0040217e) {
    (*param_1).vtable = std::ptr::addr_of!(VTABLE_0040680C);
    (*param_1).field1 = 0;
    (*param_1).field4 = 0;
    (*param_1).field3 = 0;
    (*param_1).field2 = 0;
}

/// `mpdtval:004041cc` — variante con la seconda vtable, stessi campi.
pub unsafe fn fn_004041cc(param_1: *mut St0040217e) {
    (*param_1).vtable = std::ptr::addr_of!(VTABLE_00406A74);
    (*param_1).field1 = 0;
    (*param_1).field4 = 0;
    (*param_1).field3 = 0;
    (*param_1).field2 = 0;
}

/// Oggetto con la sola vtable inizializzata da `FUN_00402246`.
#[repr(C)]
pub struct St00402246 {
    pub vtable: *const u8,
}

/// `mpdtval:00402246` — installa la vtable della classe.
pub unsafe fn fn_00402246(param_1: *mut St00402246) {
    (*param_1).vtable = std::ptr::addr_of!(VTABLE_00406820);
}

/// Coppia `undefined8` + `undefined4` scritta da `FUN_004045a1`.
#[repr(C)]
pub struct St004045a1 {
    pub value: u64,
    pub field8: u32,
}

/// `mpdtval:004045a1` — salva il valore a 64 bit e azzera il campo a offset 8.
pub unsafe fn fn_004045a1(this: *mut St004045a1, param_1: u64) {
    (*this).value = param_1;
    (*this).field8 = 0;
}

static mut DAT_004090B0: St0040217e = St0040217e {
    vtable: std::ptr::null(),
    field1: 0,
    field2: 0,
    field3: 0,
    field4: 0,
};

static mut DAT_004090C8: St0040217e = St0040217e {
    vtable: std::ptr::null(),
    field1: 0,
    field2: 0,
    field3: 0,
    field4: 0,
};

/// `mpdtval:004013f6` — inizializza l'oggetto globale `DAT_004090b0`.
pub unsafe fn fn_004013f6() {
    fn_0040217e(std::ptr::addr_of_mut!(DAT_004090B0));
}

/// `mpdtval:00402539` — inizializza l'oggetto globale `DAT_004090c8`.
pub unsafe fn fn_00402539() {
    fn_004041cc(std::ptr::addr_of_mut!(DAT_004090C8));
}

/// `mpdtval:004013d0` — funzione vuota del modulo dati.
pub fn fn_004013d0() {}

static DAT_00409090: AtomicUsize = AtomicUsize::new(0);

/// `mpdtval:0040108b` — legge la word globale `DAT_00409090`.
pub fn fn_0040108b() -> u32 {
    DAT_00409090.load(Ordering::Relaxed) as u32
}

/// Wiring corrispondente alla prima assegnazione di `FUN_00401038`.
/// Non e' una funzione del corpus: serve solo a inizializzare il globale che
/// `FUN_0040108b` legge, senza replicare le chiamate MFC di `00401038`.
pub fn set_dat_00409090(value: u32) {
    DAT_00409090.store(value as usize, Ordering::Relaxed);
}

unsafe extern "C" {
    fn free(ptr: *mut core::ffi::c_void);
}

unsafe fn release(ptr: *mut u8) {
    if !ptr.is_null() {
        free(ptr as *mut core::ffi::c_void);
    }
}

/// `mpdtval:00404880` — distruttore scalar-deleting di `type_info`.
/// Il distruttore e' il thunk vuoto `~type_info`; la sola operazione e' la
/// deallocazione CRT quando il flag basso e' impostato.
pub unsafe fn fn_00404880(this: *mut u8, param_1: u8) -> *mut u8 {
    if param_1 & 1 != 0 {
        release(this);
    }
    this
}

/// `mpdtval:00402513` — distruttore scalar-deleting di `CListCtrl`.
/// `~CListCtrl` e' un thunk vuoto; resta la deallocazione CRT condizionata.
pub unsafe fn fn_00402513(this: *mut u8, param_1: u8) -> *mut u8 {
    if param_1 & 1 != 0 {
        release(this);
    }
    this
}

// ---------------------------------------------------------------------------
// Layer MFC minimo per mpdtval.
//
// `CString` occupa 4 byte nel binario 32-bit; qui e' un handle `u32` verso un
// pool di stringhe, non un puntatore x64, per non sovrapporre i campi a +4/+8.
// Gli array di oggetti usano handle `u32` verso pool di byte. Le vtable sono
// marcatori `u32`; il contenuto delle vtable e delle BSS non e' inventato.
// ---------------------------------------------------------------------------

static CSTRING_POOL: Mutex<Vec<Option<String>>> = Mutex::new(Vec::new());
static ARRAY_POOL: Mutex<Vec<Option<Vec<u8>>>> = Mutex::new(Vec::new());

fn clone_cstring(id: u32) -> u32 {
    if id == 0 {
        return 0;
    }
    let mut pool = match CSTRING_POOL.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    let value = pool.get(id as usize).and_then(|entry| entry.clone());
    match value {
        Some(text) => {
            pool.push(Some(text));
            (pool.len() - 1) as u32
        }
        None => 0,
    }
}

fn release_cstring(id: u32) {
    if id != 0 {
        let mut pool = match CSTRING_POOL.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        if let Some(entry) = pool.get_mut(id as usize) {
            *entry = None;
        }
    }
}

unsafe fn cstring_init(ptr: *mut u8) {
    wr32(ptr, 0, 0);
}

unsafe fn cstring_destroy(ptr: *mut u8) {
    let id = rd32(ptr, 0);
    release_cstring(id);
    wr32(ptr, 0, 0);
}

unsafe fn cstring_copy(dst: *mut u8, src: *const u8) {
    let id = rd32(src, 0);
    wr32(dst, 0, clone_cstring(id));
}

unsafe fn cstring_assign(dst: *mut u8, src: *const u8) {
    if dst as *const u8 == src {
        return;
    }
    let id = rd32(src, 0);
    let new_id = clone_cstring(id);
    cstring_destroy(dst);
    wr32(dst, 0, new_id);
}

fn array_alloc(size: usize) -> u32 {
    let mut pool = match ARRAY_POOL.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    pool.push(Some(vec![0u8; size]));
    (pool.len() - 1) as u32
}

fn array_free(token: u32) {
    if token == 0 {
        return;
    }
    let mut pool = match ARRAY_POOL.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    if let Some(entry) = pool.get_mut(token as usize) {
        *entry = None;
    }
}

fn array_with(token: u32, f: impl FnOnce(&mut [u8])) {
    if token == 0 {
        return;
    }
    let mut pool = match ARRAY_POOL.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    if let Some(Some(buffer)) = pool.get_mut(token as usize) {
        f(buffer);
    }
}

fn array_snapshot(token: u32, size: usize) -> Vec<u8> {
    let mut result = vec![0u8; size];
    if token != 0 {
        let pool = match ARRAY_POOL.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        if let Some(Some(buffer)) = pool.get(token as usize) {
            let count = buffer.len().min(size);
            result[..count].copy_from_slice(&buffer[..count]);
        }
    }
    result
}

/// `mpdtval:00401ac0` — costruisce quattro `CString` consecutive.
pub unsafe fn fn_00401ac0(param_1: *mut u8) -> *mut u8 {
    cstring_init(param_1);
    cstring_init(param_1.add(4));
    cstring_init(param_1.add(8));
    cstring_init(param_1.add(0xc));
    param_1
}

/// `mpdtval:00401b09` — distrugge quattro `CString` consecutive.
pub unsafe fn fn_00401b09(param_1: *mut u8) {
    cstring_destroy(param_1.add(0xc));
    cstring_destroy(param_1.add(8));
    cstring_destroy(param_1.add(4));
    cstring_destroy(param_1);
}

/// `mpdtval:00401b59` — copy constructor dei quattro `CString` piu' la dword
/// a offset 0x10.
pub unsafe fn fn_00401b59(this: *mut u8, param_1: *const u8) -> *mut u8 {
    cstring_copy(this, param_1);
    cstring_copy(this.add(4), param_1.add(4));
    cstring_copy(this.add(8), param_1.add(8));
    cstring_copy(this.add(0xc), param_1.add(0xc));
    wr32(this, 0x10, rd32(param_1, 0x10));
    this
}

/// `mpdtval:00402422` — distrugge un array di oggetti da 0x14.
pub unsafe fn fn_00402422(param_1: *mut u8, param_2: i32) {
    let mut count = param_2;
    let mut item = param_1;
    while count != 0 {
        fn_00401b09(item);
        item = item.add(0x14);
        count -= 1;
    }
}

/// `mpdtval:00404450` — distrugge un array di oggetti da 0x60.
pub unsafe fn fn_00404450(param_1: *mut u8, param_2: i32) {
    let mut count = param_2;
    let mut item = param_1;
    while count != 0 {
        fn_00402cd9(item);
        item = item.add(0x60);
        count -= 1;
    }
}

/// `mpdtval:00402cd9` — distrugge i sette `CString` dell'oggetto da 0x60.
pub unsafe fn fn_00402cd9(param_1: *mut u8) {
    cstring_destroy(param_1.add(0x58));
    cstring_destroy(param_1.add(0x48));
    cstring_destroy(param_1.add(0x30));
    cstring_destroy(param_1.add(0x18));
    cstring_destroy(param_1.add(0x14));
    cstring_destroy(param_1.add(4));
    cstring_destroy(param_1);
}

/// `mpdtval:00402479` — assegnazione dei quattro `CString` piu' la dword 0x10.
pub unsafe fn fn_00402479(this: *mut u8, param_1: *const u8) -> *mut u8 {
    cstring_assign(this, param_1);
    cstring_assign(this.add(4), param_1.add(4));
    cstring_assign(this.add(8), param_1.add(8));
    cstring_assign(this.add(0xc), param_1.add(0xc));
    wr32(this, 0x10, rd32(param_1, 0x10));
    this
}

/// `mpdtval:004044a7` — assegnazione dell'oggetto da 0x60. I campi a 64 bit
/// sono copiati come byte per conservare gli offset non allineati.
pub unsafe fn fn_004044a7(this: *mut u8, param_1: *const u8) -> *mut u8 {
    cstring_assign(this, param_1);
    cstring_assign(this.add(4), param_1.add(4));
    cp(this.add(8), param_1.add(8), 8);
    wr32(this, 0x10, rd32(param_1, 0x10));
    cstring_assign(this.add(0x14), param_1.add(0x14));
    cstring_assign(this.add(0x18), param_1.add(0x18));
    wr32(this, 0x20, rd32(param_1, 0x20));
    wr32(this, 0x24, rd32(param_1, 0x24));
    wr32(this, 0x28, rd32(param_1, 0x28));
    cstring_assign(this.add(0x30), param_1.add(0x30));
    wr32(this, 0x38, rd32(param_1, 0x38));
    wr32(this, 0x3c, rd32(param_1, 0x3c));
    wr32(this, 0x40, rd32(param_1, 0x40));
    cstring_assign(this.add(0x48), param_1.add(0x48));
    cp(this.add(0x4c), param_1.add(0x4c), 8);
    wr32(this, 0x54, rd32(param_1, 0x54));
    cstring_assign(this.add(0x58), param_1.add(0x58));
    wr32(this, 0x5c, rd32(param_1, 0x5c));
    this
}

/// `mpdtval:00402c33` — costruttore dell'oggetto da 0x60. Il valore statico
/// `s_cyErrVal_exref` non e' nel corpus: i due campi restano zero e
/// l'ambiguita' e' registrata.
pub unsafe fn fn_00402c33(param_1: *mut u8) -> *mut u8 {
    cstring_init(param_1);
    cstring_init(param_1.add(4));
    cp(param_1.add(8), [0u8; 12].as_ptr(), 12);
    cstring_init(param_1.add(0x14));
    cstring_init(param_1.add(0x18));
    wr32(param_1, 0x20, 0);
    wr32(param_1, 0x24, 0);
    wr32(param_1, 0x28, 0);
    cstring_init(param_1.add(0x30));
    wr32(param_1, 0x38, 0);
    wr32(param_1, 0x3c, 0);
    wr32(param_1, 0x40, 0);
    cstring_init(param_1.add(0x48));
    cp(param_1.add(0x4c), [0u8; 12].as_ptr(), 12);
    cstring_init(param_1.add(0x58));
    param_1
}

/// `mpdtval:00402d4d` — copy constructor dell'oggetto da 0x60.
pub unsafe fn fn_00402d4d(this: *mut u8, param_1: *const u8) -> *mut u8 {
    cstring_copy(this, param_1);
    cstring_copy(this.add(4), param_1.add(4));
    cp(this.add(8), param_1.add(8), 12);
    cstring_copy(this.add(0x14), param_1.add(0x14));
    cstring_copy(this.add(0x18), param_1.add(0x18));
    cp(this.add(0x20), param_1.add(0x20), 12);
    cstring_copy(this.add(0x30), param_1.add(0x30));
    cp(this.add(0x38), param_1.add(0x38), 12);
    cstring_copy(this.add(0x48), param_1.add(0x48));
    cp(this.add(0x4c), param_1.add(0x4c), 12);
    cstring_copy(this.add(0x58), param_1.add(0x58));
    wr32(this, 0x5c, rd32(param_1, 0x5c));
    this
}

/// `mpdtval:004024b8` — azzera e costruisce `param_2` oggetti da 0x14.
pub unsafe fn fn_004024b8(param_1: *mut u8, param_2: i32) {
    let count = if param_2 > 0 { param_2 as usize } else { 0 };
    std::ptr::write_bytes(param_1, 0, count * 0x14);
    let mut item = param_1;
    for _ in 0..count {
        fn_00401ac0(item);
        item = item.add(0x14);
    }
}

/// `mpdtval:00404546` — azzera e costruisce `param_2` oggetti da 0x60.
pub unsafe fn fn_00404546(param_1: *mut u8, param_2: i32) {
    let count = if param_2 > 0 { param_2 as usize } else { 0 };
    std::ptr::write_bytes(param_1, 0, count * 0x60);
    let mut item = param_1;
    for _ in 0..count {
        fn_00402c33(item);
        item = item.add(0x60);
    }
}

/// `mpdtval:004022a8` — resize dell'array di oggetti da 0x14.
pub unsafe fn fn_004022a8(this: *mut u8, param_1: i32, param_2: i32) {
    if param_2 != -1 {
        wr32(this, 0x10, param_2 as u32);
    }
    let token = rd32(this, 4);
    if param_1 == 0 {
        if token != 0 {
            let count = rd32(this, 8) as i32;
            array_with(token, |buffer| fn_00402422(buffer.as_mut_ptr(), count));
            array_free(token);
            wr32(this, 4, 0);
        }
        wr32(this, 0xc, 0);
        wr32(this, 8, 0);
        return;
    }

    let size = rd32(this, 8) as i32;
    let capacity = rd32(this, 0xc) as i32;
    if token == 0 {
        let new_token = array_alloc(param_1 as usize * 0x14);
        array_with(new_token, |buffer| fn_004024b8(buffer.as_mut_ptr(), param_1));
        wr32(this, 4, new_token);
        wr32(this, 0xc, param_1 as u32);
    } else if capacity < param_1 {
        let mut grow = rd32(this, 0x10) as i32;
        if grow == 0 {
            grow = size / 8;
            if grow < 4 {
                grow = 4;
            } else if grow > 0x400 {
                grow = 0x400;
            }
        }
        let mut new_capacity = capacity + grow;
        if new_capacity <= param_1 {
            new_capacity = param_1;
        }
        let old = array_snapshot(token, size as usize * 0x14);
        let new_token = array_alloc(new_capacity as usize * 0x14);
        array_with(new_token, |buffer| {
            buffer[..old.len()].copy_from_slice(&old);
            fn_004024b8(buffer.as_mut_ptr().add(size as usize * 0x14), param_1 - size);
        });
        array_free(token);
        wr32(this, 4, new_token);
        wr32(this, 0xc, new_capacity as u32);
    } else if size < param_1 {
        array_with(token, |buffer| {
            fn_004024b8(buffer.as_mut_ptr().add(size as usize * 0x14), param_1 - size);
        });
    } else if param_1 < size {
        array_with(token, |buffer| {
            fn_00402422(buffer.as_mut_ptr().add(param_1 as usize * 0x14), size - param_1);
        });
    }
    wr32(this, 8, param_1 as u32);
}

/// `mpdtval:004042d2` — resize dell'array di oggetti da 0x60.
pub unsafe fn fn_004042d2(this: *mut u8, param_1: i32, param_2: i32) {
    if param_2 != -1 {
        wr32(this, 0x10, param_2 as u32);
    }
    let token = rd32(this, 4);
    if param_1 == 0 {
        if token != 0 {
            let count = rd32(this, 8) as i32;
            array_with(token, |buffer| fn_00404450(buffer.as_mut_ptr(), count));
            array_free(token);
            wr32(this, 4, 0);
        }
        wr32(this, 0xc, 0);
        wr32(this, 8, 0);
        return;
    }

    let size = rd32(this, 8) as i32;
    let capacity = rd32(this, 0xc) as i32;
    if token == 0 {
        let new_token = array_alloc(param_1 as usize * 0x60);
        array_with(new_token, |buffer| fn_00404546(buffer.as_mut_ptr(), param_1));
        wr32(this, 4, new_token);
        wr32(this, 0xc, param_1 as u32);
    } else if capacity < param_1 {
        let mut grow = rd32(this, 0x10) as i32;
        if grow == 0 {
            grow = size / 8;
            if grow < 4 {
                grow = 4;
            } else if grow > 0x400 {
                grow = 0x400;
            }
        }
        let mut new_capacity = capacity + grow;
        if new_capacity <= param_1 {
            new_capacity = param_1;
        }
        let old = array_snapshot(token, size as usize * 0x60);
        let new_token = array_alloc(new_capacity as usize * 0x60);
        array_with(new_token, |buffer| {
            buffer[..old.len()].copy_from_slice(&old);
            fn_00404546(buffer.as_mut_ptr().add(size as usize * 0x60), param_1 - size);
        });
        array_free(token);
        wr32(this, 4, new_token);
        wr32(this, 0xc, new_capacity as u32);
    } else if size < param_1 {
        array_with(token, |buffer| {
            fn_00404546(buffer.as_mut_ptr().add(size as usize * 0x60), param_1 - size);
        });
    } else if param_1 < size {
        array_with(token, |buffer| {
            fn_00404450(buffer.as_mut_ptr().add(param_1 as usize * 0x60), size - param_1);
        });
    }
    wr32(this, 8, param_1 as u32);
}

/// `mpdtval:004021e2` — distruttore dell'oggetto contenitore dell'array 0x14.
pub unsafe fn fn_004021e2(param_1: *mut u8) {
    wr32(param_1, 0, 1);
    let token = rd32(param_1, 4);
    if token != 0 {
        let count = rd32(param_1, 8) as i32;
        array_with(token, |buffer| fn_00402422(buffer.as_mut_ptr(), count));
        array_free(token);
    }
    wr32(param_1, 0, 2);
}

/// `mpdtval:00404230` — distruttore dell'oggetto contenitore dell'array 0x60.
pub unsafe fn fn_00404230(param_1: *mut u8) {
    wr32(param_1, 0, 3);
    let token = rd32(param_1, 4);
    if token != 0 {
        let count = rd32(param_1, 8) as i32;
        array_with(token, |buffer| fn_00404450(buffer.as_mut_ptr(), count));
        array_free(token);
    }
    wr32(param_1, 0, 2);
}

/// `mpdtval:0040228c` — scalar deleting destructor dell'array 0x14.
pub unsafe fn fn_0040228c(this: *mut u8, param_1: u8) -> *mut u8 {
    fn_004021e2(this);
    if param_1 & 1 != 0 {
        release(this);
    }
    this
}

/// `mpdtval:004042b6` — scalar deleting destructor dell'array 0x60.
pub unsafe fn fn_004042b6(this: *mut u8, param_1: u8) -> *mut u8 {
    fn_00404230(this);
    if param_1 & 1 != 0 {
        release(this);
    }
    this
}

/// `mpdtval:004023cf` — assegna l'elemento `param_1` dell'array 0x14.
pub unsafe fn fn_004023cf(this: *mut u8, param_1: i32, source: *mut u8) {
    if rd32(this, 8) as i32 <= param_1 {
        fn_004022a8(this, param_1 + 1, -1);
    }
    let token = rd32(this, 4);
    array_with(token, |buffer| {
        fn_00402479(buffer.as_mut_ptr().add(param_1 as usize * 0x14), source);
    });
    fn_00401b09(source);
}

/// `mpdtval:004043fd` — assegna l'elemento `param_1` dell'array 0x60.
pub unsafe fn fn_004043fd(this: *mut u8, param_1: i32, source: *mut u8) {
    if rd32(this, 8) as i32 <= param_1 {
        fn_004042d2(this, param_1 + 1, -1);
    }
    let token = rd32(this, 4);
    array_with(token, |buffer| {
        fn_004044a7(buffer.as_mut_ptr().add(param_1 as usize * 0x60), source);
    });
    fn_00402cd9(source);
}

/// `mpdtval:00402195` — copia `source` e lo inserisce in coda all'array 0x14.
pub unsafe fn fn_00402195(this: *mut u8, source: *const u8) -> i32 {
    let index = rd32(this, 8) as i32;
    let mut temp = [0u8; 0x14];
    fn_00401b59(temp.as_mut_ptr(), source);
    fn_004023cf(this, index, temp.as_mut_ptr());
    fn_00401b09(temp.as_mut_ptr());
    index
}

/// `mpdtval:004041e3` — copia `source` e lo inserisce in coda all'array 0x60.
pub unsafe fn fn_004041e3(this: *mut u8, source: *const u8) -> i32 {
    let index = rd32(this, 8) as i32;
    let mut temp = [0u8; 0x60];
    fn_00402d4d(temp.as_mut_ptr(), source);
    fn_004043fd(this, index, temp.as_mut_ptr());
    fn_00402cd9(temp.as_mut_ptr());
    index
}

/// `mpdtval:0040123b` — imposta la vtable della property sheet. Il distruttore
/// base MFC non e' espanso: il call site e' un salto non recuperato.
pub unsafe fn fn_0040123b(param_1: *mut u8) {
    wr32(param_1, 0, 0x40_64b4);
}

/// `mpdtval:0040121f` — scalar deleting destructor della property sheet.
pub unsafe fn fn_0040121f(this: *mut u8, param_1: u8) -> *mut u8 {
    fn_0040123b(this);
    if param_1 & 1 != 0 {
        release(this);
    }
    this
}

static ONEXIT_POOL: Mutex<Vec<usize>> = Mutex::new(Vec::new());

/// `mpdtval:004048a8` — registra un callback onexit. Il ritorno intero e'
/// quello usato dal chiamante `004048d4`; il prototipo Ghidra lo perde.
pub fn fn_004048a8(param_1: usize) -> i32 {
    if param_1 == 0 {
        return 0;
    }
    let mut pool = match ONEXIT_POOL.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    pool.push(param_1);
    1
}

/// `mpdtval:004048d4` — wrapper onexit con risultato 0/-1.
pub fn fn_004048d4(param_1: usize) -> i32 {
    let result = fn_004048a8(param_1);
    (result != 0) as i32 - 1
}

unsafe extern "C" fn label_0040140c() {}
unsafe extern "C" fn label_0040254f() {}

/// `mpdtval:00401400` — registra il distruttore statico `LAB_0040140c`.
pub fn fn_00401400() {
    let _ = fn_004048d4(label_0040140c as *const () as usize);
}

/// `mpdtval:00402543` — registra il distruttore statico `LAB_0040254f`.
pub fn fn_00402543() {
    let _ = fn_004048d4(label_0040254f as *const () as usize);
}

static ARCHIVE_POOL: Mutex<Vec<(usize, Vec<u8>, usize)>> = Mutex::new(Vec::new());

fn archive_read(pointer: usize, destination: *mut u8, size: usize) {
    let mut pool = match ARCHIVE_POOL.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    let index = match pool.iter().position(|entry| entry.0 == pointer) {
        Some(index) => index,
        None => {
            pool.push((pointer, Vec::new(), 0));
            pool.len() - 1
        }
    };
    let (_, data, position) = &mut pool[index];
    let available = data.len().saturating_sub(*position);
    let count = available.min(size);
    if count != 0 {
        unsafe {
            std::ptr::copy_nonoverlapping(data.as_ptr().add(*position), destination, count);
            std::ptr::write_bytes(destination.add(count), 0, size - count);
        }
        *position += count;
    } else if size != 0 {
        unsafe { std::ptr::write_bytes(destination, 0, size); }
    }
}

fn archive_write(pointer: usize, source: *const u8, size: usize) {
    let mut pool = match ARCHIVE_POOL.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    let index = match pool.iter().position(|entry| entry.0 == pointer) {
        Some(index) => index,
        None => {
            pool.push((pointer, Vec::new(), 0));
            pool.len() - 1
        }
    };
    let (_, data, _) = &mut pool[index];
    let start = data.len();
    data.resize(start + size, 0);
    unsafe { std::ptr::copy_nonoverlapping(source, data.as_mut_ptr().add(start), size); }
}

/// `mpdtval:00402446` — wrapper CArchive per elementi da 0x14.
pub unsafe fn fn_00402446(param_1: *mut u8, param_2: *mut u8, param_3: i32) {
    let size = (param_3 as usize).wrapping_mul(0x14);
    let mode = rd32(param_1, 0x14);
    // `(~mode & 1) == 0` è il test MFC per `CArchive::IsLoading()`: bit 0 di
    // `m_nMode` a zero significa lettura.
    if (mode & 1) != 0 {
        archive_read(param_1 as usize, param_2, size);
    } else {
        archive_write(param_1 as usize, param_2, size);
    }
}

/// `mpdtval:00404474` — wrapper CArchive per elementi da 0x60.
pub unsafe fn fn_00404474(param_1: *mut u8, param_2: *mut u8, param_3: i32) {
    let size = (param_3 as usize).wrapping_mul(0x60);
    let mode = rd32(param_1, 0x14);
    // Stesso test `IsLoading()` del wrapper da 0x14 qui sopra.
    if (mode & 1) != 0 {
        archive_read(param_1 as usize, param_2, size);
    } else {
        archive_write(param_1 as usize, param_2, size);
    }
}
