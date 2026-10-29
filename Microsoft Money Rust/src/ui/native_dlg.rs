//! native_dlg — una finestra del catalogo come dialogo Win32 vero.
//!
//! Il catalogo conosce la disposizione dei 676 `RT_DIALOG` originali. Invece di
//! ridisegnarli con egui, qui il template viene riscritto in `DLGTEMPLATEEX` e
//! consegnato a `CreateDialogIndirectParamW`: posizioni, font, classi e ordine
//! di tabulazione li applica Windows con la stessa conversione DLU→pixel del
//! 1999. È l'unico modo per avere il pixel identico invece di simile.
//!
//! Il dialogo è modeless: il ciclo di messaggi è quello di winit, quindi non si
//! blocca la finestra principale.
//! shortcut: la navigazione con Tab richiederebbe `IsDialogMessage` nel ciclo
//! di winit; i controlli si usano col mouse finché non serve altro.

#![cfg(windows)]

use std::ffi::c_void;

use super::dialogs_catalog::DialogTemplate;

type Hwnd = isize;
type Hinstance = isize;

const DS_SETFONT: u32 = 0x40;
const WM_INITDIALOG: u32 = 0x0110;
const WM_COMMAND: u32 = 0x0111;
const WM_CLOSE: u32 = 0x0010;
const ICC_ALL: u32 = 0x0000_FFFF;
const SW_SHOW: i32 = 5;

#[repr(C)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct InitCommonControlsEx {
    size: u32,
    icc: u32,
}

#[repr(C)]
struct WndClassW {
    style: u32,
    lpfn_wnd_proc: isize,
    cls_extra: i32,
    wnd_extra: i32,
    instance: Hinstance,
    icon: isize,
    cursor: isize,
    background: isize,
    menu_name: *const u16,
    class_name: *const u16,
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(class: *const WndClassW) -> u16;
    fn DefWindowProcW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize;
    fn CreateDialogIndirectParamW(
        instance: Hinstance,
        template: *const c_void,
        parent: Hwnd,
        proc_: isize,
        param: isize,
    ) -> Hwnd;
    fn ShowWindow(hwnd: Hwnd, cmd: i32) -> i32;
    fn DestroyWindow(hwnd: Hwnd) -> i32;
    fn IsWindow(hwnd: Hwnd) -> i32;
    fn GetWindowRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
    fn GetDlgItem(hwnd: Hwnd, id: i32) -> Hwnd;
    fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> isize;
}

#[link(name = "comctl32")]
extern "system" {
    fn InitCommonControlsEx(icc: *const InitCommonControlsEx) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> Hinstance;
}

#[repr(C)]
pub struct Msg {
    hwnd: Hwnd,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    pt_x: i32,
    pt_y: i32,
}

/// Toglie i marcatori di formattazione di Money (`{{fnts=2}}`): l'originale li
/// interpretava come cambio di font, il controllo nativo li stamperebbe
/// letterali.
pub fn plain_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        match rest[start..].find("}}") {
            Some(end) => rest = &rest[start + end + 2..],
            None => {
                out.push_str(&rest[start..]);
                return out;
            }
        }
    }
    out.push_str(rest);
    out
}

fn wide(s: &str) -> Vec<u8> {
    let mut out: Vec<u8> = s.encode_utf16().flat_map(|c| c.to_le_bytes()).collect();
    out.extend_from_slice(&[0, 0]);
    out
}

fn word(buf: &mut Vec<u8>, v: i32) {
    buf.extend_from_slice(&(v as i16).to_le_bytes());
}

