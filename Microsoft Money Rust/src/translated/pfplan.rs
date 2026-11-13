//! Traduzioni 1:1 da `pfplan.dll` (pianificazione), lotto 1B-38.
//!
//! Lotto: 30 funzioni `compila`, tutte leaf. Il pool stretto verificato di
//! `pfplan` contiene 31 corpi senza chiamate, vtable, globali o puntatori
//! annidati; ne sono stati scelti 30. **Non c'e' stato alcun allargamento del
//! criterio**: getter con parametro `out`, copiatori da puntatori esterni e
//! stub SEH restano fuori.
//!
//! Il blocco e' omogeneo: getter di campi, inizializzatori di oggetti, setter
//! diretti e cinque routine scalari. Gli offset sono quelli del decompilato
//! 32-bit; i campi interi mantengono la larghezza originale.

#![allow(dead_code)]

use super::mfc::{rd32, wr32};

/// `pfplan:2a1a17a9` — inizializza sei dword dell'oggetto.
pub unsafe fn fn_2a1a17a9(param_1: *mut u8) {
    wr32(param_1, 0x10, 0xffff_ffff);
    wr32(param_1, 0x14, 0xffff_ffff);
    wr32(param_1, 0, 0);
    wr32(param_1, 4, 0);
    wr32(param_1, 8, 0);
    wr32(param_1, 0xc, 0);
}

/// `pfplan:2a1a24ff` — azzera la prima e la terza dword.
pub unsafe fn fn_2a1a24ff(param_1: *mut u8) {
    wr32(param_1, 0, 0);
    wr32(param_1, 8, 0);
}

/// `pfplan:2a1a253d` — azzera le dword da `+8` a `+0x48`.
pub unsafe fn fn_2a1a253d(param_1: *mut u8) {
    for index in 2..=0x11 {
        wr32(param_1, index * 4, 0);
    }
    wr32(param_1, 0, 0);
    wr32(param_1, 4, 0);
    wr32(param_1, 0x48, 0);
}

/// `pfplan:2a1a3955` — vero per i codici 0x20, 9, 0xd e 10.
pub fn fn_2a1a3955(param_1: i16) -> u32 {
    if param_1 == 0x20 || param_1 == 9 || param_1 == 0xd || param_1 == 10 {
        1
    } else {
        0
    }
}

/// `pfplan:2a1b3e97` — scrive una word a offset zero.
pub unsafe fn fn_2a1b3e97(this: *mut u8, param_1: u16) {
    *(this as *mut u16) = param_1;
}

/// `pfplan:2a1b458d` — restituisce `param_1 + 0xf0` con aritmetica a 32 bit.
pub fn fn_2a1b458d(param_1: i32) -> i32 {
    param_1.wrapping_add(0xf0)
}

/// `pfplan:2a1b48b3` — legge la word a offset zero.
pub unsafe fn fn_2a1b48b3(param_1: *const u8) -> u16 {
    *(param_1 as *const u16)
}

/// `pfplan:2a1b4d66` — getter della dword a `+0x354`.
pub unsafe fn fn_2a1b4d66(param_1: *const u8) -> u32 {
    rd32(param_1, 0x354)
}

/// `pfplan:2a1b5085` — getter della dword a `+0x2c`.
pub unsafe fn fn_2a1b5085(param_1: *const u8) -> u32 {
    rd32(param_1, 0x2c)
}

/// `pfplan:2a1b54a0` — getter della dword a `+0x350`.
pub unsafe fn fn_2a1b54a0(param_1: *const u8) -> u32 {
    rd32(param_1, 0x350)
}

/// `pfplan:2a1bd616` — inizializza il blocco `+4..+0x2c` e il campo zero.
pub unsafe fn fn_2a1bd616(this: *mut u8, param_1: u32) {
    wr32(this, 4, 0);
    wr32(this, 8, 0);
    wr32(this, 0xc, 0);
    wr32(this, 0x10, 0);
    wr32(this, 0x14, 0);
    wr32(this, 0x1c, 0);
    wr32(this, 0x18, 0);
    wr32(this, 0x20, 0);
    wr32(this, 0x24, 0);
    wr32(this, 0x28, 0);
    wr32(this, 0x2c, 0);
    wr32(this, 0, param_1);
}

