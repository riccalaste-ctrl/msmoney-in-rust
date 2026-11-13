//! Traduzioni 1:1 da `msofd.dll`, lotto 1B-75.
//!
//! Il lotto chiude i quattro corpi rinviati da 1B-74, che ora hanno tutte le
//! dipendenze su disco:
//!
//! - `2990551d` — `CharUpper` ANSI/wide in-place: costruisce il buffer largo
//!   con `299054b3`, copia la stringa ANSI e la riconverte con `299051a9`;
//! - `299058a3` — `GetTempFileNameA`/`W` con due nomi convertiti da
//!   `29905369` e il buffer di output costruito da `299054b3`;
//! - `29906245` — `SearchPathA`/`W` con tre nomi convertiti, buffer largo da
//!   `299054b3`, conversione `299051d8` e rilascio `299051a9`;
//! - `29905d7b` — `RegQueryValueExA`/`W`: sonda tipo e dimensione, poi
//!   converte `REG_SZ`/`REG_EXPAND_SZ` con `299051d8` e `REG_MULTI_SZ` con
//!   `29905221`;
//! - `29818691` — copia il nome (massimo `0x14` caratteri), maschera ogni
//!   carattere con `0x7f` e lo passa a `2990551d` (catena interna al lotto).
//!
//! Oggetti usati dal decompilato:
//!
//! - stringa ANSI `0x214` byte (`29905369`/`299053d8`): `+0` codepage, `+4`
//!   puntatore ANSI, `+8` buffer inline, `+0x210` lunghezza;
//! - buffer largo `0x218` byte (`299054b3`): `+4` puntatore al buffer,
//!   `+0x210` destinazione, `+0x214` capacita' in caratteri.
//!
//! I cinque prologhi SEH `_EH_prolog` sono elisi: nessun corpo contiene
//! `__try`/`__except` e lo stato `local_8` serve solo alla catena di
//! unwinding. Le altre deviazioni sono quelle gia' documentate: il thunk CRT
//! `29924fb0` non viene dichiarato e nessun import ordinale viene inventato.

#![allow(dead_code)]

use super::mfc::rd32;

#[link(name = "advapi32")]
extern "system" {
    fn RegQueryValueExA(
        hkey: *mut u8,
        value_name: *const u8,
        reserved: *mut u32,
        value_type: *mut u32,
        data: *mut u8,
        data_size: *mut u32,
    ) -> i32;
    fn RegQueryValueExW(
        hkey: *mut u8,
        value_name: *const u16,
        reserved: *mut u32,
        value_type: *mut u32,
        data: *mut u8,
        data_size: *mut u32,
    ) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn CharUpperA(text: *mut u8) -> *mut u8;
    fn CharUpperW(text: *mut u16) -> *mut u16;
    fn GetTempFileNameA(path: *const u8, prefix: *const u8, unique: u32, out: *mut u8) -> u32;
    fn GetTempFileNameW(path: *const u16, prefix: *const u16, unique: u32, out: *mut u16) -> u32;
    fn SearchPathA(
        path: *const u8,
        file: *const u8,
        extension: *const u8,
        length: u32,
        buffer: *mut u8,
        file_part: *mut *mut u8,
    ) -> u32;
    fn SearchPathW(
        path: *const u16,
        file: *const u16,
        extension: *const u16,
        length: u32,
        buffer: *mut u16,
        file_part: *mut *mut u16,
    ) -> u32;
}

extern "C" {
    #[link_name = "wcslen"]
    fn local_1b75_wcslen(text: *const u16) -> usize;
    #[link_name = "wcscpy"]
    fn local_1b75_wcscpy(dest: *mut u16, source: *const u16) -> *mut u16;
}

/// Modalita' ANSI: il dword a `+4` del global `299bdb20` e' zero.
unsafe fn ansi_mode() -> bool {
    let global = super::msofd::fn_299245b1();
    (global.add(4) as *const u32).read_unaligned() == 0
}

/// Puntatore memorizzato a `+4` di un oggetto stringa.
unsafe fn object_name(object: *const u8) -> *const u8 {
    (object.add(4) as *const *const u8).read_unaligned()
}

/// Puntatore al buffer largo memorizzato a `+4` dell'oggetto da `0x218` byte.
unsafe fn wide_buffer(object: *const u8) -> *mut u8 {
    (object.add(4) as *const *mut u8).read_unaligned()
}