/// DLGTEMPLATEEX del template: è il formato che Windows legge da sempre.
pub fn template_bytes(t: &DialogTemplate) -> Vec<u8> {
    let mut b = Vec::with_capacity(1024 + t.controls.len() * 64);
    b.extend_from_slice(&1u16.to_le_bytes()); // dlgVer
    b.extend_from_slice(&0xFFFFu16.to_le_bytes()); // signature
    b.extend_from_slice(&t.help_id.to_le_bytes());
    b.extend_from_slice(&t.ex_style.to_le_bytes());
    b.extend_from_slice(&(t.style | DS_SETFONT).to_le_bytes());
    b.extend_from_slice(&(t.controls.len() as u16).to_le_bytes());
    for v in [t.x, t.y, t.w, t.h] {
        word(&mut b, v);
    }
    word(&mut b, 0); // nessun menu
    word(&mut b, 0); // classe di finestra predefinita
    b.extend(wide(&t.title));
    // Blocco DS_SETFONT: punto, peso, corsivo, charset, nome.
    word(&mut b, t.font_size as i32);
    word(&mut b, t.font_weight as i32);
    b.push(if t.font_italic { 1 } else { 0 });
    b.push(t.font_charset);
    b.extend(wide(&t.font));

    for c in &t.controls {
        while b.len() % 4 != 0 {
            b.push(0);
        }
        b.extend_from_slice(&c.help_id.to_le_bytes());
        b.extend_from_slice(&c.ex_style.to_le_bytes());
        b.extend_from_slice(&c.style_bits.to_le_bytes());
        for v in [c.x, c.y, c.w, c.h] {
            word(&mut b, v);
        }
        b.extend_from_slice(&(c.id as u32).to_le_bytes());
        b.extend(wide(&c.class));
        b.extend(wide(&plain_text(&c.text)));
        word(&mut b, 0); // dati di creazione extra
    }
    while b.len() % 4 != 0 {
        b.push(0);
    }
    b
}

/// Classi che Windows conosce da solo; le altre (le finestre proprietarie di
/// Money) vengono registrate come segnaposto vuoti, così il dialogo nasce e la
/// geometria resta misurabile.
fn register_missing_classes(t: &DialogTemplate) {
    let known = [
        "BUTTON", "STATIC", "EDIT", "COMBOBOX", "LISTBOX", "SCROLLBAR",
        "SysListView32", "SysTreeView32", "SysHeader32", "SysTabControl32",
        "SysDateTimePick32", "SysMonthCal32", "msctls_trackbar32",
        "msctls_updown32", "msctls_progress32", "msctls_statusbar32",
        "msctls_hotkey32", "RichEdit20W", "RICHEDIT",
    ];
    let instance = unsafe { GetModuleHandleW(std::ptr::null()) };
    for c in &t.controls {
        if known.iter().any(|k| k.eq_ignore_ascii_case(&c.class)) {
            continue;
        }
        let name: Vec<u16> = c.class.encode_utf16().chain(std::iter::once(0)).collect();
        let class = WndClassW {
            style: 0,
            lpfn_wnd_proc: DefWindowProcW as *const () as isize,
            cls_extra: 0,
            wnd_extra: 0,
            instance,
            icon: 0,
            cursor: 0,
            background: 16, // COLOR_BTNFACE + 1
            menu_name: std::ptr::null(),
            class_name: name.as_ptr(),
        };
        unsafe {
            RegisterClassW(&class);
        }
    }
}

unsafe extern "system" fn dialog_proc(hwnd: Hwnd, msg: u32, wparam: usize, _lparam: isize) -> isize {
    match msg {
        WM_INITDIALOG => 1,
        // Modeless: si distrugge, non si chiude con EndDialog.
        WM_COMMAND => {
            let id = wparam & 0xFFFF;
            if id == 1 || id == 2 {
                DestroyWindow(hwnd);
                return 1;
            }
            0
        }
        WM_CLOSE => {
            DestroyWindow(hwnd);
            1
        }
        _ => 0,
    }
}

/// Apre il template come finestra di Windows, figlia della finestra dell'app
/// quando c'è. Restituisce l'handle.
pub fn open(t: &DialogTemplate) -> std::io::Result<isize> {
    let template = template_bytes(t);
    super::native::install();
    let parent = super::native::hwnd();
    unsafe {
        let icc = InitCommonControlsEx {
            size: std::mem::size_of::<InitCommonControlsEx>() as u32,
            icc: ICC_ALL,
        };
        InitCommonControlsEx(&icc);
        register_missing_classes(t);
        let hwnd = CreateDialogIndirectParamW(
            GetModuleHandleW(std::ptr::null()),
            template.as_ptr() as *const c_void,
            parent,
            dialog_proc as *const () as isize,
            0,
        );
        if hwnd == 0 {
            return Err(std::io::Error::last_os_error());
        }
        ShowWindow(hwnd, SW_SHOW);
        Ok(hwnd)
    }
}