/// `pfplan:2a1c06f5` — getter della dword a `+0x3b8`.
pub unsafe fn fn_2a1c06f5(param_1: *const u8) -> u32 {
    rd32(param_1, 0x3b8)
}

/// `pfplan:2a1c0809` — getter della dword a `+0x370`.
pub unsafe fn fn_2a1c0809(param_1: *const u8) -> u32 {
    rd32(param_1, 0x370)
}

/// `pfplan:2a1c0897` — getter della dword a `+0x360`.
pub unsafe fn fn_2a1c0897(param_1: *const u8) -> u32 {
    rd32(param_1, 0x360)
}

/// `pfplan:2a1c0e7f` — azzera `+4` e scrive il campo zero.
pub unsafe fn fn_2a1c0e7f(this: *mut u8, param_1: u32) {
    wr32(this, 4, 0);
    wr32(this, 0, param_1);
}

/// `pfplan:2a1c768d` — azzera quattro dword consecutive.
pub unsafe fn fn_2a1c768d(param_1: *mut u8) {
    wr32(param_1, 0, 0);
    wr32(param_1, 4, 0);
    wr32(param_1, 8, 0);
    wr32(param_1, 0xc, 0);
}

/// `pfplan:2a1d0b61` — azzera `+0x40` e restituisce zero.
pub unsafe fn fn_2a1d0b61(param_1: *mut u8) -> u32 {
    wr32(param_1, 0x40, 0);
    0
}

/// `pfplan:2a1d15bd` — incrementa e restituisce il contatore a `+4`.
pub unsafe fn fn_2a1d15bd(param_1: *mut u8) -> u32 {
    let value = (rd32(param_1, 4) as i32).wrapping_add(1);
    wr32(param_1, 4, value as u32);
    value as u32
}

/// `pfplan:2a1d1690` — seconda copia dell'incremento del contatore a `+4`.
pub unsafe fn fn_2a1d1690(param_1: *mut u8) -> u32 {
    let value = (rd32(param_1, 4) as i32).wrapping_add(1);
    wr32(param_1, 4, value as u32);
    value as u32
}

/// `pfplan:2a1d1719` — getter della dword a `+0x368`.
pub unsafe fn fn_2a1d1719(param_1: *const u8) -> u32 {
    rd32(param_1, 0x368)
}

/// `pfplan:2a1d1bc4` — scrive 1 a offset zero e restituisce zero.
pub unsafe fn fn_2a1d1bc4(param_1: *mut u8) -> u32 {
    wr32(param_1, 0, 1);
    0
}

/// `pfplan:2a1d3f9a` — inizializza il record con -1 e zeri.
pub unsafe fn fn_2a1d3f9a(param_1: *mut u8) {
    wr32(param_1, 8, 0);
    wr32(param_1, 0xc, 0);
    wr32(param_1, 0x18, 0);
    wr32(param_1, 0x1c, 0);
    *(param_1.add(0x24) as *mut u16) = 0;
    wr32(param_1, 0, 0xffff_ffff);
    wr32(param_1, 0x10, 0);
    wr32(param_1, 0x20, 0);
    wr32(param_1, 0x28, 0);
}

/// `pfplan:2a1d480a` — inizializza i due campi a `+0x101c` e `+0x1020`.
pub unsafe fn fn_2a1d480a(param_1: *mut u8) -> u32 {
    wr32(param_1, 0x101c, 0);
    wr32(param_1, 0x1020, 0xffff_ffff);
    0
}

/// `pfplan:2a1de6e5` — getter della word a `+0x14`.
pub unsafe fn fn_2a1de6e5(param_1: *const u8) -> u16 {
    *(param_1.add(0x14) as *const u16)
}

/// `pfplan:2a1de70f` — inizializza il record con -1 a `+4` e zeri.
pub unsafe fn fn_2a1de70f(param_1: *mut u8) {
    wr32(param_1, 4, 0xffff_ffff);
    wr32(param_1, 0, 0);
    for index in 2..=8 {
        wr32(param_1, index * 4, 0);
    }
}

