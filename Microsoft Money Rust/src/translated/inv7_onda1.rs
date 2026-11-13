//! Onda 1 del batch `inv7_0002`: accessor e predicati semplici.
//!
//! Le funzioni conservano gli offset del decompilato 32-bit. I campi che
//! contengono puntatori usano la larghezza del target x64, come dichiarato in
//! `translated::mod`; i test costruiscono buffer espliciti e non usano dati
//! sintetici per riempire tabelle o vtable.
//!
//! `compila` non significa equivalenza: questi test verificano layout e
//! valori, non il comportamento dell'originale in esecuzione.

#![allow(dead_code)]

unsafe fn read_u32(base: *const u8, offset: usize) -> u32 {
    (base.add(offset) as *const u32).read_unaligned()
}

unsafe fn write_u32(base: *mut u8, offset: usize, value: u32) {
    (base.add(offset) as *mut u32).write_unaligned(value);
}

unsafe fn read_ptr(base: *const u8, offset: usize) -> *mut u8 {
    (base.add(offset) as *const *mut u8).read_unaligned()
}

unsafe fn write_ptr(base: *mut u8, offset: usize, value: *mut u8) {
    (base.add(offset) as *mut *mut u8).write_unaligned(value);
}

/// `inv7:6003f6c0` — `CDateTZ::SupportsTimeZones` restituisce sempre 1.
pub fn fn_6003f6c0(_this: *const u8) -> i32 {
    1
}

/// `inv7:6003f703` — `CPosition::GetHeading`, puntatore a `+0x13c`.
pub unsafe fn fn_6003f703(this: *const u8) -> *mut u8 {
    read_ptr(this, 0x13c)
}

/// `inv7:6003f84d` — `CSubtotal::GetHeading`, puntatore a `+0x270`.
pub unsafe fn fn_6003f84d(this: *const u8) -> *mut u8 {
    read_ptr(this, 0x270)
}

/// `inv7:6003f831` — `CSubtotal::SetHeading`, scrive il puntatore a `+0x270`.
pub unsafe fn fn_6003f831(this: *mut u8, value: *mut u8) {
    write_ptr(this, 0x270, value);
}

/// `inv7:600470c6` — `CFindMenu::GetCachedBitmap`, `this + index*0x10 + 0x38`.
pub unsafe fn fn_600470c6(this: *const u8, index: i32) -> *mut u8 {
    this.offset(0x38 + index as isize * 0x10) as *mut u8
}

/// `inv7:6004bdcc` — imposta a `-1` il campo `+0x14` dell'oggetto a `+0x174`, se presente.
pub unsafe fn fn_6004bdcc(this: *mut u8) {
    let target = read_ptr(this, 0x174);
    if !target.is_null() {
        write_u32(target, 0x14, 0xffff_ffff);
    }
}

/// `inv7:6004c893` — `CFndrCtl::GetCachedBitmap`, `this + index*0x10 + 0x154`.
pub unsafe fn fn_6004c893(this: *const u8, index: i32) -> *mut u8 {
    this.offset(0x154 + index as isize * 0x10) as *mut u8
}

/// `inv7:6003e59f` — `CPortData::TranslateCurrency`: mask dei flag a `+0x6fc`.
pub unsafe fn fn_6003e59f(this: *const u8, mask: u32) -> u32 {
    let holder = read_ptr(this, 0x320);
    if holder.is_null() {
        return 0;
    }
    read_u32(holder, 0x6fc) & mask
}

/// `inv7:6003f4a4` — `llist::Prev`: avanza il cursore a `+4` e restituisce il nodo.
pub unsafe fn fn_6003f4a4(this: *mut u8) -> *mut u8 {
    let cursor = read_ptr(this, 0x4);
    if cursor.is_null() {
        return std::ptr::null_mut();
    }
    let next = read_ptr(cursor, 0x4);
    if next.is_null() {
        return std::ptr::null_mut();
    }
    write_ptr(this, 0x4, next);
    read_ptr(next, 0x0)
}

/// `inv7:6004a53e` — `CFndrCtl::GetMode`: modalita' annidata a `+0x230/+0x2c/+0x40`.
pub unsafe fn fn_6004a53e(this: *const u8) -> i32 {
    let holder = read_ptr(this, 0x230);
    let mode = if holder.is_null() {
        std::ptr::null_mut()
    } else {
        read_ptr(holder, 0x2c)
    };
    if mode.is_null() {
        return 0;
    }
    read_u32(mode, 0x40) as i32
}

/// `inv7:60050a32` — `CFinderScreen::SetType`: accetta solo `0..=9`, ritorna il vecchio.
pub unsafe fn fn_60050a32(this: *mut u8, value: i32) -> i32 {
    let old = read_u32(this, 0x4) as i32;
    if -1 < value && value < 10 {
        write_u32(this, 0x4, value as u32);
    }
    old
}

/// `inv7:60050bce` — `CFinderScreen::GetTicker`, vettore di puntatori annidato.
pub unsafe fn fn_60050bce(this: *const u8, index: i32) -> *mut u8 {
    let holder = read_ptr(this, 0x8);
    if holder.is_null() {
        return std::ptr::null_mut();
    }
    let vector = read_ptr(holder, 0x8);
    if vector.is_null() {
        return std::ptr::null_mut();
    }
    read_ptr(vector, index as usize * 4)
}