/// Geometria reale dei controlli: (id, classe, x, y, larghezza, altezza).
/// Serve a verificare che il pixel venga dalla conversione DLU del template.
pub fn geometry(hwnd: isize, t: &DialogTemplate) -> Vec<(i64, String, i32, i32, i32, i32)> {
    let mut out = Vec::new();
    let mut parent = Rect { left: 0, top: 0, right: 0, bottom: 0 };
    unsafe {
        GetWindowRect(hwnd, &mut parent);
        for c in &t.controls {
            if c.id <= 0 || c.id == 0xFFFF {
                continue;
            }
            let child = GetDlgItem(hwnd, c.id as i32);
            if child == 0 {
                continue;
            }
            let mut r = Rect { left: 0, top: 0, right: 0, bottom: 0 };
            GetWindowRect(child, &mut r);
            out.push((
                c.id,
                c.class.clone(),
                r.left - parent.left,
                r.top - parent.top,
                r.right - r.left,
                r.bottom - r.top,
            ));
        }
    }
    out
}

/// Ciclo di messaggi per chi non ne ha uno (il binario di prova).
pub fn pump_until_closed(hwnd: isize) {
    let mut msg = Msg { hwnd: 0, message: 0, wparam: 0, lparam: 0, time: 0, pt_x: 0, pt_y: 0 };
    unsafe {
        while IsWindow(hwnd) != 0 && GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::dialogs_catalog::templates;

    fn by_key(module: &str, id: i64) -> &'static DialogTemplate {
        templates()
            .iter()
            .find(|t| t.module == module && t.id == id)
            .expect("template di prova presente")
    }

    #[test]
    fn intestazione_del_template() {
        let t = by_key("mnyagent", 136);
        let bytes = template_bytes(t);
        assert_eq!(&bytes[0..2], &[1, 0], "dlgVer");
        assert_eq!(&bytes[2..4], &[0xFF, 0xFF], "firma DLGTEMPLATEEX");
        let style = u32::from_le_bytes(bytes[12..16].try_into().unwrap());
        assert_eq!(style & DS_SETFONT, DS_SETFONT, "senza DS_SETFONT vince il font di sistema");
        let items = u16::from_le_bytes(bytes[16..18].try_into().unwrap());
        assert_eq!(items as usize, t.controls.len());
        assert_eq!(bytes.len() % 4, 0, "template allineato a 4 byte");
    }

    #[test]
    fn i_marcatori_di_formattazione_non_arrivano_al_controllo() {
        assert_eq!(plain_text("Utilizzo delle categorie{{fnts=2}}"), "Utilizzo delle categorie");
        assert_eq!(plain_text("{{imes=7}}12,50"), "12,50");
        assert_eq!(plain_text("nessun marcatore"), "nessun marcatore");
        // Un marcatore aperto e mai chiuso resta com'è: meglio visibile che perso.
        assert_eq!(plain_text("a{{b"), "a{{b");
    }

    #[test]
    fn tutti_i_template_hanno_un_intestazione_valida() {
        let mut checked = 0;
        for t in templates() {
            let bytes = template_bytes(t);
            assert!(bytes.len() > 22, "{}:{} tronco", t.module, t.id);
            assert_eq!(&bytes[0..2], &[1, 0]);
            assert_eq!(&bytes[2..4], &[0xFF, 0xFF]);
            let items = u16::from_le_bytes(bytes[16..18].try_into().unwrap()) as usize;
            assert_eq!(items, t.controls.len(), "{}:{} controlli", t.module, t.id);
            assert_eq!(bytes.len() % 4, 0, "{}:{} non allineato", t.module, t.id);
            checked += 1;
        }
        assert!(checked >= 600, "catalogo inatteso: {checked} template");
    }
}