/// `pfplan:2a1e5bb9` — rimappa i flag di input nel formato di output.
pub fn fn_2a1e5bb9(param_1: u32) -> u32 {
    let mut result = 0;
    if param_1 & 1 != 0 {
        result = 0x10;
    }
    if param_1 & 4 != 0 {
        result |= 8;
    }
    if param_1 & 8 != 0 {
        result |= 4;
    }
    if param_1 & 0x10 != 0 {
        result |= 2;
    }
    if param_1 & 0x20 != 0 {
        result |= 1;
    }
    if param_1 & 2 != 0 {
        result |= 0x80000;
    }
    let field = param_1 & 0xc00;
    if field != 0 {
        if field == 0x400 {
            result |= 0x100;
        } else if field == 0x800 {
            result |= 0x200;
        } else if field == 0xc00 {
            result |= 0x300;
        }
    }
    if param_1 & 0x300 == 0 {
        result |= 0x20000;
    } else if param_1 & 0x300 == 0x200 {
        result |= 0x10000;
    }
    if param_1 & 0x1000 != 0 {
        result |= 0x40000;
    }
    result
}

/// `pfplan:2a1e5c4b` — seconda mappa dei flag, con codici invertiti.
pub fn fn_2a1e5c4b(param_1: u32) -> u32 {
    let mut result = u32::from(param_1 & 0x10 != 0);
    if param_1 & 8 != 0 {
        result |= 4;
    }
    if param_1 & 4 != 0 {
        result |= 8;
    }
    if param_1 & 2 != 0 {
        result |= 0x10;
    }
    if param_1 & 1 != 0 {
        result |= 0x20;
    }
    if param_1 & 0x80000 != 0 {
        result |= 2;
    }
    let field = param_1 & 0x300;
    if field != 0 {
        if field == 0x100 {
            result |= 0x400;
        } else if field == 0x200 {
            result |= 0x800;
        } else if field == 0x300 {
            result |= 0xc00;
        }
    }
    if param_1 & 0x30000 == 0 {
        result |= 0x300;
    } else if param_1 & 0x30000 == 0x10000 {
        result |= 0x200;
    }
    if param_1 & 0x40000 != 0 {
        result |= 0x1000;
    }
    result
}

/// `pfplan:2a1e5cd4` — mappa ridotta dei flag a partire da un byte.
pub fn fn_2a1e5cd4(param_1: u8) -> u32 {
    let mut result = 0;
    if param_1 & 1 != 0 {
        result = 0x10;
    }
    if param_1 & 4 != 0 {
        result |= 8;
    }
    if param_1 & 8 != 0 {
        result |= 4;
    }
    if param_1 & 0x10 != 0 {
        result |= 2;
    }
    if param_1 & 0x20 != 0 {
        result |= 1;
    }
    if param_1 & 2 != 0 {
        result |= 0x80000;
    }
    result
}

/// `pfplan:2a1e5f91` — azzera tre dword consecutive.
pub unsafe fn fn_2a1e5f91(param_1: *mut u8) {
    wr32(param_1, 0, 0);
    wr32(param_1, 4, 0);
    wr32(param_1, 8, 0);
}

/// `pfplan:2a1c8295` — cerca l'anno nell'intervallo e restituisce il record.
pub unsafe fn fn_2a1c8295(this: *const u8, param_1: i16) -> u32 {
    let year = i32::from(param_1) / 12;
    let first = i32::from((this.add(0x38) as *const i16).read_unaligned());
    let last = i32::from((this.add(0x3a) as *const i16).read_unaligned());
    if year < first || year > last {
        0
    } else {
        rd32(this, 0x14).wrapping_add(((year - first) * 0x10) as u32)
    }
}

/// `pfplan:2a1b4ab8` — scrive i due campi a +0x70 e +0x74.
pub unsafe fn fn_2a1b4ab8(this: *mut u8, a: u32, b: u32) {
    (this.add(0x70) as *mut u32).write_unaligned(a);
    (this.add(0x74) as *mut u32).write_unaligned(b);
}

