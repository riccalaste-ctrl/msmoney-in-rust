//! window — il confine con Windows: classe, menu, ciclo di messaggi.
//!
//! Tutto ciò che parla con `user32` per creare e guidare la finestra sta
//! qui; il disegno e i comandi non sanno come è fatta la finestra.

use super::chrome::{ACCOUNT_SORT_MENU, ALTRO_MENU};
use super::*;
use crate::ui::dialogs_data;

unsafe fn item(menu: Hmenu, id: usize, label: &str) {
    AppendMenuW(menu, MF_STRING, CMD_BASE + id, wide(label).as_ptr());
}

unsafe fn sep(menu: Hmenu) {
    AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
}

/// Traduce una scorciatoia dichiarata nei menu nell'id del comando. Gli
/// acceleratori scritti dopo il testo (Ctrl+N, Ctrl+Maiusc+R, Alt+Home) sono
/// promesse visibili all'utente: se non passano di qui restano morte.
pub(super) fn shortcut_command(key: usize, ctrl: bool, shift: bool, alt: bool) -> Option<usize> {
    match (key, ctrl, shift, alt) {
        (0x4E, true, false, false) => Some(3019), // Ctrl+N: Nuovo file
        (0x7B, true, false, false) => Some(3009), // Ctrl+F12: Apri
        (0x7B, true, true, false) => Some(3018),  // Ctrl+Maiusc+F12: Stampa
        (0x5A, true, false, false) => Some(3014), // Ctrl+Z: Annulla
        (0x58, true, false, false) => Some(3015), // Ctrl+X: Taglia
        (0x43, true, false, false) => Some(3016), // Ctrl+C: Copia
        (0x56, true, false, false) => Some(3017), // Ctrl+V: Incolla
        (0x4F, true, true, false) => Some(201),   // Ctrl+Maiusc+O: Conti
        (0x41, true, true, false) => Some(203),   // Ctrl+Maiusc+A: Pagamenti
        (0x49, true, true, false) => Some(208),   // Ctrl+Maiusc+I: Investimenti
        (0x50, true, true, false) => Some(206),   // Ctrl+Maiusc+P: Pianificazione
        (0x43, true, true, false) => Some(205),   // Ctrl+Maiusc+C: Categorie
        (0x52, true, true, false) => Some(211),   // Ctrl+Maiusc+R: Rendiconti
        (0x54, true, true, false) => Some(3001),  // Ctrl+Maiusc+T: Trova
        (0x4B, true, false, false) => Some(3006), // Ctrl+K: Calcolatrice
        (0x24, false, false, true) => Some(200),  // Alt+Home: principale
        (0x25, false, false, true) => Some(101),  // Alt+sinistra: Indietro
        (0x27, false, false, true) => Some(102),  // Alt+destra: Avanti
        _ => None,
    }
}

