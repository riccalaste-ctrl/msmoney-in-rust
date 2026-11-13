//! Traduzioni 1:1 da `calutil`.
//!
//! Le funzioni sono nell'ordine del corpus. Le strutture rappresentano i campi
//! letti dal decompilato: i nomi sono espliciti, non offset grezzi, perché il
//! binario originale è 32-bit e il target è x64.

#![allow(dead_code)]

/// `calutil:2a73277f` — `char FUN_2a73277f(char param_1)`.
///
/// Converte una cifra esadecimale ASCII nel suo valore. Fuori dagli intervalli
/// `0-9`, `A-F`, `a-f` restituisce zero, come l'originale.
pub fn fn_2a73277f(param_1: i8) -> i8 {
    if param_1 > b'/' as i8 {
        if param_1 < b':' as i8 {
            return param_1.wrapping_sub(0x30);
        }
        if param_1 > b'@' as i8 {
            if param_1 < b'G' as i8 {
                return param_1.wrapping_sub(0x37);
            }
            if param_1 > b'`' as i8 && param_1 < b'g' as i8 {
                return param_1.wrapping_sub(0x57);
            }
        }
    }
    0
}

/// `calutil:2a733054` — `int FUN_2a733054(short *param_1)`.
///
/// Restituisce l'indice del primo carattere dopo l'ultimo separatore
/// (`\`, `/`, `:`) della stringa UTF-16 terminata da NUL. Senza separatore
/// restituisce zero.
pub unsafe fn fn_2a733054(param_1: *const u16) -> i32 {
    let mut s_var1 = *param_1;
    let mut ps_var2 = param_1;
    let mut ps_var3 = param_1;

    while s_var1 != 0 {
        s_var1 = *ps_var3;
        if s_var1 != 0 {
            ps_var3 = ps_var3.add(1);
        }
        if s_var1 == 0x5c || s_var1 == 0x2f || s_var1 == 0x3a {
            ps_var2 = ps_var3;
        }
        s_var1 = *ps_var3;
    }

    (ps_var2 as isize).wrapping_sub(param_1 as isize) as i32 >> 1
}

/// `calutil:2a733e55` — `uint FUN_2a733e55(byte param_1)`.
///
/// Espande i tre bit bassi in tre byte; i due bit alti formano la maschera.
pub fn fn_2a733e55(param_1: u8) -> u32 {
    let b_var1 = ((((param_1 as i32) << 2) as i8) >> 7) as u8 | (param_1 & 0xc0);
    let high = (((!param_1 & 1) as i32 - 1) as u8) & b_var1;
    let middle = (if param_1 & 2 != 0 { 0xff } else { 0 }) & b_var1;
    let low = (if param_1 & 4 != 0 { 0xff } else { 0 }) & b_var1;

    (u32::from(high) << 16) | (u32::from(middle) << 8) | u32::from(low)
}

/// Campi letti da `FUN_2a733e0d`: offset 4 e offset 8 dell'oggetto originale.
#[repr(C)]
pub struct St2a733e0d {
    pub field0: u32,
    pub field4: i32,
    pub field8: *const u8,
}

/// `calutil:2a733e0d` — `uint FUN_2a733e0d(void *this, int param_1, int param_2, int param_3)`.
///
/// Indicizza la tabella a due modalità: diretta quando `field4 == 0`, con
/// decodifica `2a733e55` altrimenti. Gli interi sono a 32 bit e l'aritmetica
/// conserva il comportamento del C, inclusi i risultati negativi usati come
/// offset.
pub unsafe fn fn_2a733e0d(
    this: *mut St2a733e0d,
    param_1: i32,
    param_2: i32,
    param_3: i32,
) -> u32 {
    let i_var1 = param_2.wrapping_add(param_1.wrapping_mul(4));

    if (*this).field4 == 0 {
        let index = param_3
            .wrapping_add(
                param_1
                    .wrapping_sub(5)
                    .wrapping_add(i_var1)
                    .wrapping_mul(5),
            )
            .wrapping_mul(2);
        (*(*this).field8.offset(index as isize) as u32) | 0x0100_0000
    } else {
        let index = (-0x31_i32).wrapping_add(
            param_3
                .wrapping_add(param_1.wrapping_add(i_var1).wrapping_mul(5))
                .wrapping_mul(2),
        );
        fn_2a733e55(*(*this).field8.offset(index as isize))
    }
}