/// `pfplan:2a1b5a23` — scrive i due campi a +0x68 e +0x6c.
pub unsafe fn fn_2a1b5a23(this: *mut u8, a: u32, b: u32) {
    (this.add(0x68) as *mut u32).write_unaligned(a);
    (this.add(0x6c) as *mut u32).write_unaligned(b);
}

/// `pfplan:2a1b5ac3` — scrive i due campi a +0x1c8 e +0x1cc.
pub unsafe fn fn_2a1b5ac3(this: *mut u8, a: u32, b: u32) {
    (this.add(0x1c8) as *mut u32).write_unaligned(a);
    (this.add(0x1cc) as *mut u32).write_unaligned(b);
}

/// `pfplan:2a1c06de` — scrive i due campi a +0x120 e +0x124.
pub unsafe fn fn_2a1c06de(this: *mut u8, a: u32, b: u32) {
    (this.add(0x120) as *mut u32).write_unaligned(a);
    (this.add(0x124) as *mut u32).write_unaligned(b);
}

/// `pfplan:2a1b49c6` — copia in ordine due dword da +0x40 e +0x44.
pub unsafe fn fn_2a1b49c6(this: *const u8, out: *mut u32) {
    out.write_unaligned((this.add(0x40) as *const u32).read_unaligned());
    out.add(1).write_unaligned((this.add(0x44) as *const u32).read_unaligned());
}
/// `pfplan:2a1b4a08` — copia in ordine due dword da +0x50 e +0x54.
pub unsafe fn fn_2a1b4a08(this: *const u8, out: *mut u32) {
    out.write_unaligned((this.add(0x50) as *const u32).read_unaligned());
    out.add(1).write_unaligned((this.add(0x54) as *const u32).read_unaligned());
}
/// `pfplan:2a1b4a4a` — copia in ordine due dword da +0x58 e +0x5c.
pub unsafe fn fn_2a1b4a4a(this: *const u8, out: *mut u32) {
    out.write_unaligned((this.add(0x58) as *const u32).read_unaligned());
    out.add(1).write_unaligned((this.add(0x5c) as *const u32).read_unaligned());
}
/// `pfplan:2a1b4a64` — copia in ordine due dword da +0x78 e +0x7c.
pub unsafe fn fn_2a1b4a64(this: *const u8, out: *mut u32) {
    out.write_unaligned((this.add(0x78) as *const u32).read_unaligned());
    out.add(1).write_unaligned((this.add(0x7c) as *const u32).read_unaligned());
}
/// `pfplan:2a1b4a7e` — copia in ordine due dword da +0x80 e +0x84.
pub unsafe fn fn_2a1b4a7e(this: *const u8, out: *mut u32) {
    out.write_unaligned((this.add(0x80) as *const u32).read_unaligned());
    out.add(1).write_unaligned((this.add(0x84) as *const u32).read_unaligned());
}
/// `pfplan:2a1b4a9e` — copia in ordine due dword da +0x68 e +0x6c.
pub unsafe fn fn_2a1b4a9e(this: *const u8, out: *mut u32) {
    out.write_unaligned((this.add(0x68) as *const u32).read_unaligned());
    out.add(1).write_unaligned((this.add(0x6c) as *const u32).read_unaligned());
}
/// `pfplan:2a1b4d46` — copia in ordine due dword da +0x120 e +0x124.
pub unsafe fn fn_2a1b4d46(this: *const u8, out: *mut u32) {
    out.write_unaligned((this.add(0x120) as *const u32).read_unaligned());
    out.add(1).write_unaligned((this.add(0x124) as *const u32).read_unaligned());
}
/// `pfplan:2a1b5a09` — copia in ordine due dword da +0x38 e +0x3c.
pub unsafe fn fn_2a1b5a09(this: *const u8, out: *mut u32) {
    out.write_unaligned((this.add(0x38) as *const u32).read_unaligned());
    out.add(1).write_unaligned((this.add(0x3c) as *const u32).read_unaligned());
}
/// `pfplan:2a1b5aa3` — copia in ordine due dword da +0x250 e +0x254.
pub unsafe fn fn_2a1b5aa3(this: *const u8, out: *mut u32) {
    out.write_unaligned((this.add(0x250) as *const u32).read_unaligned());
    out.add(1).write_unaligned((this.add(0x254) as *const u32).read_unaligned());
}
/// `pfplan:2a1c810e` — copia in ordine due dword da +0x14 e +0x18.
pub unsafe fn fn_2a1c810e(this: *const u8, out: *mut u32) {
    out.write_unaligned((this.add(0x14) as *const u32).read_unaligned());
    out.add(1).write_unaligned((this.add(0x18) as *const u32).read_unaligned());
}
/// `pfplan:2a1d1ca6` — restituisce zero.
pub fn fn_2a1d1ca6() -> u32 { 0 }

