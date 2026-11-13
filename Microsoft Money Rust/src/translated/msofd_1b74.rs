//! Traduzioni 1:1 da `msofd.dll`, lotto 1B-74.
//!
//! Il lotto chiude la famiglia ANSI/wide che si appoggia ai wrapper di 1B-73:
//! ogni funzione prende il flag di modalita' dal global `299bdb20` (`+4`),
//! converte il nome con `29905369` (che usa `299053d8` di 1B-72) e chiama la
//! variante `A` oppure quella `W` dell'API. Le catene sfruttate sono:
//!
//! - `29905369` (1B-73) -> `298fc49f`, `29905633`, `299056c1`, `299059df`,
//!   `29905a67`, `29905b17`, `29905c83`, `29905ceb`, `29906007`,
//!   `29906073`, `299060cd`, `29906140`, `2990618d`, `299061e6`;
//! - `29905f39` (1B-73) -> `29866009`;
//! - `29906007`/`29906073` (questo lotto) -> `29904580`;
//! - `299051d8` (1B-69) -> `299051a9`.
//!
//! Cinque corpi (`298fc49f`, `299051a9`, `29905633`, `299059df`, `29905a67`)
//! mostrano il prologo SEH `_EH_prolog` con `ExceptionList` e un `local_8` di
//! stato: il prologo viene eliso perche' non esiste alcun `__try`/`__except`
//! nel corpo e nessun effetto osservabile dipende da esso; le chiamate reali
//! sono tutte verso helper gia' tradotti. Il thunk CRT `29924fb0` non viene
//! dichiarato.
//!
//! L'oggetto temporaneo e' sempre di `0x214` byte: `+0` codepage, `+4`
//! puntatore alla stringa ANSI, `+8` buffer inline, `+0x210` lunghezza,
//! esattamente come in `299053d8`. Gli import sono dichiarati con il nome e la
//! libreria del decompilato (`advapi32` per il registro e la crittografia,
//! `kernel32` per file, mapping, librerie, mutex e semafori).

#![allow(dead_code)]

use super::mfc::wr32;