/// `msofd:2990551d` — `CharUpperA`/`CharUpperW` con riscrittura in place.
pub unsafe fn fn_2990551d(param_1: *mut u16) -> *mut u16 {
    let original = param_1;
    if ansi_mode() {
        if ((param_1 as usize as u32) >> 0x10) == 0 {
            let first = (param_1 as *const u16).read_unaligned();
            let small = [first, 0u16];
            let mut ansi = [0u8; 0x214];
            super::msofd_1b73::fn_29905369(ansi.as_mut_ptr(), small.as_ptr());
            let ansi_text = object_name(ansi.as_ptr()) as *mut u8;
            CharUpperA(ansi_text);
            let mut wide = [0u8; 0x218];
            super::msofd::fn_299054b3(wide.as_mut_ptr(), original as *mut u8, 2);
            let target = wide_buffer(wide.as_ptr());
            (target as *mut u16).write_unaligned((ansi_text as *const u16).read_unaligned());
            super::msofd_1b74::fn_299051a9(wide.as_mut_ptr());
            super::msofd::fn_29905257(ansi.as_mut_ptr());
        } else {
            let mut ansi = [0u8; 0x214];
            super::msofd_1b73::fn_29905369(ansi.as_mut_ptr(), param_1);
            let ansi_text = object_name(ansi.as_ptr()) as *mut u8;
            CharUpperA(ansi_text);
            let length = rd32(ansi.as_ptr(), 0x210) as i32;
            let mut wide = [0u8; 0x218];
            super::msofd::fn_299054b3(wide.as_mut_ptr(), original as *mut u8, length + 1);
            let target = wide_buffer(wide.as_ptr());
            core::ptr::copy(ansi_text, target, (length + 1) as usize);
            super::msofd_1b74::fn_299051a9(wide.as_mut_ptr());
            super::msofd::fn_29905257(ansi.as_mut_ptr());
        }
        original
    } else {
        CharUpperW(param_1)
    }
}

/// `msofd:299058a3` — `GetTempFileNameA`/`GetTempFileNameW`.
pub unsafe fn fn_299058a3(
    param_1: *const u16,
    param_2: *const u16,
    param_3: u32,
    param_4: *mut u16,
) -> u32 {
    if ansi_mode() {
        let mut first = [0u8; 0x214];
        let mut second = [0u8; 0x214];
        super::msofd_1b73::fn_29905369(first.as_mut_ptr(), param_1);
        super::msofd_1b73::fn_29905369(second.as_mut_ptr(), param_2);
        let mut wide = [0u8; 0x218];
        super::msofd::fn_299054b3(wide.as_mut_ptr(), param_4 as *mut u8, 0x104);
        let result = GetTempFileNameA(
            object_name(first.as_ptr()),
            object_name(second.as_ptr()),
            param_3,
            wide_buffer(wide.as_ptr()),
        );
        super::msofd_1b74::fn_299051a9(wide.as_mut_ptr());
        super::msofd::fn_29905257(second.as_mut_ptr());
        super::msofd::fn_29905257(first.as_mut_ptr());
        result
    } else {
        GetTempFileNameW(param_1, param_2, param_3, param_4)
    }
}

/// `msofd:29906245` — `SearchPathA`/`SearchPathW`.
pub unsafe fn fn_29906245(
    param_1: *const u16,
    param_2: *const u16,
    param_3: *const u16,
    param_4: u32,
    param_5: *mut u16,
    param_6: *mut *mut u16,
) -> u32 {
    if ansi_mode() {
        let mut first = [0u8; 0x214];
        let mut second = [0u8; 0x214];
        let mut third = [0u8; 0x214];
        super::msofd_1b73::fn_29905369(first.as_mut_ptr(), param_1);
        super::msofd_1b73::fn_29905369(second.as_mut_ptr(), param_2);
        super::msofd_1b73::fn_29905369(third.as_mut_ptr(), param_3);
        let mut wide = [0u8; 0x218];
        super::msofd::fn_299054b3(wide.as_mut_ptr(), param_5 as *mut u8, param_4 as i32);
        let length = rd32(wide.as_ptr(), 0x214) & 0x7fff_ffff;
        let result = SearchPathA(
            object_name(first.as_ptr()),
            object_name(second.as_ptr()),
            object_name(third.as_ptr()),
            length,
            wide_buffer(wide.as_ptr()),
            param_6 as *mut *mut u8,
        );
        super::msofd_1b69::fn_299051d8(wide.as_mut_ptr());
        super::msofd_1b74::fn_299051a9(wide.as_mut_ptr());
        super::msofd::fn_29905257(third.as_mut_ptr());
        super::msofd::fn_29905257(second.as_mut_ptr());
        super::msofd::fn_29905257(first.as_mut_ptr());
        result
    } else {
        SearchPathW(param_1, param_2, param_3, param_4, param_5, param_6)
    }
}