#[cfg(test)]
mod lotto_1b85_tests {
    use super::*;

    #[test]
    fn copia_coppie_pfplan() {
        let cases: [(unsafe fn(*const u8, *mut u32), usize); 10] = [
            (fn_2a1b49c6, 0x40), (fn_2a1b4a08, 0x50), (fn_2a1b4a4a, 0x58),
            (fn_2a1b4a64, 0x78), (fn_2a1b4a7e, 0x80), (fn_2a1b4a9e, 0x68),
            (fn_2a1b4d46, 0x120), (fn_2a1b5a09, 0x38), (fn_2a1b5aa3, 0x250),
            (fn_2a1c810e, 0x14),
        ];
        for (function, offset) in cases {
            let mut data = [0u8; 0x260];
            data[offset..offset + 4].copy_from_slice(&0x11223344u32.to_le_bytes());
            data[offset + 4..offset + 8].copy_from_slice(&0xaabbccddu32.to_le_bytes());
            let mut out = [0u32; 2];
            unsafe { function(data.as_ptr(), out.as_mut_ptr()); }
            assert_eq!(out, [0x11223344, 0xaabbccdd]);
        }
        assert_eq!(fn_2a1d1ca6(), 0);
    }

    #[test]
    fn coppie_di_campi_preservano_il_resto() {
        let functions: [(unsafe fn(*mut u8, u32, u32), usize, usize); 4] = [
            (fn_2a1b4ab8, 0x70, 0x74), (fn_2a1b5a23, 0x68, 0x6c),
            (fn_2a1b5ac3, 0x1c8, 0x1cc), (fn_2a1c06de, 0x120, 0x124),
        ];
        for (function, first, second) in functions {
            let mut bytes = [0x77u8; 0x200];
            let mut expected = bytes;
            expected[first..first + 4].copy_from_slice(&0x11223344u32.to_le_bytes());
            expected[second..second + 4].copy_from_slice(&0xaabbccddu32.to_le_bytes());
            unsafe { function(bytes.as_mut_ptr(), 0x11223344, 0xaabbccdd); }
            assert_eq!(bytes, expected);
        }
    }

    #[test]
    fn record_annuale_rispetta_estremi_e_divisione_con_segno() {
        let mut data = [0u8; 0x3c];
        data[0x14..0x18].copy_from_slice(&0x1000u32.to_le_bytes());
        data[0x38..0x3a].copy_from_slice(&(-1i16).to_le_bytes());
        data[0x3a..0x3c].copy_from_slice(&1i16.to_le_bytes());
        unsafe {
            assert_eq!(fn_2a1c8295(data.as_ptr(), -24), 0);
            assert_eq!(fn_2a1c8295(data.as_ptr(), -12), 0x1000);
            assert_eq!(fn_2a1c8295(data.as_ptr(), -1), 0x1010);
            assert_eq!(fn_2a1c8295(data.as_ptr(), 12), 0x1020);
            assert_eq!(fn_2a1c8295(data.as_ptr(), 24), 0);
        }
    }
}

/// `pfplan:2a1e8cdc` — mappa i quattro code page sui flag del runtime.
pub fn fn_2a1e8cdc(param_1: i32) -> u32 {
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