/// `inv7:6004e6f4` — `CFndrCtl::SetLastWosaError`: non sovrascrive zero con zero.
pub unsafe fn fn_6004e6f4(this: *mut u8, value: i32) {
    if value != 0 || read_u32(this, 0x1f0) == 0 {
        write_u32(this, 0x1f0, value as u32);
    }
}

/// `inv7:6004ca1f` — `CFndrCtl::GetContextMenu`: solo gli indici 0..=3.
pub unsafe fn fn_6004ca1f(this: *const u8, index: i32) -> *mut u8 {
    if index < 0 || 3 < index {
        return std::ptr::null_mut();
    }
    read_ptr(this, 0x198 + index as usize * 4)
}

/// `inv7:60050057` — allineamento `0` per formato zero, `2` per gli altri.
pub unsafe fn fn_60050057(this: *mut u8, format: i32) {
    write_u32(this, 0x318, if format == 0 { 0 } else { 2 });
}

/// `inv7:60043b1b` — costruttore `CMyDrag`: azzera i campi usati.
pub unsafe fn fn_60043b1b(this: *mut u8) {
    for offset in [0x0, 0x4, 0x8, 0xc, 0x10, 0x14, 0x18, 0x1c] {
        write_u32(this, offset, 0);
    }
}

/// `inv7:60043070` — `CDownload::SetParams`: quattro campi a offset fissi.
pub unsafe fn fn_60043070(
    this: *mut u8,
    param_1: i32,
    param_2: i32,
    callback: *mut u8,
    param_4: i32,
) {
    write_u32(this, 0x14, param_1 as u32);
    write_u32(this, 0x18, param_2 as u32);
    write_ptr(this, 0x20, callback);
    write_u32(this, 0x1c, param_4 as u32);
}