#[link(name = "advapi32")]
extern "system" {
    fn CryptAcquireContextA(
        prov: *mut *mut u8,
        container: *const u8,
        provider: *const u8,
        prov_type: u32,
        flags: u32,
    ) -> i32;
    fn RegCreateKeyExA(
        hkey: *mut u8,
        subkey: *const u8,
        reserved: u32,
        class: *const u8,
        options: u32,
        sam: u32,
        attrs: *mut u8,
        result: *mut *mut u8,
        disposition: *mut u32,
    ) -> i32;
    fn RegCreateKeyExW(
        hkey: *mut u8,
        subkey: *const u16,
        reserved: u32,
        class: *const u16,
        options: u32,
        sam: u32,
        attrs: *mut u8,
        result: *mut *mut u8,
        disposition: *mut u32,
    ) -> i32;
    fn RegDeleteKeyA(hkey: *mut u8, subkey: *const u8) -> i32;
    fn RegDeleteKeyW(hkey: *mut u8, subkey: *const u16) -> i32;
    fn RegOpenKeyExA(
        hkey: *mut u8,
        subkey: *const u8,
        options: u32,
        sam: u32,
        result: *mut *mut u8,
    ) -> i32;
    fn RegOpenKeyExW(
        hkey: *mut u8,
        subkey: *const u16,
        options: u32,
        sam: u32,
        result: *mut *mut u8,
    ) -> i32;
    fn RegQueryInfoKeyA(
        hkey: *mut u8,
        class: *mut u8,
        class_len: *mut u32,
        reserved: *mut u32,
        subkeys: *mut u32,
        max_subkey: *mut u32,
        max_class: *mut u32,
        values: *mut u32,
        max_value_name: *mut u32,
        max_value_data: *mut u32,
        security: *mut u32,
        last_write: *mut u8,
    ) -> i32;
    fn RegQueryInfoKeyW(
        hkey: *mut u8,
        class: *mut u16,
        class_len: *mut u32,
        reserved: *mut u32,
        subkeys: *mut u32,
        max_subkey: *mut u32,
        max_class: *mut u32,
        values: *mut u32,
        max_value_name: *mut u32,
        max_value_data: *mut u32,
        security: *mut u32,
        last_write: *mut u8,
    ) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn CloseHandle(handle: *mut u8) -> i32;
    fn CopyFileA(source: *const u8, dest: *const u8, fail_if_exists: i32) -> i32;
    fn CopyFileW(source: *const u16, dest: *const u16, fail_if_exists: i32) -> i32;
    fn CreateFileMappingA(
        file: *mut u8,
        attrs: *mut u8,
        protect: u32,
        max_high: u32,
        max_low: u32,
        name: *const u8,
    ) -> *mut u8;
    fn CreateFileMappingW(
        file: *mut u8,
        attrs: *mut u8,
        protect: u32,
        max_high: u32,
        max_low: u32,
        name: *const u16,
    ) -> *mut u8;
    fn CreateMutexA(attrs: *mut u8, owner: i32, name: *const u8) -> *mut u8;
    fn CreateMutexW(attrs: *mut u8, owner: i32, name: *const u16) -> *mut u8;
    fn CreateSemaphoreA(attrs: *mut u8, initial: i32, max: i32, name: *const u8) -> *mut u8;
    fn CreateSemaphoreW(attrs: *mut u8, initial: i32, max: i32, name: *const u16) -> *mut u8;
    fn DeleteFileA(name: *const u8) -> i32;
    fn DeleteFileW(name: *const u16) -> i32;
    fn LoadLibraryA(name: *const u8) -> *mut u8;
    fn LoadLibraryExA(name: *const u8, file: *mut u8, flags: u32) -> *mut u8;
    fn LoadLibraryExW(name: *const u16, file: *mut u8, flags: u32) -> *mut u8;
    fn LoadLibraryW(name: *const u16) -> isize;
    fn MapViewOfFile(mapping: *mut u8, access: u32, high: u32, low: u32, count: usize) -> *mut u8;
    fn MoveFileA(source: *const u8, dest: *const u8) -> i32;
    fn MoveFileW(source: *const u16, dest: *const u16) -> i32;
    fn OpenFileMappingA(access: u32, inherit: i32, name: *const u8) -> *mut u8;
    fn OpenFileMappingW(access: u32, inherit: i32, name: *const u16) -> *mut u8;
    fn SetLastError(code: u32);
}

extern "C" {
    #[link_name = "wcslen"]
    fn local_1b74_wcslen(text: *const u16) -> usize;
}

/// Modalita' ANSI: il dword a `+4` del global `299bdb20` e' zero.
unsafe fn ansi_mode() -> bool {
    let global = super::msofd::fn_299245b1();
    (global.add(4) as *const u32).read_unaligned() == 0
}

/// Nome ANSI memorizzato a `+4` dell'oggetto da `0x214` byte.
unsafe fn object_name(object: *const u8) -> *const u8 {
    (object.add(4) as *const *const u8).read_unaligned()
}

/// `msofd:29866009` — scrive la chiave come `REG_SZ` con `29905f39`.
pub unsafe fn fn_29866009(this: *mut u8, param_1: *mut u8) -> u32 {
    let mut buffer = [0u16; 260];
    let status = super::msofd::fn_2981abd3(this.add(0x24c), 0x104, buffer.as_mut_ptr());
    if (status as i32) < 0 {
        return status;
    }
    let length = local_1b74_wcslen(buffer.as_ptr());
    let result = super::msofd_1b73::fn_29905f39(
        param_1,
        core::ptr::null(),
        0,
        1,
        buffer.as_ptr(),
        (length * 2 + 2) as u32,
    );
    if result != 0 {
        0x8000_4005
    } else {
        0
    }
}

