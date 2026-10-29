//! text_metrics — larghezza del testo in GDI, per scegliere il font giusto.
//!
//! Uso: text_metrics "testo" [altro testo…]
//! Stampa, per ogni altezza da 9 a 24 px, la larghezza in pixel di ogni stringa.

#![cfg(windows)]

use std::ffi::c_void;

type Hdc = isize;
type Hfont = isize;

#[repr(C)]
struct Size {
    cx: i32,
    cy: i32,
}

#[link(name = "user32")]
extern "system" {
    fn GetDC(hwnd: isize) -> Hdc;
    fn ReleaseDC(hwnd: isize, hdc: Hdc) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strike: u32,
        charset: u32,
        out_precision: u32,
        clip_precision: u32,
        quality: u32,
        pitch: u32,
        face: *const u16,
    ) -> Hfont;
    fn SelectObject(hdc: Hdc, obj: isize) -> isize;
    fn DeleteObject(obj: isize) -> i32;
    fn GetTextExtentPoint32W(hdc: Hdc, text: *const u16, len: i32, size: *mut Size) -> i32;
    fn CreateCompatibleDC(hdc: Hdc) -> Hdc;
    fn DeleteDC(hdc: Hdc) -> i32;
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("Uso: text_metrics \"testo\" [testo…]");
        return;
    }
    unsafe {
        let screen = GetDC(0);
        let mem = CreateCompatibleDC(screen);
        let face = wide("Tahoma");
        for height in 9..=24 {
            for weight in [400, 700] {
                let font = CreateFontW(
                    -height, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr(),
                );
                let old = SelectObject(mem, font);
                let mut line = format!("h={height:2} w={weight} ");
                for text in &args {
                    let t: Vec<u16> = text.encode_utf16().collect();
                    let mut size = Size { cx: 0, cy: 0 };
                    GetTextExtentPoint32W(mem, t.as_ptr(), t.len() as i32, &mut size);
                    line.push_str(&format!("{}={} ", text, size.cx));
                }
                println!("{line}");
                SelectObject(mem, old);
                DeleteObject(font);
            }
        }
        DeleteDC(mem);
        ReleaseDC(0, screen);
    }
    let _ = std::marker::PhantomData::<*const c_void>;
}