/// Copia un'immagine BGRA a 32 bit: stesso percorso che usava Money per i
/// propri pulsanti, quindi stessi pixel.
/// Dimensioni massime di traccia della finestra (`MINMAXINFO`). Windows le
/// ricava dallo schermo; qui il campo `traccia_max` viene allargato perché una
/// finestra più grande del desktop è legittima e serve alle catture: sul runner
/// del cloud lo schermo è 1024 px e il cliente richiesto è 1360.
#[repr(C)]
struct MinMaxInfo {
    riservato_x: i32,
    riservato_y: i32,
    massimo_x: i32,
    massimo_y: i32,
    posizione_x: i32,
    posizione_y: i32,
    minimo_x: i32,
    minimo_y: i32,
    traccia_max_x: i32,
    traccia_max_y: i32,
}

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
        WM_GETMINMAXINFO => {
            let info = lparam as *mut MinMaxInfo;
            if !info.is_null() {
                (*info).traccia_max_x = 8192;
                (*info).traccia_max_y = 8192;
            }
            0
        }
        WM_MOUSEMOVE => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Shell;
            if !ptr.is_null() {
                let x = (lparam & 0xFFFF) as i16 as i32;
                let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
                let hit = (*ptr).hit(x, y);
                let changed = (*ptr).hover != hit;
                (*ptr).hover = hit;
                // Etichetta accorciata sotto il puntatore: si mostra il testo
                // intero in un riquadro, così l'accorciamento non perde nulla.
                let tip = (*ptr).hits.hover_tip(x, y);
                let tip_changed = (*ptr).tip_rect != tip.as_ref().map(|(rect, _)| *rect)
                    || tip.as_ref().map(|(_, text)| text.as_str())
                        != Some((*ptr).tip_text.as_str());
                match tip {
                    Some((rect, text)) => {
                        (*ptr).tip_rect = Some(rect);
                        (*ptr).tip_text = text;
                    }
                    None => {
                        (*ptr).tip_rect = None;
                        (*ptr).tip_text.clear();
                    }
                }
                if changed || tip_changed {
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
                SetCursor(LoadCursorW(
                    0,
                    if hit.is_some() { IDC_HAND } else { IDC_ARROW },
                ));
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
                // Il sottomenu dei conti si comporta come un menu vero: un
                // clic fuori lo chiude senza arrivare alla pagina sotto.
                if (*ptr).account_sort_menu {
                    let inside = x >= ACCOUNT_SORT_MENU.left
                        && x < ACCOUNT_SORT_MENU.right
                        && y >= ACCOUNT_SORT_MENU.top
                        && y < ACCOUNT_SORT_MENU.bottom;
                    if inside {
                        if let Some(act) = (*ptr).hit(x, y) {
                            (*ptr).activate(act);
                        }
                    } else {
                        (*ptr).account_sort_menu = false;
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
                    (*ptr).security_focus = false;
                    (*ptr).converter_focus = None;
                    // Un clic fuori dall'elenco aperto lo chiude, come una combo vera.
                    if (*ptr).close_template_combo() {
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                }
            }
            0
        }
        WM_MOUSEWHEEL => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Shell;
            if !ptr.is_null() {
                let delta = ((wparam >> 16) & 0xFFFF) as i16 as i32;
                // La rotella verso l'alto ha delta positivo ma deve mostrare
                // la parte alta della pagina: lo scorrimento diminuisce.
                let step = -((delta / 120) * 48) as isize;
                if (*ptr).activate(Act::Scroll(step)) {
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            }
            0
        }
        WM_CHAR => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Shell;
            if !ptr.is_null() && (*ptr).template_active() {
                if let Some(ch) = char::from_u32(wparam as u32) {
                    if (*ptr).template_char(ch) {
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                }
                return 0;
            }
            if !ptr.is_null() && (*ptr).setup_active() {
                if let Some(ch) = char::from_u32(wparam as u32) {
                    if (*ptr).setup_char(ch) {
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                }
                return 0;
            }
            if !ptr.is_null() && (*ptr).form_active() {
                if let Some(ch) = char::from_u32(wparam as u32) {
                    if (*ptr).form_char(ch) {
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                }
                return 0;
            }
            if !ptr.is_null() && (*ptr).entry_active() {
                if let Some(ch) = char::from_u32(wparam as u32) {
                    if (*ptr).entry_char(ch) {
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                }
                return 0;
            }
            if !ptr.is_null() && (*ptr).converter_active() {
                if let Some(ch) = char::from_u32(wparam as u32) {
                    if (*ptr).converter_char(ch) {
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                }
                return 0;
            }
            if !ptr.is_null() && (*ptr).security_focus && (*ptr).invest_tab == InvestTab::Search {
                if let Some(ch) = char::from_u32(wparam as u32) {
                    if !ch.is_control() && (&(*ptr).security_query).len() < 80 {
                        (&mut (*ptr).security_query).push(ch);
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
        WM_SECURITY_SEARCH => {
            let raw = lparam as *mut quotes_ui::SecuritySearchReply;
            if !raw.is_null() {
                let reply = Box::from_raw(raw);
                let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Shell;
                if !ptr.is_null() {
                    (*ptr).finish_security_search(*reply);
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            }
            0
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Shell;
            if !ptr.is_null() {
                // La finestra originale è modale: Esc, Tab e Invio sono suoi.
                if (*ptr).template_active() {
                    if (*ptr).template_key(wparam) {
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                    return 0;
                }
                // Con un modulo aperto la tastiera appartiene al modulo.
                if (*ptr).setup_active() {
                    if (*ptr).setup_key(wparam) {
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                    return 0;
                }
                if (*ptr).form_active() {
                    if (*ptr).form_key(wparam) {
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                    return 0;
                }
                if (*ptr).entry_active() {
                    if (*ptr).entry_key(wparam) {
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                    return 0;
                }
                if (*ptr).converter_active() {
                    if (*ptr).converter_key(wparam) {
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                    return 0;
                }
                // Gli acceleratori dei menu sono promesse scritte a video.
                let ctrl = GetKeyState(0x11) < 0; // VK_CONTROL
                let shift = GetKeyState(0x10) < 0; // VK_SHIFT
                let alt = GetKeyState(0x12) < 0; // VK_MENU
                if let Some(command) = shortcut_command(wparam, ctrl, shift, alt) {
                    commands::handle_menu(hwnd, &mut *ptr, CMD_BASE + command);
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                    return 0;
                }
                if wparam == 0x0D && (*ptr).security_focus && (*ptr).invest_tab == InvestTab::Search
                {
                    (*ptr).start_security_search();
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                    return 0;
                }
                if wparam == 0x1B && (*ptr).security_focus {
                    (*ptr).security_focus = false;
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                    return 0;
                }
                if wparam == 0x1B && (*ptr).altro_menu {
                    // Esc chiude il menu a discesa, come i menu veri.
                    (*ptr).altro_menu = false;
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                    return 0;
                }
                if wparam == 0x1B && (*ptr).account_sort_menu {
                    (*ptr).account_sort_menu = false;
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
                if wparam == 0x08 && (*ptr).security_focus && (*ptr).invest_tab == InvestTab::Search
                {
                    (&mut (*ptr).security_query).pop();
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

/// Costruisce l'albero dei menu vero. È separato da `run` perché il test
/// può enumerarne gli id e confrontarli con la tabella dei comandi senza
/// aprire una finestra.
///
/// Questa tabella è il contratto puro del menu: non crea handle Win32 e può
/// essere confrontata con `commands::handle_menu` in un test normale. Le voci
/// del catalogo «Finestre originali» sono generate a parte dai template.
pub(super) fn menu_spec() -> Vec<(usize, &'static str)> {
    vec![
        (214, "&Nuovo conto..."),
        (3019, "Nuovo &file...\tCtrl+N"),
        (3009, "&Apri...\tCtrl+F12"),
        (3020, "Pass&word..."),
        (104, "&Backup..."),
        (3030, "Ripristina bac&kup..."),
        (3031, "Arc&hivia..."),
        (3010, "&Importa..."),
        (3032, "Esporta nel &Rendiconto fiscale..."),
        (3024, "&Imposta grafici e rendiconti..."),
        (3018, "&Stampa...\tCtrl+Maiusc+F12"),
        (100, "Es&ci\tAlt+F4"),
        (3014, "Ann&ulla\tCtrl+Z"),
        (3015, "&Taglia\tCtrl+X"),
        (3016, "&Copia\tCtrl+C"),
        (3017, "&Incolla\tCtrl+V"),
        (101, "In&dietro\tAlt+freccia Sinistra"),
        (102, "A&vanti\tAlt+freccia Destra"),
        (200, "Sc&hermata principale\tAlt+Home"),
        (201, "C&onti\tCtrl+Maiusc+O"),
        (203, "P&agamenti e depositi\tCtrl+Maiusc+A"),
        (210, "&Fatturazione"),
        (208, "&Investimenti\tCtrl+Maiusc+I"),
        (206, "&Pianificazione\tCtrl+Maiusc+P"),
        (205, "&Categorie e beneficiari\tCtrl+Maiusc+C"),
        (211, "&Rendiconti\tCtrl+Maiusc+R"),
        (3004, "&Aggiungi a preferiti"),
        (3033, "Scegli conti preferiti"),
        (3001, "&Trova e sostituisci...\tCtrl+Maiusc+T"),
        (3006, "&Calcolatrice...\tCtrl+K"),
        (3008, "C&reazione fatture..."),
        (3039, "&Apri contatti..."),
        (3040, "&Sincronizza tutti i dati..."),
        (3041, "Opzioni di s&incronizzazione..."),
        (3034, "Connetti ai &Servizi in linea..."),
        (3035, "&Disconnetti"),
        (80, "&Aggiorna informazioni via Internet..."),
        (3036, "Accedi ai dati sul &Web"),
        (3037, "Ca&mbia le opzioni di accesso a Internet"),
        (3025, "Persona&lizza i Suggerimenti..."),
        (3038, "Imposta&zioni di connessione..."),
        (3007, "&Opzioni..."),
        (213, "&Guida in linea di Cifra"),
        (3042, "&Note legali"),
        (3043, "&Suggerimenti e rendiconti"),
        (3044, "&Domande frequenti"),
        (3045, "&Supporto in linea"),
        (3046, "&Commenti e suggerimenti"),
        (3047, "Il meglio del &Web"),
        (3048, "&Ricerca sul Web"),
        (3049, "&Esercitazione sul Web"),
        (3050, "&Documentazione di Cifra"),
        (3051, "Presentazione di Cifra"),
        (3052, "Le novità di Cifra"),
        (3053, "Filosofia del budget"),
        (
            3054,
            "Introduzione agli strumenti di pianificazione di Cifra",
        ),
        (3055, "Introduzione alla Pianificazione"),
        (3056, "Gestione delle imposte con Cifra"),
        (3057, "Gestione degli investimenti con Cifra"),
        (105, "I&nformazioni su Cifra"),
    ]
}

unsafe fn build_menu() -> Hmenu {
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
    item(file, 3030, "Ripristina bac&kup...");
    item(file, 3031, "Arc&hivia...");
    sep(file);
    item(file, 3010, "&Importa...");
    item(file, 3032, "Esporta nel &Rendiconto fiscale...");
    sep(file);
    let printer = CreatePopupMenu();
    item(printer, 3024, "&Imposta grafici e rendiconti...");
    AppendMenuW(
        file,
        MF_POPUP,
        printer as usize,
        wide("I&mposta stampante").as_ptr(),
    );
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
    item(favourite, 3033, "Scegli conti preferiti");
    AppendMenuW(
        menu,
        MF_POPUP,
        favourite as usize,
        wide("&Preferiti").as_ptr(),
    );

    let tools = CreatePopupMenu();
    item(tools, 3001, "&Trova e sostituisci...	Ctrl+Maiusc+T");
    sep(tools);
    item(tools, 3006, "&Calcolatrice...	Ctrl+K");
    item(tools, 3008, "C&reazione fatture...");
    let contacts = CreatePopupMenu();
    item(contacts, 3039, "&Apri contatti...");
    item(contacts, 3040, "&Sincronizza tutti i dati...");
    item(contacts, 3041, "Opzioni di s&incronizzazione...");
    AppendMenuW(
        tools,
        MF_POPUP,
        contacts as usize,
        wide("Gestione co&ntatti").as_ptr(),
    );
    sep(tools);
    item(tools, 3034, "Connetti ai &Servizi in linea...");
    item(tools, 3035, "&Disconnetti");
    item(tools, 80, "&Aggiorna informazioni via Internet...");
    sep(tools);
    item(tools, 3036, "Accedi ai dati sul &Web");
    item(tools, 3037, "Ca&mbia le opzioni di accesso a Internet");
    item(tools, 3025, "Persona&lizza i Suggerimenti...");
    item(tools, 3038, "Imposta&zioni di connessione...");
    item(tools, 3007, "&Opzioni...");
    // Catalogo utente delle finestre originali. È raggruppato per modulo per
    // non trasformare il menu in un elenco unico di 676 voci; ogni voce apre
    // il template nativo, che dichiara in rosso la conferma spenta.
    let catalog = CreatePopupMenu();
    let mut modules: Vec<&str> = Vec::new();
    for template in dialogs_data::templates() {
        let module = template.module.as_str();
        if !modules.contains(&module) {
            modules.push(module);
        }
    }
    for module in modules {
        let group = CreatePopupMenu();
        for (index, template) in dialogs_data::templates().iter().enumerate() {
            if template.module.as_str() != module {
                continue;
            }
            let title = crate::ui::shell::template::clean_title(&template.title);
            let title = title.trim();
            let title = if title.is_empty() {
                "senza titolo"
            } else {
                title
            };
            let label = format!("{title} (id {})", template.id);
            item(group, commands::TEMPLATE_MENU_BASE + index, &label);
        }
        AppendMenuW(catalog, MF_POPUP, group as usize, wide(module).as_ptr());
    }
    AppendMenuW(
        tools,
        MF_POPUP,
        catalog as usize,
        wide("&Catalogo finestre").as_ptr(),
    );
    AppendMenuW(menu, MF_POPUP, tools as usize, wide("&Strumenti").as_ptr());

    let help_menu = CreatePopupMenu();
    item(help_menu, 213, "&Guida in linea di Cifra");
    sep(help_menu);
    item(help_menu, 3042, "&Note legali");
    sep(help_menu);
    let web = CreatePopupMenu();
    const WEB_LINKS: [&str; 7] = [
        "&Suggerimenti e rendiconti",
        "&Domande frequenti",
        "&Supporto in linea",
        "&Commenti e suggerimenti",
        "Il meglio del &Web",
        "&Ricerca sul Web",
        "&Esercitazione sul Web",
    ];
    for (index, label) in WEB_LINKS.iter().enumerate() {
        if index == 4 || index == 6 {
            sep(web);
        }
        item(web, 3043 + index, label);
    }
    sep(web);
    item(web, 3050, "&Documentazione di Cifra");
    AppendMenuW(
        help_menu,
        MF_POPUP,
        web as usize,
        wide("Risorse &Web").as_ptr(),
    );
    sep(help_menu);
    let videos = CreatePopupMenu();
    for (index, label) in [
        "Presentazione di Cifra",
        "Le novità di Cifra",
        "Filosofia del budget",
        "Introduzione alla pianificazione",
        "Introduzione alla Pianificazione",
        "Gestione delle imposte con Cifra",
        "Gestione degli investimenti con Cifra",
    ]
    .iter()
    .enumerate()
    {
        item(videos, 3051 + index, label);
    }
    AppendMenuW(
        help_menu,
        MF_POPUP,
        videos as usize,
        wide("&Video introduttivi").as_ptr(),
    );
    sep(help_menu);
    item(help_menu, 105, "I&nformazioni su Cifra");
    AppendMenuW(menu, MF_POPUP, help_menu as usize, wide("&?").as_ptr());
    menu
}

/// Enumerazione usata dall'audit: menu veri, non una lista ricopiata a mano.
/// Le voci del catalogo sono incluse, così il gate copre anche i template.
pub(super) fn menu_ids() -> Vec<usize> {
    unsafe fn collect(menu: Hmenu, ids: &mut Vec<usize>) {
        let count = GetMenuItemCount(menu);
        for position in 0..count {
            let id = GetMenuItemID(menu, position);
            if id > 0 {
                ids.push(id as usize);
            }
            let sub = GetSubMenu(menu, position);
            if sub != 0 {
                collect(sub, ids);
            }
        }
    }
    unsafe {
        let menu = build_menu();
        let mut ids = Vec::new();
        collect(menu, &mut ids);
        DestroyMenu(menu);
        ids
    }
}

/// Apre la finestra principale nativa con i dati dell'archivio.
///
/// `maximize` serve al confronto: l'originale di riferimento era ingrandito,
/// e una finestra ingrandita perde il bordo di 8 px che altrimenti sposta
/// didascalia e menu verso il basso.
/// Porta la finestra in primo piano all'avvio. Il test manuale dell'applicazione
/// la vuole attiva; per tornare all'avvio in secondo piano basta rimettere
/// `false`.
const START_IN_FOREGROUND: bool = true;

pub fn run(
    title: &str,
    width: i32,
    height: i32,
    maximize: bool,
    app: MoneyApp,
) -> std::io::Result<()> {
    unsafe {
        let instance = GetModuleHandleW(std::ptr::null());
        let class_name = wide("MoneyShellNative");
        // L'icona vive nella risorsa 1 del PE (build.rs): la finestra la usa
        // nella barra del titolo e nella taskbar. Se la risorsa manca si
        // ripiega sull'icona di sistema, senza disegnare un quadrato vuoto.
        let mut icon = LoadIconW(instance, 1 as *const u16);
        if icon == 0 {
            icon = LoadIconW(0, 32512 as *const u16);
        }
        let class = WndClassW {
            style: 0,
            lpfn_wnd_proc: wnd_proc as *const () as isize,
            cls_extra: 0,
            wnd_extra: 0,
            instance,
            icon,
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
        let menu = build_menu();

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
        let mut outer = Rect {
            left: 0,
            top: 0,
            right: width,
            bottom: height,
        };
        AdjustWindowRectEx(&mut outer, WS_OVERLAPPEDWINDOW, 1, 0);
        // Il menu non entra in `AdjustWindowRectEx`: si aggiunge la sua riga.
        let mut frame = (
            outer.right - outer.left,
            outer.bottom - outer.top + GetSystemMetrics(SM_CYMENU),
        );
        // La cornice calcolata lascia righe di troppo: non si indovina il
        // conto del menu, si misura l'area cliente vera e si corregge la
        // differenza. Un solo passo non bastava: Windows limita la misura
        // della finestra alla massima traccia dello schermo (788 px di altezza
        // qui), quindi una richiesta più alta viene tagliata e il cliente
        // resta 1360x729. Si ripete finché la misura non è quella chiesta,
        // scendendo sotto il limite in passi di quattro righe.
        let mut client_rect = Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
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
        let mut shell = Shell::new(app);
        // Banco di prova per la cattura della guida: si attiva solo con la
        // variabile d'ambiente e non cambia il percorso normale.
        if std::env::var_os("MONEY_SETUP").is_some() {
            shell.open_setup();
        }
        let shell = Box::into_raw(Box::new(shell));
        (*shell).hwnd = hwnd;
        (*shell).session_snapshot = snapshot;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, shell as isize);
        // I prezzi non si scaricano da soli: aprire un archivio non deve
        // cambiarne i valori. L'aggiornamento parte dal comando dell'utente,
        // come nell'originale.
        ShowWindow(hwnd, SW_SHOW);
        if maximize {
            ShowWindow(hwnd, SW_MAXIMIZE);
        }
        UpdateWindow(hwnd);
        if START_IN_FOREGROUND {
            // `SetForegroundWindow` può essere negato se l'app non è stata
            // lanciata in primo piano; portarla comunque in cima allo Z-order
            // garantisce che non resti nascosta dietro la finestra attiva.
            SetWindowPos(hwnd, 0, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
            SetForegroundWindow(hwnd);
        }

        let mut msg = Msg {
            hwnd: 0,
            message: 0,
            wparam: 0,
            lparam: 0,
            time: 0,
            pt_x: 0,
            pt_y: 0,
        };
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::commands;
    use super::*;

    unsafe fn collect(menu: Hmenu, ids: &mut Vec<usize>) {
        let count = GetMenuItemCount(menu);
        for position in 0..count {
            let id = GetMenuItemID(menu, position);
            if id > 0 {
                ids.push(id as usize);
            }
            let sub = GetSubMenu(menu, position);
            if sub != 0 {
                collect(sub, ids);
            }
        }
    }

    /// Il test è il guardiano della struttura: una voce aggiunta al menu e
    /// non alla tabella dei comandi fa fallire qui, non a clic avvenuto.
    #[test]
    fn le_scorciatoie_dichiarate_arrivano_ai_comandi() {
        for (key, ctrl, shift, alt, expected) in [
            (0x4E, true, false, false, 3019),
            (0x7B, true, false, false, 3009),
            (0x7B, true, true, false, 3018),
            (0x5A, true, false, false, 3014),
            (0x58, true, false, false, 3015),
            (0x43, true, false, false, 3016),
            (0x56, true, false, false, 3017),
            (0x4F, true, true, false, 201),
            (0x41, true, true, false, 203),
            (0x49, true, true, false, 208),
            (0x50, true, true, false, 206),
            (0x43, true, true, false, 205),
            (0x52, true, true, false, 211),
            (0x54, true, true, false, 3001),
            (0x4B, true, false, false, 3006),
            (0x24, false, false, true, 200),
            (0x25, false, false, true, 101),
            (0x27, false, false, true, 102),
        ] {
            assert_eq!(
                shortcut_command(key, ctrl, shift, alt),
                Some(expected),
                "scorciatoia {key:#x} ctrl={ctrl} shift={shift} alt={alt}"
            );
        }
        assert_eq!(shortcut_command(0x4E, false, false, false), None);
    }

    #[test]
    fn ogni_voce_di_menu_ha_un_comando() {
        unsafe {
            let menu = build_menu();
            let mut ids = Vec::new();
            collect(menu, &mut ids);
            assert!(ids.len() >= 50, "voci di menu trovate: {}", ids.len());
            let missing: Vec<usize> = ids
                .iter()
                .copied()
                .filter(|id| commands::menu_action(*id).is_none())
                .collect();
            assert!(
                missing.is_empty(),
                "voci di menu senza handler: {missing:?}"
            );
            DestroyMenu(menu);
        }
    }

    #[test]
    fn menu_spec_confronta_ogni_id_con_il_suo_handler() {
        let spec = menu_spec();
        assert!(spec.len() >= 50, "voci di menu dichiarate: {}", spec.len());
        for (id, label) in &spec {
            assert!(
                commands::menu_action(CMD_BASE + *id).is_some(),
                "menu {id} «{label}» senza handler"
            );
        }

        // La tabella pura e l'albero Windows non possono divergere: ogni id
        // statico vero deve comparire nella specifica e viceversa.
        unsafe {
            let menu = build_menu();
            let mut ids = Vec::new();
            collect(menu, &mut ids);
            DestroyMenu(menu);
            let actual: Vec<usize> = ids
                .into_iter()
                .filter(|id| *id < CMD_BASE + commands::TEMPLATE_MENU_BASE)
                .map(|id| id - CMD_BASE)
                .collect();
            let declared: Vec<usize> = spec.iter().map(|(id, _)| *id).collect();
            for id in &actual {
                assert!(
                    declared.contains(id),
                    "id {id} nel menu ma non in menu_spec"
                );
            }
            for id in &declared {
                assert!(actual.contains(id), "id {id} in menu_spec ma non nel menu");
            }
        }
    }
}
