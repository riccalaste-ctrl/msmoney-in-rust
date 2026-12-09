//! window — la finestra di installazione del setup.
//!
//! Doppio clic su `Money2000-Setup-*.exe`: una finestra Win32 con la cartella
//! di installazione, **Installa**, **Disinstalla** e **Annulla**. Gli
//! argomenti del setup restano la via silenziosa per script e test.

use std::path::PathBuf;
use std::process::ExitCode;

use microsoft_money_rust::setup::{Mode, Options};

use crate::windows::{installed_here, message_box, run_install, run_uninstall};

type Hwnd = isize;
type Hinstance = isize;

const WS_CAPTION: u32 = 0x00C0_0000;
const WS_SYSMENU: u32 = 0x0008_0000;
const WS_MINIMIZEBOX: u32 = 0x0002_0000;
const WS_CHILD: u32 = 0x4000_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_TABSTOP: u32 = 0x0001_0000;
const WS_BORDER: u32 = 0x0080_0000;
const ES_AUTOHSCROLL: u32 = 0x0080;
const BS_PUSHBUTTON: u32 = 0x0000_0000;
const BS_DEFPUSHBUTTON: u32 = 0x0000_0001;

const WM_DESTROY: u32 = 0x0002;
const WM_CLOSE: u32 = 0x0010;
const WM_COMMAND: u32 = 0x0111;
const WM_SETFONT: u32 = 0x0030;
const GWLP_USERDATA: i32 = -21;
const COLOR_BTNFACE: i32 = 15;
const SW_SHOW: i32 = 5;
const DEFAULT_GUI_FONT: i32 = 17;
const MB_YESNO: u32 = 0x4;
const MB_ICONQUESTION: u32 = 0x20;
const MB_ICONINFORMATION: u32 = 0x40;
const MB_ICONERROR: u32 = 0x10;
const IDYES: i32 = 6;

const ID_INSTALL: usize = 1;
const ID_UNINSTALL: usize = 2;
const ID_CLOSE: usize = 3;

#[repr(C)]
struct WndClassW {
    style: u32,
    lpfn_wnd_proc: Option<unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize>,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: Hinstance,
    h_icon: isize,
    h_cursor: isize,
    hbr_background: isize,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
}

#[repr(C)]
#[derive(Default)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
#[derive(Default)]
struct Msg {
    hwnd: Hwnd,
    message: u32,
    w_param: usize,
    l_param: isize,
    time: u32,
    pt: Point,
    private: u32,
}

#[link(name = "user32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> Hinstance;
    fn RegisterClassW(class: *const WndClassW) -> u16;
    fn CreateWindowExW(
        ex_style: u32,
        class: *const u16,
        name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Hwnd,
        menu: isize,
        instance: Hinstance,
        param: *mut std::ffi::c_void,
    ) -> Hwnd;
    fn ShowWindow(hwnd: Hwnd, cmd: i32) -> i32;
    fn UpdateWindow(hwnd: Hwnd) -> i32;
    fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> isize;
    fn DefWindowProcW(hwnd: Hwnd, msg: u32, wp: usize, lp: isize) -> isize;
    fn DestroyWindow(hwnd: Hwnd) -> i32;
    fn PostQuitMessage(code: i32);
    fn GetSystemMetrics(index: i32) -> i32;
    fn SendMessageW(hwnd: Hwnd, msg: u32, wp: usize, lp: isize) -> isize;
    fn GetWindowTextLengthW(hwnd: Hwnd) -> i32;
    fn GetWindowTextW(hwnd: Hwnd, buf: *mut u16, max: i32) -> i32;
    fn SetWindowTextW(hwnd: Hwnd, text: *const u16) -> i32;
    fn SetWindowLongPtrW(hwnd: Hwnd, index: i32, value: isize) -> isize;
    fn GetWindowLongPtrW(hwnd: Hwnd, index: i32) -> isize;
    fn LoadCursorW(instance: Hinstance, name: *const u16) -> isize;
    fn LoadIconW(instance: Hinstance, name: *const u16) -> isize;
    fn SetProcessDPIAware() -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn GetStockObject(index: i32) -> isize;
    fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strikeout: u32,
        charset: u32,
        out_precision: u32,
        clip_precision: u32,
        quality: u32,
        pitch: u32,
        face: *const u16,
    ) -> isize;
}

