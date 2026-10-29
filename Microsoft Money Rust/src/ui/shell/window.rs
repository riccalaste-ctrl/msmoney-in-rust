//! window — il confine con Windows: classe, menu, ciclo di messaggi.
//!
//! Tutto ciò che parla con `user32` per creare e guidare la finestra sta
//! qui; il disegno e i comandi non sanno come è fatta la finestra.

use super::*;
use super::chrome::ALTRO_MENU;
use super::quotes_ui::{QUOTES_INTERVAL_MS, QUOTES_TIMER_ID};

unsafe fn item(menu: Hmenu, id: usize, label: &str) {
    AppendMenuW(menu, MF_STRING, CMD_BASE + id, wide(label).as_ptr());
}

/// Voce presente nell'originale ma senza comando nel guscio: si mostra spenta.
unsafe fn grayed(menu: Hmenu, label: &str) {
    AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, wide(label).as_ptr());
}

unsafe fn sep(menu: Hmenu) {
    AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
}

/// Copia un'immagine BGRA a 32 bit: stesso percorso che usava Money per i
/// propri pulsanti, quindi stessi pixel.
unsafe extern "system" fn wnd_proc(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize {
    match msg {
        WM_PAINT => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Shell;
            if !ptr.is_null() {
                (*ptr).paint(hwnd);
            }
            0
        }
        WM_ERASEBKGND => 1,
        WM_MOUSEMOVE => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Shell;
            if !ptr.is_null() {
                let x = (lparam & 0xFFFF) as i16 as i32;
                let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
                let hit = (*ptr).hit(x, y);
                (*ptr).hover = hit;
                SetCursor(LoadCursorW(0, if hit.is_some() { IDC_HAND } else { IDC_ARROW }));
            }
            0
        }
        WM_SETCURSOR => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Shell;
            let hover = !ptr.is_null() && (*ptr).hover.is_some();
            SetCursor(LoadCursorW(0, if hover { IDC_HAND } else { IDC_ARROW }));
            1
        }
        WM_LBUTTONDOWN => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Shell;
            if !ptr.is_null() {
                let x = (lparam & 0xFFFF) as i16 as i32;
                let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
                // Con il menu aperto un clic fuori lo chiude e basta: non passa
                // alla pagina sotto, come i menu veri.
                if (*ptr).altro_menu {
                    let inside = x >= ALTRO_MENU.left
                        && x < ALTRO_MENU.right
                        && y >= ALTRO_MENU.top
                        && y < ALTRO_MENU.bottom;
                    if inside {
                        if let Some(act) = (*ptr).hit(x, y) {
                            (*ptr).activate(act);
                        }
                    } else {
                        (*ptr).altro_menu = false;
                    }
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                    return 0;
                }
                if let Some(act) = (*ptr).hit(x, y) {
                    let was_search = matches!(act, Act::FocusSearch);
                    if (*ptr).activate(act) {
                        if !was_search {
                            (*ptr).search_focus = false;
                        }
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                } else {
                    (*ptr).search_focus = false;
                }
            }
            0
        }
        WM_MOUSEWHEEL => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Shell;
            if !ptr.is_null() {
                let delta = ((wparam >> 16) & 0xFFFF) as i16 as i32;
                let step = (delta / 120 * 48) as isize;
                if (*ptr).activate(Act::Scroll(step)) {
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            }
            0
        }
        WM_CHAR => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Shell;
            if !ptr.is_null() && (*ptr).form_active() {
                if let Some(ch) = char::from_u32(wparam as u32) {
                    if (*ptr).form_char(ch) {
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                }
                return 0;
            }
            if !ptr.is_null() && (*ptr).search_focus {
                if let Some(ch) = char::from_u32(wparam as u32) {
                    if !ch.is_control() {
                        if (*ptr).page == Page::Transactions {
                            (*ptr).tx_filter.push(ch);
                        }
                        if (*ptr).page == Page::Transactions {
                            (*ptr).reload_transactions();
                        }
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                }
            }
            0
        }
        WM_COMMAND => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Shell;
            if !ptr.is_null() {
                commands::handle_menu(hwnd, &mut *ptr, wparam & 0xFFFF);
            }
            0
        }
        WM_QUOTES => {
            let raw = lparam as *mut quotes::QuoteBatch;
            if !raw.is_null() {
                let batch = Box::from_raw(raw);
                let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Shell;
                if !ptr.is_null() {
                    (*ptr).finish_quote_update(*batch);
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            }
            0
        }
        WM_TIMER => {
            // Sincronizzazione prezzi in background: non apre finestre se
            // non c'è rete, il messaggio d'epoca resta solo per il comando
            // manuale.
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Shell;
            if !ptr.is_null() {
                (*ptr).sync_quotes_in_background();
            }
            0
        }
        WM_KEYDOWN => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Shell;
            if !ptr.is_null() {
                // Con un modulo aperto la tastiera appartiene al modulo.
                if (*ptr).form_active() {
                    if (*ptr).form_key(wparam) {
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                    return 0;
                }
                if wparam == 0x1B && (*ptr).altro_menu {
                    // Esc chiude il menu a discesa, come i menu veri.
                    (*ptr).altro_menu = false;
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                    return 0;
                }
                if wparam == 0x1B && (*ptr).help.is_some() {
                    (*ptr).close_help();
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                    return 0;
                }
                if wparam == 0x70 {
                    // F1: la Guida in linea dell'originale, sull'argomento
                    // della pagina a video.
                    (*ptr).activate(Act::Help);
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                    return 0;
                }
                if wparam == 0x08 && (*ptr).search_focus {
                    match (*ptr).page {
                        Page::Transactions => {
                            (*ptr).tx_filter.pop();
                            (*ptr).reload_transactions();
                        }
                        _ => {}
                    }
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                    return 0;
                }
                let step = match wparam {
                    0x28 => 48,   // freccia giù
                    0x26 => -48,  // freccia su
                    0x22 => 420,  // pagina giù
                    0x21 => -420, // pagina su
                    _ => 0,
                };
                if step != 0 && (*ptr).activate(Act::Scroll(step as isize)) {
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            }
            0
        }
        WM_CLOSE => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Shell;
            if !ptr.is_null() {
                (*ptr).ask_before_close();
            }
            0
        }
        WM_DESTROY => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Shell;
            if !ptr.is_null() {
                let shell = Box::from_raw(ptr);
                shell.fonts.delete();
                drop(shell);
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            }
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

/// Apre la finestra principale nativa con i dati dell'archivio.
///
/// `maximize` serve al confronto: l'originale di riferimento era ingrandito,
/// e una finestra ingrandita perde il bordo di 8 px che altrimenti sposta
/// didascalia e menu verso il basso.
pub fn run(title: &str, width: i32, height: i32, maximize: bool, app: MoneyApp) -> std::io::Result<()> {
    unsafe {
        let instance = GetModuleHandleW(std::ptr::null());
        let class_name = wide("MoneyShellNative");
        let class = WndClassW {
            style: 0,
            lpfn_wnd_proc: wnd_proc as *const () as isize,
            cls_extra: 0,
            wnd_extra: 0,
            instance,
            icon: 0,
            cursor: LoadCursorW(0, IDC_ARROW) as Hicon,
            background: 0,
            menu_name: std::ptr::null(),
            class_name: class_name.as_ptr(),
        };
        RegisterClassW(&class);

        // Menu veri: tutte le voci delle aree e dei comandi principali.
        // Albero dei menu identico a quello dell'originale, letto da Windows
        // con tools/orig_menus.py: testi, acceleratori, separatori e sottomenu.
        // Le voci senza comando sono disattivate invece di fingere di funzionare.
        let menu = CreateMenu();
        let file = CreatePopupMenu();
        let nuovo = CreatePopupMenu();
        item(nuovo, 214, "&Nuovo conto...");
        item(nuovo, 3019, "Nuovo &file...	Ctrl+N");
        AppendMenuW(file, MF_POPUP, nuovo as usize, wide("&Nuovo").as_ptr());
        item(file, 3009, "&Apri...	Ctrl+F12");
        sep(file);
        item(file, 3020, "Pass&word...");
        sep(file);
        item(file, 104, "&Backup...");
        grayed(file, "Ripristina bac&kup...");
        grayed(file, "Arc&hivia...");
        sep(file);
        item(file, 3010, "&Importa...");
        grayed(file, "Esporta nel &Rendiconto fiscale...");
        sep(file);
        let printer = CreatePopupMenu();
        item(printer, 3024, "&Imposta grafici e rendiconti...");
        AppendMenuW(file, MF_POPUP, printer as usize, wide("I&mposta stampante").as_ptr());
        // Nell'originale «Stampa...» non sta dentro «Imposta stampante»: è la
        // riga che segue il sottomenu, allo stesso livello (il confronto con
        // `tools/orig_menus.txt` la trova a profondità 1).
        item(file, 3018, "&Stampa...	Ctrl+Maiusc+F12");
        sep(file);
        item(file, 100, "Es&ci	Alt+F4");
        AppendMenuW(menu, MF_POPUP, file as usize, wide("&File").as_ptr());

        let edit = CreatePopupMenu();
        item(edit, 3014, "Ann&ulla	Ctrl+Z");
        sep(edit);
        item(edit, 3015, "&Taglia	Ctrl+X");
        item(edit, 3016, "&Copia	Ctrl+C");
        item(edit, 3017, "&Incolla	Ctrl+V");
        AppendMenuW(menu, MF_POPUP, edit as usize, wide("&Modifica").as_ptr());

        let vai = CreatePopupMenu();
        item(vai, 101, "In&dietro	Alt+freccia Sinistra");
        item(vai, 102, "A&vanti	Alt+freccia Destra");
        sep(vai);
        item(vai, 200, "Sc&hermata principale	Alt+Home");
        item(vai, 201, "C&onti	Ctrl+Maiusc+O");
        item(vai, 203, "P&agamenti e depositi	Ctrl+Maiusc+A");
        // La build del CD ha anche «Fatturazione» fra Pagamenti e Investimenti:
        // è la voce che alla replica mancava (87 voci, non 86).
        item(vai, 210, "&Fatturazione");
        item(vai, 208, "&Investimenti	Ctrl+Maiusc+I");
        item(vai, 206, "&Pianificazione	Ctrl+Maiusc+P");
        item(vai, 205, "&Categorie e beneficiari	Ctrl+Maiusc+C");
        item(vai, 211, "&Rendiconti	Ctrl+Maiusc+R");
        AppendMenuW(menu, MF_POPUP, vai as usize, wide("&Vai a").as_ptr());

        let favourite = CreatePopupMenu();
        item(favourite, 3004, "&Aggiungi a preferiti");
        grayed(favourite, "Scegli conti preferiti");
        AppendMenuW(menu, MF_POPUP, favourite as usize, wide("&Preferiti").as_ptr());

        let tools = CreatePopupMenu();
        item(tools, 3001, "&Trova e sostituisci...	Ctrl+Maiusc+T");
        sep(tools);
        item(tools, 3006, "&Calcolatrice...	Ctrl+K");
        item(tools, 3008, "C&reazione fatture...");
        let contacts = CreatePopupMenu();
        grayed(contacts, "&Apri contatti...");
        grayed(contacts, "&Sincronizza tutti i dati...");
        grayed(contacts, "Opzioni di s&incronizzazione...");
        AppendMenuW(tools, MF_POPUP, contacts as usize, wide("Gestione co&ntatti di Money").as_ptr());
        sep(tools);
        grayed(tools, "Connetti ai &Servizi in linea...");
        grayed(tools, "&Disconnetti");
        item(tools, 80, "&Aggiorna informazioni via Internet...");
        sep(tools);
        grayed(tools, "Accedi ai dati sul &Web");
        grayed(tools, "Ca&mbia le opzioni di accesso a Internet");
        item(tools, 3025, "Persona&lizza i Consigli di Money...");
        grayed(tools, "Imposta&zioni di connessione...");
        item(tools, 3007, "&Opzioni...");
        AppendMenuW(menu, MF_POPUP, tools as usize, wide("&Strumenti").as_ptr());

        let help_menu = CreatePopupMenu();
        item(help_menu, 213, "&Guida in linea di Microsoft Money");
        sep(help_menu);
        grayed(help_menu, "&Informazioni per l'acquisto");
        sep(help_menu);
        let web = CreatePopupMenu();
        grayed(web, "Home Page Microsoft &Money");
        grayed(web, "&Domande frequenti");
        grayed(web, "&Supporto in linea");
        sep(web);
        grayed(web, "&Commenti e suggerimenti");
        grayed(web, "Il meglio del &Web");
        grayed(web, "&Ricerca sul Web");
        grayed(web, "&Esercitazione sul Web");
        sep(web);
        grayed(web, "&Home Page Microsoft");
        AppendMenuW(help_menu, MF_POPUP, web as usize, wide("Microsoft sul &Web").as_ptr());
        sep(help_menu);
        let videos = CreatePopupMenu();
        for label in [
            "Presentazione di Money 2000",
            "Le novità di Money 2000",
            "Filosofia del budget",
            "Introduzione agli strumenti di pianificazione di Money",
            "Introduzione alla Pianificazione",
            "Gestione delle imposte con Money",
            "Gestione degli investimenti con Money",
        ] {
            grayed(videos, label);
        }
        AppendMenuW(help_menu, MF_POPUP, videos as usize, wide("&Video introduttivi").as_ptr());
        sep(help_menu);
        item(help_menu, 105, "I&nformazioni su Microsoft Money");
        AppendMenuW(menu, MF_POPUP, help_menu as usize, wide("&?").as_ptr());

        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            wide(title).as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            0,
            0,
            width,
            height,
            0,
            menu,
            instance,
            std::ptr::null(),
        );
        if hwnd == 0 {
            return Err(std::io::Error::last_os_error());
        }

        // `width` e `height` sono la misura dell'area cliente: così una
        // cattura a 1360x725 si sovrappone all'originale senza ritagli.
        let mut outer = Rect { left: 0, top: 0, right: width, bottom: height };
        AdjustWindowRectEx(&mut outer, WS_OVERLAPPEDWINDOW, 1, 0);
        // Il menu non entra in `AdjustWindowRectEx`: si aggiunge la sua riga.
        let mut frame = (outer.right - outer.left, outer.bottom - outer.top + GetSystemMetrics(SM_CYMENU));
        // La cornice calcolata lascia righe di troppo: non si indovina il
        // conto del menu, si misura l'area cliente vera e si corregge la
        // differenza. Un solo passo non bastava: Windows limita la misura
        // della finestra alla massima traccia dello schermo (788 px di altezza
        // qui), quindi una richiesta più alta viene tagliata e il cliente
        // resta 1360x729. Si ripete finché la misura non è quella chiesta,
        // scendendo sotto il limite in passi di quattro righe.
        let mut client_rect = Rect { left: 0, top: 0, right: 0, bottom: 0 };
        for _ in 0..8 {
            SetWindowPos(hwnd, 0, 0, 0, frame.0, frame.1, SWP_NOMOVE | SWP_NOZORDER);
            GetClientRect(hwnd, &mut client_rect);
            let delta_w = width - client_rect.right;
            let delta_h = height - client_rect.bottom;
            if delta_w == 0 && delta_h == 0 {
                break;
            }
            frame.0 += delta_w;
            frame.1 += delta_h;
        }
        // La copia di sicurezza nasce prima che l'utente tocchi qualcosa:
        // «Annulla modifiche» deve poter tornare a questo istante.
        let snapshot = close::prepare_session_snapshot(&app);
        let shell = Box::into_raw(Box::new(Shell::new(app)));
        (*shell).hwnd = hwnd;
        (*shell).session_snapshot = snapshot;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, shell as isize);
        // Sincronizzazione prezzi: alla prima apertura e poi ogni 6 ore.
        SetTimer(hwnd, QUOTES_TIMER_ID, QUOTES_INTERVAL_MS, 0);
        (*shell).sync_quotes_in_background();
        ShowWindow(hwnd, SW_SHOW);
        if maximize {
            ShowWindow(hwnd, SW_MAXIMIZE);
        }
        UpdateWindow(hwnd);

        let mut msg = Msg { hwnd: 0, message: 0, wparam: 0, lparam: 0, time: 0, pt_x: 0, pt_y: 0 };
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        Ok(())
    }
}