/// `msofd:29905d7b` — `RegQueryValueExA`/`RegQueryValueExW`.
pub unsafe fn fn_29905d7b(
    param_1: *mut u8,
    param_2: *const u16,
    param_3: *mut u32,
    param_4: *mut u32,
    param_5: *mut u8,
    param_6: *mut u32,
) -> i32 {
    if !ansi_mode() {
        return RegQueryValueExW(param_1, param_2, param_3, param_4, param_5, param_6);
    }
    let mut name = [0u8; 0x214];
    super::msofd_1b73::fn_29905369(name.as_mut_ptr(), param_2);
    let value_name = object_name(name.as_ptr());
    let mut value_type = 0u32;
    let mut size = 0u32;
    let mut status = RegQueryValueExA(
        param_1,
        value_name,
        param_3,
        &mut value_type,
        core::ptr::null_mut(),
        &mut size,
    );
    if status != 0 {
        super::msofd::fn_29905257(name.as_mut_ptr());
        return status;
    }
    if value_type == 0 {
        status = RegQueryValueExA(param_1, value_name, param_3, param_4, param_5, param_6);
    } else if value_type < 3 {
        let mut wide = [0u8; 0x218];
        super::msofd::fn_299054b3(
            wide.as_mut_ptr(),
            param_5,
            ((*param_6) >> 1) as i32,
        );
        let buffer = wide_buffer(wide.as_ptr());
        let mut chars = size & 0x7fff_ffff;
        status = RegQueryValueExA(param_1, value_name, param_3, param_4, buffer, &mut chars);
        *param_6 = chars.wrapping_mul(2);
        if status == 0 {
            if !buffer.is_null() {
                chars = super::msofd_1b69::fn_299051d8(wide.as_mut_ptr()) as u32;
            }
            *param_6 = chars.wrapping_mul(2);
        }
        super::msofd_1b74::fn_299051a9(wide.as_mut_ptr());
    } else if value_type == 7 {
        let mut wide = [0u8; 0x218];
        super::msofd::fn_299054b3(
            wide.as_mut_ptr(),
            param_5,
            ((*param_6) >> 1) as i32,
        );
        let buffer = wide_buffer(wide.as_ptr());
        let mut chars = size & 0x7fff_ffff;
        status = RegQueryValueExA(param_1, value_name, param_3, param_4, buffer, &mut chars);
        *param_6 = chars.wrapping_mul(2);
        if status == 0 {
            if !buffer.is_null() {
                chars = super::msofd_1b70::fn_29905221(wide.as_mut_ptr(), chars as i32) as u32;
            }
            *param_6 = chars.wrapping_mul(2);
        }
        super::msofd_1b74::fn_299051a9(wide.as_mut_ptr());
    } else {
        status = RegQueryValueExA(param_1, value_name, param_3, param_4, param_5, param_6);
    }
    super::msofd::fn_29905257(name.as_mut_ptr());
    status
}

/// `msofd:29818691` — normalizza il nome a `0x7f` e lo passa a `2990551d`.
pub unsafe fn fn_29818691(param_1: *const u16, param_2: *mut u16) -> u32 {
    *param_2 = 0;
    let length = local_1b75_wcslen(param_1);
    if length > 0x14 {
        return 0x800a_1406;
    }
    local_1b75_wcscpy(param_2, param_1);
    let mut cursor = param_2;
    let mut character = *cursor;
    while character != 0 {
        *cursor = character & 0x7f;
        cursor = cursor.add(1);
        character = *cursor;
    }
    *param_2.add(0x14) = 0;
    super::msofd_1b75::fn_2990551d(param_2);
    0
}