/// Quello che la finestra deve ricordare fra un messaggio e l'altro.
struct Ui {
    edit: Hwnd,
    status: Hwnd,
    installed: Option<PathBuf>,
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn install_window(options: &Options) -> ExitCode {
    unsafe {
        SetProcessDPIAware();
        let instance = GetModuleHandleW(std::ptr::null());
        let class_name = wide("Money2000SetupWindow");
        let mut icon = LoadIconW(instance, 1 as *const u16);
        if icon == 0 {
            icon = LoadIconW(0, 32512 as *const u16);
        }
        let class = WndClassW {
            style: 0,
            lpfn_wnd_proc: Some(window_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: instance,
            h_icon: icon,
            h_cursor: LoadCursorW(0, 32512 as *const u16),
            hbr_background: (COLOR_BTNFACE + 1) as isize,
            lpsz_menu_name: std::ptr::null(),
            lpsz_class_name: class_name.as_ptr(),
        };
        RegisterClassW(&class);

        let title = wide("Microsoft Money 2000 — Installazione");
        let width = 560;
        let height = 320;
        let screen_w = GetSystemMetrics(0);
        let screen_h = GetSystemMetrics(1);
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
            (screen_w - width) / 2,
            (screen_h - height) / 2,
            width,
            height,
            0,
            0,
            instance,
            std::ptr::null_mut(),
        );
        if hwnd == 0 {
            message_box("Finestra di installazione non creata.", MB_ICONERROR);
            return ExitCode::FAILURE;
        }

        let ui = Box::into_raw(Box::new(Ui {
            edit: 0,
            status: 0,
            installed: installed_here(),
        }));
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, ui as isize);
        create_controls(hwnd, instance, &mut *ui, options);

        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);

        let mut msg = Msg::default();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        drop(Box::from_raw(ui));
        ExitCode::SUCCESS
    }
}

unsafe fn create_controls(hwnd: Hwnd, instance: Hinstance, ui: &mut Ui, options: &Options) {
    let font = GetStockObject(DEFAULT_GUI_FONT);
    let heading_font = CreateFontW(
        -20,
        0,
        0,
        0,
        700,
        0,
        0,
        0,
        1,
        0,
        0,
        5,
        0,
        wide("Segoe UI").as_ptr(),
    );
    let label = |class: &str, text: &str, style: u32, x: i32, y: i32, w: i32, h: i32| -> Hwnd {
        let style = style | WS_CHILD | WS_VISIBLE;
        let ctl = CreateWindowExW(
            0,
            wide(class).as_ptr(),
            wide(text).as_ptr(),
            style,
            x,
            y,
            w,
            h,
            hwnd,
            0,
            instance,
            std::ptr::null_mut(),
        );
        SendMessageW(ctl, WM_SETFONT, font as usize, 1);
        ctl
    };

    let heading = label("STATIC", "Microsoft Money 2000", 0, 20, 16, 500, 28);
    SendMessageW(heading, WM_SETFONT, heading_font as usize, 1);
    label(
        "STATIC",
        "Edizione Rust 8.0 — installazione per utente, senza amministratore.",
        0,
        20,
        46,
        510,
        20,
    );
    label("STATIC", "Cartella di installazione:", 0, 20, 84, 320, 18);

    let default_dir = options
        .dir
        .clone()
        .or_else(|| ui.installed.clone())
        .unwrap_or_else(microsoft_money_rust::install::default_install_dir);
    ui.edit = label(
        "EDIT",
        &default_dir.display().to_string(),
        WS_CHILD | WS_VISIBLE | WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL,
        20,
        104,
        510,
        24,
    );

    let button = |text: &str, x: i32, id: usize, default: bool| -> Hwnd {
        let style = WS_CHILD
            | WS_VISIBLE
            | WS_TABSTOP
            | if default { BS_DEFPUSHBUTTON } else { BS_PUSHBUTTON };
        CreateWindowExW(
            0,
            wide("BUTTON").as_ptr(),
            wide(text).as_ptr(),
            style,
            x,
            148,
            116,
            30,
            hwnd,
            id as isize,
            instance,
            std::ptr::null_mut(),
        )
    };
    for (text, x, id, default) in [
        ("Installa", 20, ID_INSTALL, true),
        ("Disinstalla", 146, ID_UNINSTALL, false),
        ("Annulla", 272, ID_CLOSE, false),
    ] {
        let button = button(text, x, id, default);
        SendMessageW(button, WM_SETFONT, font as usize, 1);
    }

    let status = match &ui.installed {
        Some(dir) => format!("Già installato in {}.", dir.display()),
        None => "Pronto per l'installazione.".to_string(),
    };
    ui.status = label("STATIC", &status, 0, 20, 196, 510, 64);
}