/// `msofd:298fc49f` — acquisisce un contesto crittografico con due nomi ANSI.
pub unsafe fn fn_298fc49f(
    param_1: *mut *mut u8,
    param_2: *const u16,
    param_3: *const u16,
    param_4: u32,
    param_5: u32,
) -> i32 {
    let mut first = [0u8; 0x214];
    let mut second = [0u8; 0x214];
    super::msofd_1b73::fn_29905369(first.as_mut_ptr(), param_2);
    super::msofd_1b73::fn_29905369(second.as_mut_ptr(), param_3);
    let container = object_name(first.as_ptr());
    let provider = object_name(second.as_ptr());
    let result = CryptAcquireContextA(param_1, container, provider, param_4, param_5);
    super::msofd::fn_29905257(second.as_mut_ptr());
    super::msofd::fn_29905257(first.as_mut_ptr());
    result
}

/// `msofd:29904580` — apre o crea un mapping di file e ne mappa la vista.
pub unsafe fn fn_29904580(
    this: *mut u8,
    param_1: u32,
    param_2: *const u16,
    param_3: *mut u32,
) -> u32 {
    let mut mapping = fn_29906073(0xf001f, 1, param_2);
    let created = mapping.is_null();
    if created {
        mapping = fn_29906007(
            0xffff_ffffu32 as i32 as isize as *mut u8,
            core::ptr::null_mut(),
            4,
            0,
            param_1,
            param_2,
        );
    }
    if !mapping.is_null() {
        let view = MapViewOfFile(mapping, 0xf001f, 0, 0, 0);
        (this.add(4) as *mut *mut u8).write_unaligned(view);
        if !view.is_null() {
            wr32(this, 8, param_1);
            (this as *mut *mut u8).write_unaligned(mapping);
            *param_3 = created as u32;
            return 0;
        }
        CloseHandle(mapping);
    }
    0x8007_000e
}

/// `msofd:299051a9` — converte il buffer ANSI e libera l'oggetto.
pub unsafe fn fn_299051a9(param_1: *mut u8) {
    super::msofd_1b69::fn_299051d8(param_1);
    super::msofd::fn_29905257(param_1);
}

/// `msofd:29905633` — `CopyFileA`/`CopyFileW` con nomi convertiti.
pub unsafe fn fn_29905633(param_1: *const u16, param_2: *const u16, param_3: i32) -> i32 {
    if ansi_mode() {
        let mut first = [0u8; 0x214];
        let mut second = [0u8; 0x214];
        super::msofd_1b73::fn_29905369(first.as_mut_ptr(), param_1);
        super::msofd_1b73::fn_29905369(second.as_mut_ptr(), param_2);
        let result = CopyFileA(
            object_name(first.as_ptr()),
            object_name(second.as_ptr()),
            param_3,
        );
        super::msofd::fn_29905257(second.as_mut_ptr());
        super::msofd::fn_29905257(first.as_mut_ptr());
        result
    } else {
        CopyFileW(param_1, param_2, param_3)
    }
}

/// `msofd:299056c1` — `DeleteFileA`/`DeleteFileW`.
pub unsafe fn fn_299056c1(param_1: *const u16) -> i32 {
    if ansi_mode() {
        let mut object = [0u8; 0x214];
        super::msofd_1b73::fn_29905369(object.as_mut_ptr(), param_1);
        let result = DeleteFileA(object_name(object.as_ptr()));
        super::msofd::fn_29905257(object.as_mut_ptr());
        result
    } else {
        DeleteFileW(param_1)
    }
}

/// `msofd:299059df` — `MoveFileA`/`MoveFileW`.
pub unsafe fn fn_299059df(param_1: *const u16, param_2: *const u16) -> i32 {
    if ansi_mode() {
        let mut first = [0u8; 0x214];
        let mut second = [0u8; 0x214];
        super::msofd_1b73::fn_29905369(first.as_mut_ptr(), param_1);
        super::msofd_1b73::fn_29905369(second.as_mut_ptr(), param_2);
        let result = MoveFileA(
            object_name(first.as_ptr()),
            object_name(second.as_ptr()),
        );
        super::msofd::fn_29905257(second.as_mut_ptr());
        super::msofd::fn_29905257(first.as_mut_ptr());
        result
    } else {
        MoveFileW(param_1, param_2)
    }
}