/// Voce della mappa di `FUN_2a735750`.
#[repr(C)]
pub struct St2a735750Entry {
    pub next: *mut St2a735750Entry,
    pub field1: u32,
    pub key: u32,
    pub value: u32,
}

/// Campi letti da `FUN_2a735750`.
#[repr(C)]
pub struct St2a735750 {
    pub field0: u32,
    pub buckets: *mut *mut St2a735750Entry,
    pub bucket_count: u32,
}

/// `calutil:2a735750` — `undefined4 FUN_2a735750(void *this, uint param_1, undefined4 *param_2)`.
///
/// Cerca una chiave nella mappa a catena. Restituisce 1 e scrive il valore se
/// la trova, altrimenti 0.
pub unsafe fn fn_2a735750(
    this: *mut St2a735750,
    param_1: u32,
    param_2: *mut u32,
) -> u32 {
    if (*this).buckets.is_null() {
        return 0;
    }

    let bucket = (*this)
        .buckets
        .add(((param_1 >> 4) % (*this).bucket_count) as usize);
    let mut entry = *bucket;

    while !entry.is_null() {
        if (*entry).key == param_1 {
            *param_2 = (*entry).value;
            return 1;
        }
        entry = (*entry).next;
    }

    0
}

/// `calutil:2a732ce3` — `void FUN_2a732ce3(int *param_1)`.
///
/// Rilascia l'oggetto COM puntato da `param_1`, chiamando lo slot 2 della
/// vtable. Nel binario 32-bit lo slot è a `+8`; qui si usa l'indice logico,
/// perché su x64 ogni voce occupa 8 byte.
pub unsafe fn fn_2a732ce3(param_1: *mut *mut ComObject) {
    let object = *param_1;
    if !object.is_null() {
        let vtable = (*object).vtable;
        let release: ComReleaseFn = std::mem::transmute(*vtable.add(2));
        release(object);
    }
}

/// `calutil:2a732e23` — `void FUN_2a732e23(int *param_1)`.
///
/// Seconda copia decompilata della stessa release COM; resta una funzione
/// separata per rispettare il rapporto 1:1 del corpus.
pub unsafe fn fn_2a732e23(param_1: *mut *mut ComObject) {
    let object = *param_1;
    if !object.is_null() {
        let vtable = (*object).vtable;
        let release: ComReleaseFn = std::mem::transmute(*vtable.add(2));
        release(object);
    }
}

/// Oggetto COM minimo: la vtable è il primo campo.
#[repr(C)]
pub struct ComObject {
    pub vtable: *const usize,
}

/// Firma della funzione di release nello slot 2.
pub type ComReleaseFn = unsafe extern "system" fn(*mut ComObject) -> u32;

/// Campi letti da `FUN_2a7348c1`, `FUN_2a7348c5` e `FUN_2a7348ca`.
#[repr(C)]
pub struct St2a7348ca {
    pub field0: u32,
    pub field4: u32,
    pub data: *mut u32,
    pub count: i32,
}

/// `calutil:2a7348c1` — `undefined4 FUN_2a7348c1(int param_1)`.
pub unsafe fn fn_2a7348c1(param_1: *const St2a7348ca) -> u32 {
    (*param_1).count as u32
}

/// `calutil:2a7348c5` — `int FUN_2a7348c5(int param_1)`.
pub unsafe fn fn_2a7348c5(param_1: *const St2a7348ca) -> i32 {
    (*param_1).count.wrapping_sub(1)
}

/// `calutil:2a7348ca` — `undefined4 FUN_2a7348ca(void *this, int param_1)`.
///
/// Accesso all'array senza controllo dei limiti, come l'originale.
pub unsafe fn fn_2a7348ca(param_1: *mut St2a7348ca, index: i32) -> u32 {
    *(*param_1).data.offset(index as isize)
}

/// Oggetto con l'array incorporato a offset `0x28`.
#[repr(C)]
pub struct St2a735696 {
    pub prefix: [u8; 0x28],
    pub array: St2a7348ca,
}