unsafe extern "system" fn window_proc(hwnd: Hwnd, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        WM_COMMAND => {
            let id = (wp & 0xFFFF) as usize;
            let state = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Ui;
            if state.is_null() {
                return 0;
            }
            match id {
                ID_INSTALL => do_install(hwnd, &mut *state),
                ID_UNINSTALL => do_uninstall(hwnd, &mut *state),
                ID_CLOSE => {
                    DestroyWindow(hwnd);
                }
                _ => {}
            }
            0
        }
        WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

unsafe fn do_install(hwnd: Hwnd, ui: &mut Ui) {
    let path = window_text(ui.edit);
    let path = path.trim();
    if path.is_empty() {
        message_box("Indicare una cartella di installazione.", MB_ICONERROR);
        return;
    }
    set_status(ui.status, "Installazione in corso...");
    UpdateWindow(hwnd);
    let options = Options {
        mode: Mode::Install,
        silent: false,
        dir: Some(PathBuf::from(path)),
        mode_set: true,
        interactive: false,
    };
    match run_install(&options) {
        Ok(_) => {
            set_status(ui.status, "Installazione completata.");
            message_box(
                "Installazione completata.\n\n\
                 Avvio: collegamento «Microsoft Money 2000» nel menu Start.\n\
                 Doppio clic su un archivio .mny per aprirlo nella replica.",
                MB_ICONINFORMATION,
            );
            DestroyWindow(hwnd);
        }
        Err(err) => {
            set_status(ui.status, &format!("Errore: {err}"));
            message_box(&format!("Installazione non riuscita.\n\n{err}"), MB_ICONERROR);
        }
    }
}

unsafe fn do_uninstall(hwnd: Hwnd, ui: &mut Ui) {
    if message_box(
        "Disinstallare Microsoft Money 2000?\n\nL'archivio personale non viene cancellato.",
        MB_YESNO | MB_ICONQUESTION,
    ) != IDYES
    {
        return;
    }
    set_status(ui.status, "Disinstallazione in corso...");
    UpdateWindow(hwnd);
    let options = Options {
        mode: Mode::Uninstall,
        silent: false,
        dir: ui.installed.clone(),
        mode_set: true,
        interactive: false,
    };
    match run_uninstall(&options, true) {
        Ok(_) => {
            set_status(ui.status, "Disinstallazione completata.");
            message_box(
                "Microsoft Money 2000 è stato disinstallato.\n\n\
                 L'archivio personale non viene cancellato.",
                MB_ICONINFORMATION,
            );
            DestroyWindow(hwnd);
        }
        Err(err) => {
            set_status(ui.status, &format!("Errore: {err}"));
            message_box(
                &format!("Disinstallazione non riuscita.\n\n{err}"),
                MB_ICONERROR,
            );
        }
    }
}

unsafe fn window_text(hwnd: Hwnd) -> String {
    let len = GetWindowTextLengthW(hwnd);
    if len <= 0 {
        return String::new();
    }
    let mut buffer = vec![0u16; len as usize + 1];
    let read = GetWindowTextW(hwnd, buffer.as_mut_ptr(), buffer.len() as i32);
    String::from_utf16_lossy(&buffer[..read.max(0) as usize])
}

unsafe fn set_status(hwnd: Hwnd, text: &str) {
    SetWindowTextW(hwnd, wide(text).as_ptr());
}