/// `msofd:29905a67` — `RegCreateKeyExA`/`RegCreateKeyExW`.
pub unsafe fn fn_29905a67(
    param_1: *mut u8,
    param_2: *const u16,
    param_3: u32,
    param_4: *const u16,
    param_5: u32,
    param_6: u32,
    param_7: *mut u8,
    param_8: *mut *mut u8,
    param_9: *mut u32,
) -> i32 {
    if ansi_mode() {
        let mut key = [0u8; 0x214];
        let mut class = [0u8; 0x214];
        super::msofd_1b73::fn_29905369(key.as_mut_ptr(), param_2);
        super::msofd_1b73::fn_29905369(class.as_mut_ptr(), param_4);
        let result = RegCreateKeyExA(
            param_1,
            object_name(key.as_ptr()),
            param_3,
            object_name(class.as_ptr()),
            param_5,
            param_6,
            param_7,
            param_8,
            param_9,
        );
        super::msofd::fn_29905257(class.as_mut_ptr());
        super::msofd::fn_29905257(key.as_mut_ptr());
        result
    } else {
        RegCreateKeyExW(
            param_1,
            param_2,
            param_3,
            param_4,
            param_5,
            param_6,
            param_7,
            param_8,
            param_9,
        )
    }
}

/// `msofd:29905b17` — `RegDeleteKeyA`/`RegDeleteKeyW`.
pub unsafe fn fn_29905b17(param_1: *mut u8, param_2: *const u16) -> i32 {
    if ansi_mode() {
        let mut object = [0u8; 0x214];
        super::msofd_1b73::fn_29905369(object.as_mut_ptr(), param_2);
        let result = RegDeleteKeyA(param_1, object_name(object.as_ptr()));
        super::msofd::fn_29905257(object.as_mut_ptr());
        result
    } else {
        RegDeleteKeyW(param_1, param_2)
    }
}

/// `msofd:29905c83` — `RegOpenKeyExA`/`RegOpenKeyExW`.
pub unsafe fn fn_29905c83(
    param_1: *mut u8,
    param_2: *const u16,
    param_3: u32,
    param_4: u32,
    param_5: *mut *mut u8,
) -> i32 {
    if ansi_mode() {
        let mut object = [0u8; 0x214];
        super::msofd_1b73::fn_29905369(object.as_mut_ptr(), param_2);
        let result = RegOpenKeyExA(param_1, object_name(object.as_ptr()), param_3, param_4, param_5);
        super::msofd::fn_29905257(object.as_mut_ptr());
        result
    } else {
        RegOpenKeyExW(param_1, param_2, param_3, param_4, param_5)
    }
}

/// `msofd:29905ceb` — `RegQueryInfoKeyA`/`RegQueryInfoKeyW`.
pub unsafe fn fn_29905ceb(
    param_1: *mut u8,
    param_2: *const u16,
    param_3: *mut u32,
    param_4: *mut u32,
    param_5: *mut u32,
    param_6: *mut u32,
    param_7: *mut u32,
    param_8: *mut u32,
    param_9: *mut u32,
    param_10: *mut u32,
    param_11: *mut u32,
    param_12: *mut u8,
) -> i32 {
    if ansi_mode() {
        let mut object = [0u8; 0x214];
        super::msofd_1b73::fn_29905369(object.as_mut_ptr(), param_2);
        let result = RegQueryInfoKeyA(
            param_1,
            object_name(object.as_ptr()) as *mut u8,
            param_3,
            param_4,
            param_5,
            param_6,
            param_7,
            param_8,
            param_9,
            param_10,
            param_11,
            param_12,
        );
        super::msofd::fn_29905257(object.as_mut_ptr());
        result
    } else {
        RegQueryInfoKeyW(
            param_1,
            param_2 as *mut u16,
            param_3,
            param_4,
            param_5,
            param_6,
            param_7,
            param_8,
            param_9,
            param_10,
            param_11,
            param_12,
        )
    }
}

