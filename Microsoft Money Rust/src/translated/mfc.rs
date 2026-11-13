//! Primitive condivise dalle traduzioni 1:1.
//!
//! I moduli tradotti mantengono gli offset del binario 32-bit: i campi si
//! leggono e scrivono per offset su memoria grezza, mai con struct Rust che
//! cambierebbero il layout sul target x64. Queste funzioni sono l'unico punto
//! in cui l'accesso a larghezza fissa viene implementato.

/// Legge una dword a `offset` dal puntatore.
pub(crate) unsafe fn rd32(ptr: *const u8, offset: usize) -> u32 {
    *(ptr.add(offset) as *const u32)
}

/// Scrive una dword a `offset` dal puntatore.
pub(crate) unsafe fn wr32(ptr: *mut u8, offset: usize, value: u32) {
    *(ptr.add(offset) as *mut u32) = value;
}

/// Copia `count` byte, come il `memcpy` del decompilato.
pub(crate) unsafe fn cp(dst: *mut u8, src: *const u8, count: usize) {
    std::ptr::copy(src, dst, count);
}

/// Legge un `double` a `offset` dal puntatore.
/// L'offset puo' essere disallineato (es. `CDate+4`), come sul binario x86.
pub(crate) unsafe fn rdf64(ptr: *const u8, offset: usize) -> f64 {
    (ptr.add(offset) as *const f64).read_unaligned()
}

/// Scrive un `double` a `offset` dal puntatore.
pub(crate) unsafe fn wrf64(ptr: *mut u8, offset: usize, value: f64) {
    (ptr.add(offset) as *mut f64).write_unaligned(value);
}
