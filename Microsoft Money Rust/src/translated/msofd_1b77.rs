//! Traduzioni 1:1 da `msofd.dll`, lotto 1B-77.
//!
//! Il lotto chiude i due residui di 1B-76 che non dipendono da tabelle, IID,
//! vtable o ABI variadica:
//!
//! - `298cd9d1` — normalizzazione di un BSTR: trim di spazi iniziali e finali,
//!   conteggio delle cifre e riallocazione con prefisso `'0'` (stringa
//!   numerica, riempita a 12 caratteri) oppure `'1'` (testo). I due rami usano
//!   `SysStringLen`/`SysFreeString` e le allocazioni BSTR `299063a7` (byte) e
//!   `29906398` (caratteri), tutte gia' su disco.
//! - `29903944` — inizializza 0x3d record da 4 dword, apre
//!   `HKCU?`/`HKLM\\Software\\Microsoft\\Money\\8.0`, legge `fLockEnabled` con
//!   `29905d7b` e pubblica il flag in `param_1[0]` e nel global `299bdb20`
//!   (`+0x20`).
//!
//! **Ricostruzione della stringa globale `u_fLockEnabled_29999844`.** Ghidra
//! nomina le stringhe larghe `u_<contenuto>_<indirizzo>`; il nome non e'
//! troncato (`fLockEnabled`, 12 caratteri) e il valore compare come
//! `"fLockEnabled"=dword:00000001` in `money aggiornato/build/registry/
//! money-template.reg` e in `money-registry.reg`, quindi i byte sono
//! verificabili. La costante `LOCK_ENABLED` li riproduce come unita' UTF-16
//! con terminatore.
//!
//! La chiave `L"Software\\Microsoft\\Money\\8.0"` e' invece un letterale
//! stampato dal decompilato e viene ricostruita a runtime con `encode_utf16`.
//!
//! Residuo: `298fc70e` usa `u_Microsoft_Base_Cryptographic_Pro_29999454`, un
//! nome Ghidra troncato a 32 caratteri (`Microsoft Base Cryptographic Pro`):
//! il contenuto completo non e' presente ne' nel corpus ne' nei file di
//! appoggio, quindi non viene inventato e l'indirizzo resta fuori dal conteggio.

#![allow(dead_code)]

// `oleaut32` e `advapi32` esistono solo su Windows: senza la condizione il
// linker degli altri bersagli riceve `-loleaut32` / `-ladvapi32` e fallisce.
#[cfg_attr(windows, link(name = "oleaut32"))]
extern "system" {
    fn SysFreeString(bstr: *mut u16);
    fn SysStringLen(bstr: *const u16) -> u32;
}

#[cfg_attr(windows, link(name = "advapi32"))]
extern "system" {
    fn RegCloseKey(hkey: *mut u8) -> i32;
}

extern "C" {
    #[link_name = "wcslen"]
    fn local_1b77_wcslen(text: *const u16) -> usize;
    #[link_name = "wcscpy"]
    fn local_1b77_wcscpy(dest: *mut u16, source: *const u16) -> *mut u16;
    #[link_name = "iswspace"]
    fn local_1b77_iswspace(character: i32) -> i32;
    #[link_name = "iswdigit"]
    fn local_1b77_iswdigit(character: i32) -> i32;
}

/// `fLockEnabled` come unita' UTF-16, terminata a zero.
static LOCK_ENABLED: [u16; 13] = [
    0x0066, 0x004c, 0x006f, 0x0063, 0x006b, 0x0045, 0x006e, 0x0061, 0x0062, 0x006c, 0x0065, 0x0064,
    0x0000,
];

/// BSTR memorizzato a `+8` dell'oggetto.
unsafe fn stored_bstr(object: *const u8) -> *mut u16 {
    (object.add(8) as *const *mut u16).read_unaligned()
}

/// Azzera il BSTR e marca l'oggetto come "senza valore" (`vt = 1`).
unsafe fn clear_bstr(object: *mut u8) {
    (object as *mut u16).write_unaligned(1);
    (object.add(8) as *mut u64).write_unaligned(0);
}

/// Codice di errore del decompilato: `0x800a13fc` solo se `flag` e' zero.
fn length_error(flag: usize) -> i32 {
    if flag != 0 {
        0
    } else {
        0x800a_13fc_u32 as i32
    }
}