/// `msofd:29906007` — `CreateFileMappingA`/`CreateFileMappingW`.
pub unsafe fn fn_29906007(
    param_1: *mut u8,
    param_2: *mut u8,
    param_3: u32,
    param_4: u32,
    param_5: u32,
    param_6: *const u16,
) -> *mut u8 {
    if ansi_mode() {
        let mut object = [0u8; 0x214];
        super::msofd_1b73::fn_29905369(object.as_mut_ptr(), param_6);
        let result = CreateFileMappingA(
            param_1,
            param_2,
            param_3,
            param_4,
            param_5,
            object_name(object.as_ptr()),
        );
        super::msofd::fn_29905257(object.as_mut_ptr());
        result
    } else {
        CreateFileMappingW(param_1, param_2, param_3, param_4, param_5, param_6)
    }
}

/// `msofd:29906073` — `OpenFileMappingA`/`OpenFileMappingW`.
pub unsafe fn fn_29906073(param_1: u32, param_2: i32, param_3: *const u16) -> *mut u8 {
    if ansi_mode() {
        let mut object = [0u8; 0x214];
        super::msofd_1b73::fn_29905369(object.as_mut_ptr(), param_3);
        let result = OpenFileMappingA(param_1, param_2, object_name(object.as_ptr()));
        super::msofd::fn_29905257(object.as_mut_ptr());
        result
    } else {
        OpenFileMappingW(param_1, param_2, param_3)
    }
}

/// `msofd:299060cd` — `LoadLibraryExA`/`LoadLibraryExW` con limite 0x104.
pub unsafe fn fn_299060cd(param_1: *const u16, param_2: *mut u8, param_3: u32) -> *mut u8 {
    if ansi_mode() {
        let mut object = [0u8; 0x214];
        super::msofd_1b73::fn_29905369(object.as_mut_ptr(), param_1);
        let length = (object.as_ptr().add(0x210) as *const i32).read_unaligned();
        let result = if length < 0x104 {
            LoadLibraryExA(object_name(object.as_ptr()), param_2, param_3)
        } else {
            SetLastError(0xa1);
            core::ptr::null_mut()
        };
        super::msofd::fn_29905257(object.as_mut_ptr());
        result
    } else {
        LoadLibraryExW(param_1, param_2, param_3)
    }
}

/// `msofd:29906140` — `LoadLibraryA`/`LoadLibraryW`.
pub unsafe fn fn_29906140(param_1: *const u16) -> *mut u8 {
    if ansi_mode() {
        let mut object = [0u8; 0x214];
        super::msofd_1b73::fn_29905369(object.as_mut_ptr(), param_1);
        let result = LoadLibraryA(object_name(object.as_ptr()));
        super::msofd::fn_29905257(object.as_mut_ptr());
        result
    } else {
        LoadLibraryW(param_1) as *mut u8
    }
}

/// `msofd:2990618d` — `CreateMutexA`/`CreateMutexW`.
pub unsafe fn fn_2990618d(param_1: *mut u8, param_2: i32, param_3: *const u16) -> *mut u8 {
    if ansi_mode() {
        let mut object = [0u8; 0x214];
        super::msofd_1b73::fn_29905369(object.as_mut_ptr(), param_3);
        let result = CreateMutexA(param_1, param_2, object_name(object.as_ptr()));
        super::msofd::fn_29905257(object.as_mut_ptr());
        result
    } else {
        CreateMutexW(param_1, param_2, param_3)
    }
}

/// `msofd:299061e6` — `CreateSemaphoreA`/`CreateSemaphoreW`.
pub unsafe fn fn_299061e6(
    param_1: *mut u8,
    param_2: i32,
    param_3: i32,
    param_4: *const u16,
) -> *mut u8 {
    if ansi_mode() {
        let mut object = [0u8; 0x214];
        super::msofd_1b73::fn_29905369(object.as_mut_ptr(), param_4);
        let result = CreateSemaphoreA(param_1, param_2, param_3, object_name(object.as_ptr()));
        super::msofd::fn_29905257(object.as_mut_ptr());
        result
    } else {
        CreateSemaphoreW(param_1, param_2, param_3, param_4)
    }
}