/// `calutil:2a735696` — `undefined4 FUN_2a735696(void *this, int param_1, undefined4 *param_2)`.
///
/// Indice negativo: `0x80070057` (`E_INVALIDARG`) senza toccare l'uscita.
/// Altrimenti copia il valore e restituisce 0.
pub unsafe fn fn_2a735696(
    this: *mut St2a735696,
    param_1: i32,
    param_2: *mut u32,
) -> u32 {
    if param_1 < 0 {
        0x8007_0057
    } else {
        *param_2 = fn_2a7348ca(&mut (*this).array, param_1);
        0
    }
}

/// Oggetto usato da `FUN_2a733093`: il callback di query è a offset `0x20`.
#[repr(C)]
pub struct St2a733093 {
    pub prefix: [u8; 0x20],
    pub query: unsafe extern "C" fn(u32, *const [i32; 4], *mut u32) -> u32,
}

/// `calutil:2a733093` — `undefined4 FUN_2a733093(int param_1, int param_2, int *param_3, undefined4 *param_4)`.
///
/// Wrapper di `QueryInterface`: valida il puntatore d'uscita e l'IID, poi
/// delega al callback dell'oggetto. `param_2 == 0` salta il controllo dell'IID,
/// come nel C.
pub unsafe fn fn_2a733093(
    param_1: *mut St2a733093,
    param_2: u32,
    param_3: *const [i32; 4],
    param_4: *mut u32,
) -> u32 {
    if param_4.is_null() {
        return 0x8000_4003;
    }

    *param_4 = 0;
    if param_2 == 0
        || ((*param_3)[0] == 0
            && (*param_3)[1] == 0
            && (*param_3)[2] == 0xc0
            && (*param_3)[3] == 0x4600_0000)
    {
        ((*param_1).query)(param_2, param_3, param_4)
    } else {
        0x8004_0110
    }
}