/// `msofd:298cd9d1` — normalizza il BSTR con prefisso `'0'` o `'1'`.
pub unsafe fn fn_298cd9d1(param_1: *mut u8, param_2: usize, param_3: usize) -> i32 {
    if param_3 == 0 {
        let text = stored_bstr(param_1);
        let mut length = local_1b77_wcslen(text);
        if length > 0xc {
            return length_error(param_2);
        }
        let mut start = 0usize;
        while *text.add(start) != 0 && local_1b77_iswspace(*text.add(start) as i32) != 0 {
            start += 1;
        }
        if start != length {
            let mut end = text.add(length);
            loop {
                end = end.sub(1);
                if end == text || *end != 0x20 {
                    break;
                }
                length -= 1;
            }
            *end.add(1) = 0;
            let mut digits = start;
            while *text.add(digits) != 0 && local_1b77_iswdigit(*text.add(digits) as i32) != 0 {
                digits += 1;
            }
            let (new, offset) = if digits == length {
                let new = super::msofd_1b69::fn_299063a7(core::ptr::null(), 0x1a);
                if new.is_null() {
                    return -0x7ff8_fff2;
                }
                *new = 0x30;
                let skip = 0xd - length as i32;
                if 1 < skip {
                    for index in 0..(0xc - length) {
                        *new.add(1 + index) = 0x20;
                    }
                }
                let offset = if 1 < skip { skip as usize } else { 1 };
                *new.add(offset) = 0;
                (new, offset)
            } else {
                let byte_length = local_1b77_wcslen(text) * 2 + 2;
                let new = super::msofd_1b69::fn_299063a7(core::ptr::null(), byte_length as u32);
                if new.is_null() {
                    return -0x7ff8_fff2;
                }
                *new = 0x31;
                *new.add(1) = 0;
                (new, 1)
            };
            local_1b77_wcscpy(new.add(offset), text);
            SysFreeString(text);
            (param_1.add(8) as *mut *mut u16).write_unaligned(new);
            return 0;
        }
        SysFreeString(text);
        clear_bstr(param_1);
        return 0;
    }
    let text = stored_bstr(param_1);
    let mut length = SysStringLen(text) as usize;
    if length > 0xc {
        return length_error(param_2);
    }
    let mut start = 0usize;
    while *text.add(start) != 0 && local_1b77_iswspace(*text.add(start) as i32) != 0 {
        start += 1;
    }
    if start != length {
        let mut end = length;
        loop {
            end -= 1;
            if end == 0 || local_1b77_iswspace(*text.add(end) as i32) == 0 {
                break;
            }
            length -= 1;
        }
        *text.add(end + 1) = 0;
        let mut digits = start;
        while *text.add(digits) != 0 && local_1b77_iswdigit(*text.add(digits) as i32) != 0 {
            digits += 1;
        }
        let (new, offset) = if digits == length {
            let new = super::msofd_1b68::fn_29906398(core::ptr::null(), 0xd);
            if new.is_null() {
                return -0x7ff8_fff2;
            }
            *new = 0x30;
            let skip = 0xd - length as i32;
            if 1 < skip {
                for index in 0..(0xc - length) {
                    *new.add(1 + index) = 0x20;
                }
            }
            let offset = if 1 < skip { skip as usize } else { 1 };
            *new.add(offset) = 0;
            (new, offset)
        } else {
            let new = super::msofd_1b68::fn_29906398(core::ptr::null(), (length + 1) as u32);
            if new.is_null() {
                return -0x7ff8_fff2;
            }
            *new = 0x31;
            *new.add(1) = 0;
            (new, 1)
        };
        local_1b77_wcscpy(new.add(offset), text);
        SysFreeString(text);
        (param_1.add(8) as *mut *mut u16).write_unaligned(new);
        return 0;
    }
    SysFreeString(text);
    clear_bstr(param_1);
    0
}

/// `msofd:29903944` — legge `fLockEnabled` e pubblica il flag.
pub unsafe fn fn_29903944(param_1: *mut u32) -> u32 {
    let mut status: u32 = 0;
    let mut value: u32 = 0;
    let mut size: u32 = 4;
    let mut counter: u32 = 0xffff_f061;
    param_1.add(2).write_unaligned(0xffff_ffff);
    param_1.add(1).write_unaligned(0x3d);
    param_1.add(3).write_unaligned(0);
    let count = param_1.add(1).read_unaligned() as i32;
    let mut index: i32 = 0;
    let mut cursor = param_1.add(6);
    loop {
        cursor.sub(1).write_unaligned(0xffff_ffff);
        counter = counter.wrapping_sub(1);
        cursor.write_unaligned(0);
        cursor.sub(2).write_unaligned(counter);
        cursor.add(1).write_unaligned(0);
        index += 1;
        cursor = cursor.add(4);
        if index >= count {
            break;
        }
    }
    let global = super::msofd::fn_299245b1();
    let mut key_text = [0u16; 40];
    for (position, unit) in "Software\\Microsoft\\Money\\8.0".encode_utf16().enumerate() {
        key_text[position] = unit;
    }
    let mut hkey: *mut u8 = core::ptr::null_mut();
    let mut result = super::msofd_1b74::fn_29905c83(
        0x8000_0002u32 as i32 as isize as *mut u8,
        key_text.as_ptr(),
        0,
        0x20019,
        &mut hkey,
    );
    if result == 0 {
        result = super::msofd_1b75::fn_29905d7b(
            hkey,
            LOCK_ENABLED.as_ptr(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            &mut value as *mut u32 as *mut u8,
            &mut size,
        );
        if result == 0 {
            let flag = (value == 1) as u32;
            param_1.write_unaligned(flag);
            (global.add(0x20) as *mut u32).write_unaligned(flag);
        }
        RegCloseKey(hkey);
    } else {
        status = 0x800a_143e;
    }
    status
}