/// `inv7:6004bccd` — `CFndrCtl::GetColSetMenuId`: tre valori speciali.
pub unsafe fn fn_6004bccd(this: *const u8) -> i32 {
    let value = read_u32(this, 0x184) as i32;
    match value {
        -2 => 0xa4f7,
        -1 => 0xa4d8,
        _ => value.wrapping_add(0xa4d9),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn buffer(size: usize, fill: u8) -> Vec<u8> {
        vec![fill; size]
    }

    #[test]
    fn timezones_e_get_heading() {
        let mut position = buffer(0x150, 0);
        let heading = 0x1234usize as *mut u8;
        unsafe {
            assert_eq!(fn_6003f6c0(std::ptr::null()), 1);
            write_ptr(position.as_mut_ptr(), 0x13c, heading);
            assert_eq!(fn_6003f703(position.as_ptr()), heading);
        }
    }

    #[test]
    fn subtotal_heading_legge_e_scrive() {
        let mut subtotal = buffer(0x280, 0);
        let first = 0x2000usize as *mut u8;
        let second = 0x3000usize as *mut u8;
        unsafe {
            write_ptr(subtotal.as_mut_ptr(), 0x270, first);
            assert_eq!(fn_6003f84d(subtotal.as_ptr()), first);
            fn_6003f831(subtotal.as_mut_ptr(), second);
            assert_eq!(fn_6003f84d(subtotal.as_ptr()), second);
        }
    }

    #[test]
    fn bitmap_e_menu_pad() {
        let menu = buffer(0x80, 0);
        let base = menu.as_ptr();
        let e_menu = buffer(0x180, 0);
        unsafe {
            assert_eq!(fn_600470c6(base, 2), base.add(0x58) as *mut u8);
            assert_eq!(
                fn_6004c893(e_menu.as_ptr(), 1),
                e_menu.as_ptr().add(0x164) as *mut u8
            );
            let mut fndr = buffer(0x220, 0);
            let mut target = buffer(0x20, 0xff);
            write_ptr(fndr.as_mut_ptr(), 0x174, target.as_mut_ptr());
            fn_6004bdcc(fndr.as_mut_ptr());
            assert_eq!(read_u32(target.as_ptr(), 0x14), 0xffff_ffff);
        }
    }

    #[test]
    fn translate_currency_legge_la_maschera() {
        let mut outer = buffer(0x340, 0);
        let mut inner = buffer(0x700, 0);
        unsafe {
            write_ptr(outer.as_mut_ptr(), 0x320, inner.as_mut_ptr());
            write_u32(inner.as_mut_ptr(), 0x6fc, 0xf0);
            assert_eq!(fn_6003e59f(outer.as_ptr(), 0x30), 0x30);
            assert_eq!(fn_6003e59f(outer.as_ptr(), 0xff), 0xf0);
        }
    }

    #[test]
    fn prev_avanza_e_restituisce_il_nodo() {
        let mut this = buffer(0x20, 0);
        let mut current = buffer(0x20, 0);
        let mut next = buffer(0x20, 0);
        unsafe {
            write_ptr(this.as_mut_ptr(), 0x4, current.as_mut_ptr());
            write_ptr(current.as_mut_ptr(), 0x4, next.as_mut_ptr());
            write_ptr(next.as_mut_ptr(), 0x0, 0x4444usize as *mut u8);
            assert_eq!(fn_6003f4a4(this.as_mut_ptr()), 0x4444usize as *mut u8);
            assert_eq!(read_ptr(this.as_ptr(), 0x4), next.as_mut_ptr());
        }
    }

    #[test]
    fn mode_e_ticker_annidati() {
        let mut outer = buffer(0x240, 0);
        let mut holder = buffer(0x40, 0);
        let mut mode = buffer(0x50, 0);
        let mut vector = buffer(0x20, 0);
        let ticker = 0x7777usize as *mut u8;
        unsafe {
            write_ptr(outer.as_mut_ptr(), 0x230, holder.as_mut_ptr());
            write_ptr(holder.as_mut_ptr(), 0x2c, mode.as_mut_ptr());
            write_u32(mode.as_mut_ptr(), 0x40, 7);
            assert_eq!(fn_6004a53e(outer.as_ptr()), 7);

            write_ptr(outer.as_mut_ptr(), 0x8, holder.as_mut_ptr());
            write_ptr(holder.as_mut_ptr(), 0x8, vector.as_mut_ptr());
            write_ptr(vector.as_mut_ptr(), 1 * 4, ticker);
            assert_eq!(fn_60050bce(outer.as_ptr(), 1), ticker);
        }
    }

    #[test]
    fn set_type_conserva_i_limiti() {
        let mut screen = buffer(0x10, 0);
        unsafe {
            write_u32(screen.as_mut_ptr(), 0x4, 3);
            assert_eq!(fn_60050a32(screen.as_mut_ptr(), 9), 3);
            assert_eq!(read_u32(screen.as_ptr(), 0x4), 9);
            assert_eq!(fn_60050a32(screen.as_mut_ptr(), 10), 9);
            assert_eq!(read_u32(screen.as_ptr(), 0x4), 9);
        }
    }

    #[test]
    fn errore_wosa_non_sovrascrive_zero() {
        let mut fndr = buffer(0x200, 0);
        unsafe {
            fn_6004e6f4(fndr.as_mut_ptr(), 0);
            assert_eq!(read_u32(fndr.as_ptr(), 0x1f0), 0);
            fn_6004e6f4(fndr.as_mut_ptr(), 5);
            assert_eq!(read_u32(fndr.as_ptr(), 0x1f0), 5);
            fn_6004e6f4(fndr.as_mut_ptr(), 0);
            assert_eq!(read_u32(fndr.as_ptr(), 0x1f0), 5);
        }
    }

    #[test]
    fn context_menu_solo_indici_validi() {
        let mut fndr = buffer(0x1b0, 0);
        let item = 0x8888usize as *mut u8;
        unsafe {
            write_ptr(fndr.as_mut_ptr(), 0x198 + 2 * 4, item);
            assert_eq!(fn_6004ca1f(fndr.as_ptr(), 2), item);
            assert!(fn_6004ca1f(fndr.as_ptr(), -1).is_null());
            assert!(fn_6004ca1f(fndr.as_ptr(), 4).is_null());
        }
    }

    #[test]
    fn formattazione_e_menu_id() {
        let mut column = buffer(0x330, 0);
        unsafe {
            fn_60050057(column.as_mut_ptr(), 0);
            assert_eq!(read_u32(column.as_ptr(), 0x318), 0);
            fn_60050057(column.as_mut_ptr(), 7);
            assert_eq!(read_u32(column.as_ptr(), 0x318), 2);

            let mut fndr = buffer(0x190, 0);
            write_u32(fndr.as_mut_ptr(), 0x184, (-2i32) as u32);
            assert_eq!(fn_6004bccd(fndr.as_ptr()), 0xa4f7);
            write_u32(fndr.as_mut_ptr(), 0x184, (-1i32) as u32);
            assert_eq!(fn_6004bccd(fndr.as_ptr()), 0xa4d8);
            write_u32(fndr.as_mut_ptr(), 0x184, 5);
            assert_eq!(fn_6004bccd(fndr.as_ptr()), 0xa4de);
        }
    }

    #[test]
    fn drag_e_parametri_scrivono_i_campi() {
        let mut drag = buffer(0x20, 0xff);
        unsafe {
            fn_60043b1b(drag.as_mut_ptr());
            for offset in [0x0, 0x4, 0x8, 0xc, 0x10, 0x14, 0x18, 0x1c] {
                assert_eq!(read_u32(drag.as_ptr(), offset), 0);
            }

            let mut download = buffer(0x28, 0);
            let callback = 0x9999usize as *mut u8;
            fn_60043070(download.as_mut_ptr(), 11, 22, callback, 33);
            assert_eq!(read_u32(download.as_ptr(), 0x14), 11);
            assert_eq!(read_u32(download.as_ptr(), 0x18), 22);
            assert_eq!(read_u32(download.as_ptr(), 0x1c), 33);
            assert_eq!(read_ptr(download.as_ptr(), 0x20), callback);
        }
    }
}
