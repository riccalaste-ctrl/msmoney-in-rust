//! win32 — il vocabolario di Windows: tipi, costanti e funzioni importate.
//!
//! Qui non c'è disegno né politica: solo le firme di user32/gdi32/kernel32,
//! le strutture che prendono e restituiscono, e i codici che usano. Gli altri
//! moduli del guscio li nominano attraverso la radice, senza ripetere `extern`.

use std::ffi::c_void;

pub(super) type Hwnd = isize;
pub(super) type Hdc = isize;
pub(super) type Hinstance = isize;
pub(super) type Hbrush = isize;
pub(super) type Hfont = isize;
pub(super) type Hmenu = isize;
pub(super) type Hicon = isize;
pub(super) type Hcursor = isize;
pub(super) type Hpen = isize;

/// Allineamento del testo per `SetTextAlign`: ancoraggio a destra.
pub(super) const TA_RIGHT: u32 = 0x0002;
pub(super) const TA_TOP: u32 = 0x0000;

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Rect {
    pub(super) left: i32,
    pub(super) top: i32,
    pub(super) right: i32,
    pub(super) bottom: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(super) struct Point {
    pub(super) x: i32,
    pub(super) y: i32,
}

#[repr(C)]
pub(super) struct BitmapInfoHeader {
    pub(super) size: u32,
    pub(super) width: i32,
    pub(super) height: i32,
    pub(super) planes: u16,
    pub(super) bit_count: u16,
    pub(super) compression: u32,
    pub(super) size_image: u32,
    pub(super) x_pels: i32,
    pub(super) y_pels: i32,
    pub(super) clr_used: u32,
    pub(super) clr_important: u32,
}

#[repr(C)]
pub(super) struct BitmapInfo {
    pub(super) header: BitmapInfoHeader,
    pub(super) colors: [u32; 3],
}

#[repr(C)]
pub(super) struct Size {
    pub(super) cx: i32,
    pub(super) cy: i32,
}

#[repr(C)]
pub(super) struct PaintStruct {
    pub(super) hdc: Hdc,
    pub(super) erase: i32,
    pub(super) paint: Rect,
    pub(super) restore: i32,
    pub(super) inc_update: i32,
    pub(super) reserved: [u8; 32],
}

#[repr(C)]
pub(super) struct Msg {
    pub(super) hwnd: Hwnd,
    pub(super) message: u32,
    pub(super) wparam: usize,
    pub(super) lparam: isize,
    pub(super) time: u32,
    pub(super) pt_x: i32,
    pub(super) pt_y: i32,
}

#[repr(C)]
pub(super) struct WndClassW {
    pub(super) style: u32,
    pub(super) lpfn_wnd_proc: isize,
    pub(super) cls_extra: i32,
    pub(super) wnd_extra: i32,
    pub(super) instance: Hinstance,
    pub(super) icon: isize,
    pub(super) cursor: isize,
    pub(super) background: isize,
    pub(super) menu_name: *const u16,
    pub(super) class_name: *const u16,
}

#[link(name = "user32")]
extern "system" {
    pub(super) fn RegisterClassW(class: *const WndClassW) -> u16;
    pub(super) fn CreateWindowExW(
        ex_style: u32,
        class: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: Hwnd,
        menu: Hmenu,
        instance: Hinstance,
        param: *const c_void,
    ) -> Hwnd;
    pub(super) fn DefWindowProcW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize;
    pub(super) fn ShowWindow(hwnd: Hwnd, cmd: i32) -> i32;
    pub(super) fn SetForegroundWindow(hwnd: Hwnd) -> i32;
    pub(super) fn UpdateWindow(hwnd: Hwnd) -> i32;
    pub(super) fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
    pub(super) fn TranslateMessage(msg: *const Msg) -> i32;
    pub(super) fn DispatchMessageW(msg: *const Msg) -> isize;
    pub(super) fn PostQuitMessage(code: i32);
    pub(super) fn BeginPaint(hwnd: Hwnd, ps: *mut PaintStruct) -> Hdc;
    pub(super) fn EndPaint(hwnd: Hwnd, ps: *const PaintStruct) -> i32;
    pub(super) fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
    pub(super) fn CreateMenu() -> Hmenu;
    pub(super) fn CreatePopupMenu() -> Hmenu;
    pub(super) fn AppendMenuW(menu: Hmenu, flags: u32, id: usize, text: *const u16) -> i32;
    #[allow(dead_code)]
    pub(super) fn GetMenuItemCount(menu: Hmenu) -> i32;
    #[allow(dead_code)]
    pub(super) fn GetSubMenu(menu: Hmenu, position: i32) -> Hmenu;
    #[allow(dead_code)]
    pub(super) fn GetMenuItemID(menu: Hmenu, position: i32) -> i32;
    #[allow(dead_code)]
    pub(super) fn DestroyMenu(menu: Hmenu) -> i32;
    pub(super) fn GetDC(hwnd: Hwnd) -> Hdc;
    pub(super) fn ReleaseDC(hwnd: Hwnd, hdc: Hdc) -> i32;
    pub(super) fn DestroyWindow(hwnd: Hwnd) -> i32;
    pub(super) fn DialogBoxIndirectParamW(
        instance: Hinstance,
        template: *const u16,
        parent: Hwnd,
        proc_: isize,
        param: isize,
    ) -> isize;
    pub(super) fn EndDialog(hwnd: Hwnd, result: isize) -> i32;
    // Solo il collaudo del template crea il dialogo senza aprirlo.
    #[cfg(test)]
    pub(super) fn CreateDialogIndirectParamW(
        instance: Hinstance,
        template: *const c_void,
        parent: Hwnd,
        proc_: isize,
        param: isize,
    ) -> Hwnd;
    pub(super) fn LoadCursorW(instance: Hinstance, name: *const u16) -> isize;
    pub(super) fn LoadIconW(instance: Hinstance, name: *const u16) -> Hicon;
    pub(super) fn SetCursor(cursor: Hcursor) -> Hcursor;
    pub(super) fn GetKeyState(virt_key: i32) -> i16;
    pub(super) fn FillRect(hdc: Hdc, rect: *const Rect, brush: Hbrush) -> i32;
    pub(super) fn TextOutW(hdc: Hdc, x: i32, y: i32, text: *const u16, len: i32) -> i32;
    pub(super) fn GrayStringW(
        hdc: Hdc,
        brush: Hbrush,
        output: isize,
        data: isize,
        count: i32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
    ) -> i32;
    pub(super) fn GetTextExtentPoint32W(
        hdc: Hdc,
        text: *const u16,
        len: i32,
        size: *mut Size,
    ) -> i32;
    pub(super) fn SetTextCharacterExtra(hdc: Hdc, extra: i32) -> i32;
    pub(super) fn SetWindowLongPtrW(hwnd: Hwnd, index: i32, value: isize) -> isize;
    pub(super) fn GetWindowLongPtrW(hwnd: Hwnd, index: i32) -> isize;
    pub(super) fn InvalidateRect(hwnd: Hwnd, rect: *const Rect, erase: i32) -> i32;
    pub(super) fn MessageBoxW(hwnd: Hwnd, text: *const u16, caption: *const u16, flags: u32)
        -> i32;
    pub(super) fn PostMessageW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> i32;
    pub(super) fn AdjustWindowRectEx(rect: *mut Rect, style: u32, menu: i32, ex_style: u32) -> i32;
    pub(super) fn SetWindowPos(
        hwnd: Hwnd,
        after: Hwnd,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        flags: u32,
    ) -> i32;
    pub(super) fn GetSystemMetrics(index: i32) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    pub(super) fn ShellExecuteW(
        hwnd: Hwnd,
        verb: *const u16,
        file: *const u16,
        parameters: *const u16,
        directory: *const u16,
        show: i32,
    ) -> isize;
}

#[link(name = "gdi32")]
extern "system" {
    pub(super) fn CreateSolidBrush(color: u32) -> Hbrush;
    pub(super) fn CreatePen(style: i32, width: i32, color: u32) -> Hpen;
    pub(super) fn GetStockObject(index: i32) -> isize;
    pub(super) fn CreateFontW(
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
    pub(super) fn SelectObject(hdc: Hdc, obj: isize) -> isize;
    pub(super) fn DeleteObject(obj: isize) -> i32;
    pub(super) fn SetTextColor(hdc: Hdc, color: u32) -> u32;
    pub(super) fn SetBkMode(hdc: Hdc, mode: i32) -> i32;
    pub(super) fn SetTextAlign(hdc: Hdc, align: u32) -> u32;
    pub(super) fn CreateCompatibleDC(hdc: Hdc) -> Hdc;
    pub(super) fn DeleteDC(hdc: Hdc) -> i32;
    pub(super) fn GetPixel(hdc: Hdc, x: i32, y: i32) -> u32;
    pub(super) fn CreateDIBSection(
        hdc: Hdc,
        info: *const BitmapInfo,
        usage: u32,
        bits: *mut *mut c_void,
        section: isize,
        offset: u32,
    ) -> isize;
    pub(super) fn BitBlt(
        dst: Hdc,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        src: Hdc,
        sx: i32,
        sy: i32,
        rop: u32,
    ) -> i32;
    pub(super) fn Polygon(hdc: Hdc, points: *const Point, count: i32) -> i32;
    pub(super) fn Pie(
        hdc: Hdc,
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
    ) -> i32;
    pub(super) fn SaveDC(hdc: Hdc) -> i32;
    pub(super) fn RestoreDC(hdc: Hdc, saved: i32) -> i32;
    pub(super) fn IntersectClipRect(hdc: Hdc, left: i32, top: i32, right: i32, bottom: i32) -> i32;
    pub(super) fn Ellipse(hdc: Hdc, left: i32, top: i32, right: i32, bottom: i32) -> i32;
    pub(super) fn RoundRect(
        hdc: Hdc,
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
        width: i32,
        height: i32,
    ) -> i32;
    pub(super) fn MoveToEx(hdc: Hdc, x: i32, y: i32, previous: *mut Point) -> i32;
    pub(super) fn LineTo(hdc: Hdc, x: i32, y: i32) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    pub(super) fn GetModuleHandleW(name: *const u16) -> Hinstance;
    pub(super) fn LoadLibraryW(name: *const u16) -> Hinstance;
    pub(super) fn GetProcAddress(module: Hinstance, name: *const u8) -> *const std::ffi::c_void;
}

pub(super) const GWLP_USERDATA: i32 = -21;
pub(super) const WM_DESTROY: u32 = 0x0002;
pub(super) const WM_CLOSE: u32 = 0x0010;
pub(super) const WM_PAINT: u32 = 0x000F;
pub(super) const WM_ERASEBKGND: u32 = 0x0014;
pub(super) const WM_MOUSEMOVE: u32 = 0x0200;
pub(super) const WM_LBUTTONDOWN: u32 = 0x0201;
pub(super) const WM_MOUSEWHEEL: u32 = 0x020A;
pub(super) const WM_SETCURSOR: u32 = 0x0020;
pub(super) const WM_GETMINMAXINFO: u32 = 0x0024;
pub(super) const WM_KEYDOWN: u32 = 0x0100;
pub(super) const WM_SYSKEYDOWN: u32 = 0x0104;
pub(super) const WM_CHAR: u32 = 0x0102;
pub(super) const WM_COMMAND: u32 = 0x0111;
pub(super) const WM_INITDIALOG: u32 = 0x0110;
pub(super) const CMD_BASE: usize = 4000;
pub(super) const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
pub(super) const WS_POPUP: u32 = 0x8000_0000;
pub(super) const WS_CAPTION: u32 = 0x00C0_0000;
pub(super) const WS_SYSMENU: u32 = 0x0008_0000;
pub(super) const WS_CHILD: u32 = 0x4000_0000;
pub(super) const WS_VISIBLE: u32 = 0x1000_0000;
pub(super) const WS_CLIPCHILDREN: u32 = 0x0200_0000;
pub(super) const WS_TABSTOP: u32 = 0x0001_0000;
pub(super) const DS_MODALFRAME: u32 = 0x0000_0080;
pub(super) const DS_SETFONT: u32 = 0x0000_0040;
pub(super) const DS_CENTER: u32 = 0x0000_0800;
pub(super) const BS_DEFPUSHBUTTON: u32 = 0x0000_0001;
pub(super) const SWP_NOSIZE: u32 = 0x0001;
pub(super) const SWP_NOMOVE: u32 = 0x0002;
pub(super) const SWP_NOZORDER: u32 = 0x0004;
pub(super) const SWP_NOACTIVATE: u32 = 0x0010;
pub(super) const SM_CYMENU: i32 = 15;
pub(super) const SW_SHOW: i32 = 5;
pub(super) const SW_MAXIMIZE: i32 = 3;
pub(super) const MF_STRING: u32 = 0;
pub(super) const MF_POPUP: u32 = 0x0010;
pub(super) const MF_SEPARATOR: u32 = 0x0800;
pub(super) const TRANSPARENT: i32 = 1;
pub(super) const SRCCOPY: u32 = 0x00CC_0020;
pub(super) const IDC_ARROW: *const u16 = 32512 as *const u16;
pub(super) const IDC_HAND: *const u16 = 32649 as *const u16;
pub(super) const NULL_PEN: i32 = 8;

pub(super) fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}
