//! Traduzioni 1:1 da `msofd.dll`, lotto 1B-72.
//!
//! Il fronte delle funzioni con tutti i callee statici gia' tradotti e senza
//! dati assenti e' ormai esaurito: restano sei candidati, dei quali solo tre
//! sono trascrivibili senza inventare nulla. Questo lotto li chiude:
//!
//! - `2980a930` azzera il contatore e delega a `2980ade0` (1B-71);
//! - `299053d8` converte una stringa larga in ANSI con il buffer inline e,
//!   se non basta, con `malloc`;
//! - `29906a2b` divide due `CY` con `VarR8FromCy`, `299246c5` e `299063fb`.
//!
//! Regole di fedelta':
//!
//! - nessuna costante e' inventata: `0x207`, `0x210`, `0xffffffff`,
//!   `0x80000000`, `0x88`, `0x60` sono quelli stampati dal decompilato;
//! - i campi da 4 byte che contengono indirizzi restano handle `u32`,
//!   convertiti a puntatore solo nella chiamata all'API;
//! - in `299053d8` la stringa corta resta nel campo puntatore a `+4` e il
//!   buffer inline parte da `+8`, come nel decompilato; il `goto
//!   LAB_2990546f` e' reso come uscita anticipata verso la stessa scrittura;
//! - in `29906a2b` i tre rami di errore scrivono `{0, 0, 1}` (o
//!   `{0, 0x80000000, 1}` per il divisore nullo), come nel decompilato.

#![allow(dead_code)]

use super::mfc::{rd32, wr32};

// Le DLL Win32 esistono solo su Windows: senza questa condizione il linker
// degli altri bersagli riceve `-loleaut32` / `-lkernel32` e fallisce.
#[cfg_attr(windows, link(name = "oleaut32"))]
extern "system" {
    fn VarR8FromCy(value: u64, out: *mut f64) -> i32;
}

#[cfg_attr(windows, link(name = "kernel32"))]
extern "system" {
    fn WideCharToMultiByte(
        codepage: u32,
        flags: u32,
        source: *const u16,
        length: i32,
        out: *mut u8,
        out_len: i32,
        default_char: *const u8,
        used: *mut i32,
    ) -> i32;
}

extern "C" {
    #[link_name = "malloc"]
    fn local_1b72_malloc(size: usize) -> *mut core::ffi::c_void;
}

/// `msofd:2980a930` — azzera il contatore a `+0x60` e, se il flag e' 1,
/// delega a `2980ade0`.
pub unsafe fn fn_2980a930(param_1: *mut u8) {
    if rd32(param_1, 0x88) == 1 {
        super::msofd_1b71::fn_2980ade0(param_1, 0);
    }
    wr32(param_1, 0x60, 0);
}

/// `msofd:299053d8` — memorizza la stringa larga come ANSI.
pub unsafe fn fn_299053d8(this: *mut u8, param_1: *const u16, param_2: i32) {
    wr32(this, 0x210, 0);
    if (param_1 as usize as u32) >> 0x10 == 0 || rd32(this, 0) == 0xffff_ffff {
        (this.add(4) as *mut *mut u16).write_unaligned(param_1 as *mut u16);
        return;
    }
    if param_2 != 0 {
        let code_page = rd32(this, 0);
        let mut written = WideCharToMultiByte(
            code_page,
            0,
            param_1,
            param_2,
            this.add(8),
            0x207,
            core::ptr::null(),
            core::ptr::null_mut(),
        );
        wr32(this, 0x210, written as u32);
        if written > 0 {
            this.add(8).add(written as usize).write(0);
            if this.add(7).add(rd32(this, 0x210) as usize).read() == 0 {
                wr32(this, 0x210, rd32(this, 0x210).wrapping_sub(1));
            }
            (this.add(4) as *mut *mut u8).write_unaligned(this.add(8));
            return;
        }
        written = WideCharToMultiByte(
            0,
            0,
            param_1,
            param_2,
            core::ptr::null_mut(),
            0,
            core::ptr::null(),
            core::ptr::null_mut(),
        );
        let ansi = local_1b72_malloc((written + 1) as usize) as *mut u8;
        (this.add(4) as *mut *mut u8).write_unaligned(ansi);
        if !ansi.is_null() {
            written = WideCharToMultiByte(
                code_page,
                0,
                param_1,
                param_2,
                ansi,
                written + 1,
                core::ptr::null(),
                core::ptr::null_mut(),
            );
            wr32(this, 0x210, written as u32);
            ansi.add(written as usize).write(0);
            if ansi.add((written as usize).wrapping_sub(1)).read() != 0 {
                return;
            }
            wr32(this, 0x210, written.wrapping_sub(1) as u32);
            return;
        }
    }
    this.add(8).write(0);
    (this.add(4) as *mut *mut u8).write_unaligned(this.add(8));
}

/// `msofd:29906a2b` — divide due `CY` e restituisce i 12 byte del risultato.
pub unsafe fn fn_29906a2b(this: *mut u8, param_1: *mut u32, param_2: *mut u8) -> *mut u32 {
    if rd32(this, 8) != 0 {
        param_1.write_unaligned(rd32(this, 0));
        param_1.add(1).write_unaligned(rd32(this, 4));
        param_1.add(2).write_unaligned(rd32(this, 8));
        return param_1;
    }
    if rd32(param_2, 8) != 0 {
        param_1.write_unaligned(rd32(param_2, 0));
        param_1.add(1).write_unaligned(rd32(param_2, 4));
        param_1.add(2).write_unaligned(rd32(param_2, 8));
        return param_1;
    }
    let mut divisor = 0.0f64;
    if VarR8FromCy((param_2 as *const u64).read_unaligned(), &mut divisor) < 0 {
        param_1.write_unaligned(0);
        param_1.add(1).write_unaligned(0);
        param_1.add(2).write_unaligned(1);
        return param_1;
    }
    if super::msofd::fn_299246c5(divisor, 0.0) == 0 {
        param_1.write_unaligned(0);
        param_1.add(1).write_unaligned(0x8000_0000);
        param_1.add(2).write_unaligned(1);
        return param_1;
    }
    let mut dividend = 0.0f64;
    if VarR8FromCy((this as *const u64).read_unaligned(), &mut dividend) < 0 {
        param_1.write_unaligned(0);
        param_1.add(1).write_unaligned(0);
        param_1.add(2).write_unaligned(1);
        return param_1;
    }
    let mut buffer = [0u8; 16];
    let value = super::msofd::fn_299063fb(buffer.as_mut_ptr(), dividend / divisor);
    param_1.write_unaligned(rd32(value, 0));
    param_1.add(1).write_unaligned(rd32(value, 4));
    param_1.add(2).write_unaligned(rd32(value, 8));
    param_1
}
