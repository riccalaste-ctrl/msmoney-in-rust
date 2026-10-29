//! native.rs — comportamento nativo della barra del titolo disegnata da Money.
//!
//! La finestra è creata senza decorazioni (`with_decorations(false)`), quindi
//! Windows non sa che i primi 22 pixel sono una barra del titolo: senza questo
//! aggancio mancano il trascinamento di sistema, l'Aero Snap (trascinare sul
//! bordo dello schermo) e il doppio clic per ingrandire/ripristinare.
//!
//! Qui la finestra viene trovata per PID/titolo e la procedura di finestra di
//! winit viene incatenata: nella fascia della barra del titolo (esclusi i
//! pulsanti a destra) `WM_NCHITTEST` risponde `HTCAPTION`, e tutto il resto
//! continua a passare alla procedura originale.

#![cfg(windows)]

use std::sync::atomic::{AtomicIsize, Ordering};

type Hwnd = isize;
type WndProc = unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize;

const GWL_WNDPROC: i32 = -4;
const GCL_STYLE: i32 = -26;
const CS_DROPSHADOW: isize = 0x0002_0000;
const WM_NCHITTEST: u32 = 0x0084;
const WM_NCDESTROY: u32 = 0x0082;
const HTCAPTION: isize = 2;
const TITLE_BAR_HEIGHT: f32 = 22.0;
const BUTTONS_WIDTH: f32 = 58.0;

#[repr(C)]
#[derive(Default)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
#[derive(Default)]
struct Point {
    x: i32,
    y: i32,
}

#[link(name = "user32")]
extern "system" {
    fn EnumWindows(cb: unsafe extern "system" fn(Hwnd, isize) -> i32, lparam: isize) -> i32;
    fn IsWindowVisible(hwnd: Hwnd) -> i32;
    fn GetWindowTextW(hwnd: Hwnd, buf: *mut u16, max: i32) -> i32;
    fn GetWindowThreadProcessId(hwnd: Hwnd, pid: *mut u32) -> u32;
    fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
    fn ScreenToClient(hwnd: Hwnd, point: *mut Point) -> i32;
    fn SetWindowLongPtrW(hwnd: Hwnd, index: i32, value: isize) -> isize;
    fn SetClassLongPtrW(hwnd: Hwnd, index: i32, value: isize) -> isize;
    fn CallWindowProcW(
        old: WndProc,
        hwnd: Hwnd,
        msg: u32,
        wparam: usize,
        lparam: isize,
    ) -> isize;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcessId() -> u32;
}

static OLD_PROC: AtomicIsize = AtomicIsize::new(0);
static HWND: AtomicIsize = AtomicIsize::new(0);

unsafe extern "system" fn window_proc(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize {
    if msg == WM_NCHITTEST {
        let mut rect = Rect::default();
        if GetClientRect(hwnd, &mut rect) != 0 {
            let mut point = Point {
                x: (lparam & 0xFFFF) as i16 as i32,
                y: ((lparam >> 16) & 0xFFFF) as i16 as i32,
            };
            if ScreenToClient(hwnd, &mut point) != 0 {
                let width = (rect.right - rect.left) as f32;
                let hit = point.y >= 0
                    && (point.y as f32) < TITLE_BAR_HEIGHT
                    && point.x >= 0
                    && (point.x as f32) < width - BUTTONS_WIDTH;
                if hit {
                    return HTCAPTION;
                }
            }
        }
    }

    let old = OLD_PROC.load(Ordering::Relaxed);
    if old == 0 {
        return 0;
    }
    // La procedura originale è quella di winit: va richiamata sempre.
    let result = unsafe {
        CallWindowProcW(
            std::mem::transmute::<isize, WndProc>(old),
            hwnd,
            msg,
            wparam,
            lparam,
        )
    };
    if msg == WM_NCDESTROY {
        OLD_PROC.store(0, Ordering::Relaxed);
        HWND.store(0, Ordering::Relaxed);
    }
    result
}

unsafe extern "system" fn find_window(hwnd: Hwnd, lparam: isize) -> i32 {
    let target = lparam as *mut Hwnd;
    if IsWindowVisible(hwnd) == 0 {
        return 1;
    }
    let mut pid = 0u32;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid != GetCurrentProcessId() {
        return 1;
    }
    let mut buf = [0u16; 128];
    let len = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
    if len <= 0 {
        return 1;
    }
    let title = String::from_utf16_lossy(&buf[..len as usize]);
    if title.contains("Microsoft Money") {
        *target = hwnd;
        return 0;
    }
    1
}

/// Aggancia la procedura di finestra: idempotente, sicura da chiamare a ogni
/// fotogramma (il lavoro vero avviene una sola volta).
pub fn install() {
    if OLD_PROC.load(Ordering::Relaxed) != 0 {
        return;
    }
    unsafe {
        let mut hwnd: Hwnd = 0;
        EnumWindows(find_window, &mut hwnd as *mut Hwnd as isize);
        if hwnd == 0 {
            return;
        }
        let proc_ptr = window_proc as WndProc as usize as isize;
        let old = SetWindowLongPtrW(hwnd, GWL_WNDPROC, proc_ptr);
        if old == 0 {
            return;
        }
        OLD_PROC.store(old, Ordering::Relaxed);
        HWND.store(hwnd, Ordering::Relaxed);
        // Bordo d'ombra classico di Windows per le finestre senza decorazioni.
        SetClassLongPtrW(hwnd, GCL_STYLE, CS_DROPSHADOW);
    }
}

/// Finestra agganciata (0 se non ancora installata): usata dai test manuali.
pub fn hwnd() -> isize {
    HWND.load(Ordering::Relaxed)
}

/// Larghezza dei pulsanti riduci/ingrandisci/chiudi nella barra del titolo.
pub fn title_buttons_width() -> f32 {
    BUTTONS_WIDTH
}