/// `calutil:2a7363d2` — `void FUN_2a7363d2(undefined4 param_1, undefined4 param_2, int param_3, undefined *param_4)`.
///
/// Esegue il callback `param_3` volte, con la stessa sequenza
/// decremento-controllo del decompilato. I primi due argomenti non sono usati.
pub unsafe fn fn_2a7363d2(
    _param_1: u32,
    _param_2: u32,
    mut param_3: i32,
    param_4: unsafe extern "C" fn(),
) {
    while param_3 > 0 {
        param_3 -= 1;
        param_4();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr::null_mut;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }

    #[test]
    fn hex_nibble_matches_original_ranges() {
        assert_eq!(fn_2a73277f(b'0' as i8), 0);
        assert_eq!(fn_2a73277f(b'9' as i8), 9);
        assert_eq!(fn_2a73277f(b'A' as i8), 10);
        assert_eq!(fn_2a73277f(b'F' as i8), 15);
        assert_eq!(fn_2a73277f(b'a' as i8), 10);
        assert_eq!(fn_2a73277f(b'f' as i8), 15);
        assert_eq!(fn_2a73277f(b'/' as i8), 0);
        assert_eq!(fn_2a73277f(b':' as i8), 0);
        assert_eq!(fn_2a73277f(b'G' as i8), 0);
        assert_eq!(fn_2a73277f(b'`' as i8), 0);
        assert_eq!(fn_2a73277f(b'g' as i8), 0);
        assert_eq!(fn_2a73277f(-1), 0);
    }

    #[test]
    fn last_path_separator_returns_index_after_separator() {
        let path = wide("C:\\Money\\file.mny");
        let plain = wide("file.mny");
        let unix = wide("/a/b");
        let trailing = wide("a\\");
        let drive = wide("C:");

        unsafe {
            assert_eq!(fn_2a733054(path.as_ptr()), 9);
            assert_eq!(fn_2a733054(plain.as_ptr()), 0);
            assert_eq!(fn_2a733054(unix.as_ptr()), 3);
            assert_eq!(fn_2a733054(trailing.as_ptr()), 2);
            assert_eq!(fn_2a733054(drive.as_ptr()), 2);
        }
    }

    #[test]
    fn table_byte_expansion_matches_bit_layout() {
        assert_eq!(fn_2a733e55(0x00), 0x000000);
        assert_eq!(fn_2a733e55(0x01), 0x000000);
        assert_eq!(fn_2a733e55(0x81), 0x800000);
        assert_eq!(fn_2a733e55(0x82), 0x008000);
        assert_eq!(fn_2a733e55(0x84), 0x000080);
        assert_eq!(fn_2a733e55(0x4f), 0x404040);
        assert_eq!(fn_2a733e55(0x3f), 0xffffff);
        assert_eq!(fn_2a733e55(0xff), 0xffffff);
    }

    #[test]
    fn table_lookup_uses_direct_then_decoded_mode() {
        let mut data = vec![0u8; 300];
        data[200] = 0x42;
        data[201] = 0x81;

        let mut table = St2a733e0d {
            field0: 0,
            field4: 0,
            field8: data.as_ptr(),
        };

        unsafe {
            assert_eq!(fn_2a733e0d(&mut table, 5, 0, 0), 0x0100_0042);
            table.field4 = 1;
            assert_eq!(fn_2a733e0d(&mut table, 5, 0, 0), 0x800000);
        }
    }

    #[test]
    fn map_lookup_finds_head_tail_and_missing_key() {
        let mut head = St2a735750Entry {
            next: null_mut(),
            field1: 0,
            key: 0x50,
            value: 50,
        };
        let mut tail = St2a735750Entry {
            next: null_mut(),
            field1: 0,
            key: 0x10,
            value: 10,
        };
        let mut other = St2a735750Entry {
            next: null_mut(),
            field1: 0,
            key: 0x1234,
            value: 99,
        };
        head.next = &mut tail;
        let mut buckets = vec![null_mut(); 4];
        buckets[1] = &mut head;
        buckets[3] = &mut other;
        let mut map = St2a735750 {
            field0: 0,
            buckets: buckets.as_mut_ptr(),
            bucket_count: 4,
        };

        let mut out = 0u32;
        unsafe {
            assert_eq!(fn_2a735750(&mut map, 0x50, &mut out), 1);
            assert_eq!(out, 50);
            assert_eq!(fn_2a735750(&mut map, 0x10, &mut out), 1);
            assert_eq!(out, 10);
            assert_eq!(fn_2a735750(&mut map, 0x1234, &mut out), 1);
            assert_eq!(out, 99);
            assert_eq!(fn_2a735750(&mut map, 0x11, &mut out), 0);
        }
    }

    static RELEASED: AtomicUsize = AtomicUsize::new(0);

    unsafe extern "system" fn release(_object: *mut ComObject) -> u32 {
        RELEASED.fetch_add(1, Ordering::SeqCst);
        0
    }

    #[test]
    fn com_release_calls_the_second_vtable_slot() {
        RELEASED.store(0, Ordering::SeqCst);
        let mut vtable = [0usize; 3];
        vtable[2] = release as *const () as usize;
        let mut object = ComObject {
            vtable: vtable.as_ptr(),
        };
        let mut holder = &mut object as *mut ComObject;

        unsafe {
            fn_2a732ce3(&mut holder);
            fn_2a732e23(&mut holder);
        }
        assert_eq!(RELEASED.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn array_helpers_and_invalid_index_preserve_output() {
        let mut values = vec![10u32, 20, 30];
        let array = St2a7348ca {
            field0: 0,
            field4: 0,
            data: values.as_mut_ptr(),
            count: 3,
        };
        let mut indexed = St2a735696 {
            prefix: [0u8; 0x28],
            array,
        };

        unsafe {
            assert_eq!(fn_2a7348c1(&indexed.array), 3);
            assert_eq!(fn_2a7348c5(&indexed.array), 2);
            assert_eq!(fn_2a7348ca(&mut indexed.array, 1), 20);

            let mut out = 0xdead_beefu32;
            assert_eq!(fn_2a735696(&mut indexed, -1, &mut out), 0x8007_0057);
            assert_eq!(out, 0xdead_beef);
            assert_eq!(fn_2a735696(&mut indexed, 2, &mut out), 0);
            assert_eq!(out, 30);
        }
    }
}

// ---------------------------------------------------------------------------
// Lotto successivo: array dynamics di `calutil`.
//
// `operator_new`/`operator_delete` sono resi con `std::alloc`; la capacita' e'
// quella del decompilato, non quella di `Vec`. I campi sono nominati e seguono
// gli offset 4/8/0xc/0x10 dell'oggetto originale.
// ---------------------------------------------------------------------------

/// Campi di `CDWordArray` letti da `FUN_2a735a5a`.
#[repr(C)]
pub struct St2a735a5a {
    pub field0: u32,
    pub data: *mut u32,
    pub size: i32,
    pub capacity: i32,
    pub grow: i32,
}

unsafe fn alloc_u32_zeroed(count: i32) -> *mut u32 {
    if count < 0 {
        return std::ptr::null_mut();
    }
    if count == 0 {
        return std::ptr::NonNull::<u32>::dangling().as_ptr();
    }
    let layout = std::alloc::Layout::array::<u32>(count as usize).unwrap();
    let ptr = std::alloc::alloc_zeroed(layout) as *mut u32;
    if ptr.is_null() {
        std::alloc::handle_alloc_error(layout);
    }
    ptr
}

unsafe fn free_u32(ptr: *mut u32, count: i32) {
    if !ptr.is_null() && count > 0 {
        let layout = std::alloc::Layout::array::<u32>(count as usize).unwrap();
        std::alloc::dealloc(ptr as *mut u8, layout);
    }
}

/// `calutil:2a735a5a` — `void FUN_2a735a5a(void *this, int param_1, int param_2)`.
///
/// Ridimensiona l'array. `param_2 == -1` conserva il passo di crescita;
/// altrimenti lo sostituisce. La copia e l'azzeramento seguono il decompilato.
pub unsafe fn fn_2a735a5a(this: *mut St2a735a5a, param_1: i32, param_2: i32) {
    if param_2 != -1 {
        (*this).grow = param_2;
    }

    if param_1 == 0 {
        if !(*this).data.is_null() {
            free_u32((*this).data, (*this).capacity);
            (*this).data = std::ptr::null_mut();
        }
        (*this).capacity = 0;
        (*this).size = 0;
        return;
    }

    if (*this).data.is_null() {
        (*this).data = alloc_u32_zeroed(param_1);
        (*this).capacity = param_1;
    } else if (*this).capacity < param_1 {
        let mut grow = (*this).grow;
        if grow == 0 {
            grow = (*this).size / 8;
            if grow < 4 {
                grow = 4;
            } else if grow > 0x400 {
                grow = 0x400;
            }
        }
        let mut new_capacity = grow.wrapping_add((*this).capacity);
        if new_capacity <= param_1 {
            new_capacity = param_1;
        }

        let new_data = alloc_u32_zeroed(new_capacity);
        std::ptr::copy_nonoverlapping((*this).data, new_data, (*this).size as usize);
        std::ptr::write_bytes(
            new_data.add((*this).size as usize),
            0,
            (param_1 - (*this).size) as usize,
        );
        free_u32((*this).data, (*this).capacity);
        (*this).data = new_data;
        (*this).size = param_1;
        (*this).capacity = new_capacity;
        return;
    } else if (*this).size < param_1 {
        std::ptr::write_bytes(
            (*this).data.add((*this).size as usize),
            0,
            (param_1 - (*this).size) as usize,
        );
    }

    (*this).size = param_1;
}

/// `calutil:2a7358b7` — `int FUN_2a7358b7(void *this, undefined4 param_1)`.
///
/// Accoda un valore, crescendo di una unita' e restituendo l'indice usato.
pub unsafe fn fn_2a7358b7(this: *mut St2a735a5a, param_1: u32) -> i32 {
    let index = (*this).size;
    fn_2a735a5a(this, index + 1, -1);
    *(*this).data.add(index as usize) = param_1;
    index
}

/// `calutil:2a7348d7` — `void FreeExtra(int param_1)`.
///
/// Riduce la capacita' alla dimensione corrente; se l'array e' vuoto libera
/// il buffer e lascia il puntatore nullo.
pub unsafe fn fn_2a7348d7(this: *mut St2a735a5a) {
    let size = (*this).size;
    if size == (*this).capacity {
        return;
    }

    let new_data = if size != 0 {
        let ptr = alloc_u32_zeroed(size);
        std::ptr::copy_nonoverlapping((*this).data, ptr, size as usize);
        ptr
    } else {
        std::ptr::null_mut()
    };

    free_u32((*this).data, (*this).capacity);
    (*this).data = new_data;
    (*this).capacity = size;
}

/// `calutil:2a735b97` — `void FUN_2a735b97(void *this, int param_1, int param_2)`.
///
/// Rialloca il buffer alla dimensione richiesta; `param_2 != 0` azzera la
/// nuova area, altrimenti lascia il puntatore nullo.
pub unsafe fn fn_2a735b97(this: *mut St2a735a5a, param_1: i32, param_2: i32) {
    if !(*this).data.is_null() {
        free_u32((*this).data, (*this).capacity);
        (*this).data = std::ptr::null_mut();
    }
    if param_2 != 0 {
        (*this).data = alloc_u32_zeroed(param_1);
    }
    (*this).size = param_1;
}

/// Campi inizializzati da `FUN_2a734b14`.
#[repr(C)]
pub struct St2a734b14 {
    pub vtable: *const u8,
    pub field1: u32,
    pub field2: u32,
    pub field3: u32,
    pub field4: u32,
}

static VTABLE_2A737E80: u8 = 0;

/// `calutil:2a734b14` — `void FUN_2a734b14(undefined4 *param_1)`.
///
/// Inizializza l'oggetto e installa il marcatore di vtable. Il contenuto della
/// vtable non e' nel corpus: il puntatore identifica solo la classe.
pub unsafe fn fn_2a734b14(param_1: *mut St2a734b14) {
    (*param_1).field1 = 0;
    (*param_1).vtable = std::ptr::addr_of!(VTABLE_2A737E80);
    (*param_1).field2 = 0;
    (*param_1).field3 = 0;
    (*param_1).field4 = 0;
}

// ---------------------------------------------------------------------------
// Getter/setter e chiamate virtuali senza dipendenze esterne.
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct St2a73358f {
    pub prefix: [u8; 0x1e8],
    pub field1e8: u32,
}

/// `calutil:2a73358f` — getter del campo a offset 0x1e8.
pub unsafe fn fn_2a73358f(param_1: *const St2a73358f) -> u32 {
    (*param_1).field1e8
}

#[repr(C)]
pub struct St2a733bb8 {
    pub prefix: [u8; 0x40],
    pub field40: u32,
}

/// `calutil:2a733bb8` — setter del campo a offset 0x40.
pub unsafe fn fn_2a733bb8(this: *mut St2a733bb8, param_1: u32) {
    (*this).field40 = param_1;
}

/// `calutil:2a733d55` — scrive `*param_1` nel campo +4 dell'oggetto puntato
/// da `param_1[1]`.
pub unsafe fn fn_2a733d55(param_1: *mut u32) {
    let value = *param_1;
    let target = *param_1.add(1) as *mut u32;
    *target.add(1) = value;
}

#[repr(C)]
pub struct St2a73468b {
    pub prefix: [u8; 0x150],
    pub field150: u32,
}

/// `calutil:2a73468b` — getter del campo a offset 0x150.
pub unsafe fn fn_2a73468b(param_1: *const St2a73468b) -> u32 {
    (*param_1).field150
}

#[repr(C)]
pub struct St2a734975 {
    pub vtable: *const u8,
}

static VTABLE_2A737E6C: u8 = 0;

/// `calutil:2a734975` — installa il marcatore della vtable base.
pub unsafe fn fn_2a734975(param_1: *mut St2a734975) {
    (*param_1).vtable = std::ptr::addr_of!(VTABLE_2A737E6C);
}

unsafe fn call_vtable_d0(param_1: *mut *const usize) {
    let vtable = *param_1;
    let entry = *vtable.add(0xd0 / std::mem::size_of::<usize>());
    let callback: unsafe extern "C" fn(*mut *const usize) = std::mem::transmute(entry);
    callback(param_1);
}

/// `calutil:2a733596` — chiamata virtuale allo slot byte 0xd0.
pub unsafe fn fn_2a733596(param_1: *mut *const usize) {
    call_vtable_d0(param_1);
}

/// `calutil:2a734692` — seconda chiamata virtuale allo slot byte 0xd0.
pub unsafe fn fn_2a734692(param_1: *mut *const usize) {
    call_vtable_d0(param_1);
}

static mut DAT_2A73B430: [u32; 1] = [0];

/// `calutil:2a7360e7` — restituisce l'indirizzo del globale `DAT_2a73b430`.
/// Il corpus non ne dichiara la dimensione: il buffer e' un segnaposto di una
/// dword, come il puntatore restituito dal decompilato.
pub fn fn_2a7360e7() -> *mut u32 {
    std::ptr::addr_of_mut!(DAT_2A73B430) as *mut u32
}
