//! help_pane — la Guida in linea, dentro il guscio.
//!
//! L'originale non apre una finestra `hh.exe`: mostra il pannello a destra
//! della pagina. Qui il pannello è un figlio della finestra principale: la
//! fascia (titolo, chiusura) la disegna il guscio, l'argomento è il documento
//! del `Moneyfs.chm` aperto da `hhctrl.ocx` nello stesso riquadro.
//!
//! Il CHM si apre con un tipo di finestra creato da `HH_SET_WIN_TYPE`, così
//! nasce già `WS_CHILD` e senza la cornice del visualizzatore. Se il CHM o
//! `hhctrl.ocx` mancano, si chiude il pannello e si dice con il messaggio
//! dell'epoca; se la pagina non ha un argomento, vale lo stesso.

use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use super::*;

/// Larghezza del pannello: 200 px, come la cattura dell'originale.
const PANE_WIDTH: i32 = 200;
/// Fascia del titolo, della barra degli strumenti e della domanda, come
/// nell'originale: titolo a 6, strumenti a 20, «Come si desidera procedere?»
/// a 40, documento a 76.
const HEADER_HEIGHT: i32 = 76;
/// Margine fra il bordo del pannello e il documento.
const BODY_INSET: i32 = 8;
/// Fondo della fascia del pannello, lo stesso dei pulsanti dell'epoca.
const PANE_BG: u32 = 0x00CD_D9DD; // (221,217,205)
/// Il file della guida, accanto al programma (o in `System\`).
const CHM: &str = "Moneyfs.chm";
/// Testo del visualizzatore quando il contesto non ha un argomento.
const NO_TOPIC: &str = "Argomento non disponibile.";
/// Il messaggio della build del CD quando il file della guida non si apre.
const MISSING_FILE: &str = "Impossibile aprire la Guida in linea. Memoria insufficiente o file \"Moneyfs.chm\" mancante. Chiudere eventuali altre applicazioni o eseguire nuovamente l'installazione di Money.";

const HH_SET_WIN_TYPE: u32 = 0x0004;
const HH_CLOSE_ALL: u32 = 0x0012;
const HH_DISPLAY_TOPIC: u32 = 0;
const HHWIN_PARAM_PROPERTIES: u32 = 0x0002;
const HHWIN_PARAM_STYLES: u32 = 0x0004;
const HHWIN_PARAM_EXSTYLES: u32 = 0x0008;
const HHWIN_PARAM_RECT: u32 = 0x0010;
const HHWIN_PARAM_SHOWSTATE: u32 = 0x0040;
const HHWIN_PROP_NOTITLEBAR: u32 = 0x0004;
const HHWIN_PROP_NODEF_STYLES: u32 = 0x0008;
const HHWIN_PROP_NODEF_EXSTYLES: u32 = 0x0010;
const HHWIN_PROP_NO_TOOLBAR: u32 = 0x8000;

/// `HH_WINTYPE` di htmlhelp.h, 280 byte su Windows a 64 bit.
#[repr(C)]
struct WinType {
    cb_struct: i32,
    unicode_strings: i32,
    type_name: *const u16,
    valid_members: u32,
    properties: u32,
    caption: *const u16,
    styles: u32,
    ex_styles: u32,
    window_pos: Rect,
    show_state: i32,
    help: Hwnd,
    caller: Hwnd,
    info_types: *const c_void,
    toolbar: Hwnd,
    navigation: Hwnd,
    html: Hwnd,
    nav_width: i32,
    html_rect: Rect,
    toc: *const u16,
    index: *const u16,
    file: *const u16,
    home: *const u16,
    toolbar_flags: u32,
    not_expanded: i32,
    nav_type: i32,
    tab_pos: i32,
    notify: i32,
    tab_order: [u8; 20],
    history: i32,
    jump1: *const u16,
    jump2: *const u16,
    url_jump1: *const u16,
    url_jump2: *const u16,
    min_size: Rect,
    info_count: i32,
    custom_tabs: *const u16,
}

type HtmlHelp = unsafe extern "system" fn(Hwnd, *const u16, u32, usize) -> Hwnd;

/// Il pannello aperto. L'handle è la finestra HTML Help figlia del guscio.
pub(super) struct Pane {
    hwnd: Hwnd,
}

/// L'argomento della guida per la pagina, quando l'originale ce l'ha.
pub(super) fn topic(page: Page) -> Option<&'static str> {
    Some(match page {
        Page::Home => "LearnaboutmyFinancialHomePageinMoney.htm",
        Page::Accounts => "LearnabouttheAccountOrganizer.htm",
        Page::Register | Page::Transactions => "LearnabouttheAccountRegister.htm",
        Page::Scheduled => "HowYouCanUseMoneysBillsandDeposits.htm",
        Page::Categories => "LearnaboutCategoriesandSubcategories.htm",
        Page::Budget => "LearnabouttheBudgetPlanner.htm",
        Page::Portfolio => "LearnAboutThePortfolio.htm",
        Page::Investments => "LearnAboutTheInvestingCenter.htm",
        Page::Loans => "LearnabouttheLoansDebtspage.htm",
        Page::Billing | Page::Invoices => "businesscentreoverview.html",
        Page::Planning => "LearnabouttheLifetimePlanner.htm",
        Page::Reports => "LearnabouttheReportChartGallery.htm",
        // Pagina nostra, senza riscontro nell'originale.
        Page::Tools => return None,
    })
}

impl Shell {
    /// F1 e «Guida in linea»: apre il pannello o aggiorna l'argomento.
    pub(super) fn open_help(&mut self) {
        let Some(topic) = topic(self.page) else {
            self.close_help();
            message(self.hwnd, NO_TOPIC, "Guida in linea");
            return;
        };
        let Some(chm) = find_chm() else {
            self.close_help();
            message(self.hwnd, MISSING_FILE, "Microsoft Money");
            return;
        };
        let Some(html_help) = html_help() else {
            self.close_help();
            message(self.hwnd, MISSING_FILE, "Microsoft Money");
            return;
        };
        let topic_name = wide("MoneyPane");
        let caption = wide("Guida in linea");
        let chm_wide = wide(&chm.display().to_string());
        let mut settings: WinType = unsafe { std::mem::zeroed() };
        settings.cb_struct = std::mem::size_of::<WinType>() as i32;
        settings.unicode_strings = 1;
        settings.type_name = topic_name.as_ptr();
        settings.valid_members = HHWIN_PARAM_PROPERTIES
            | HHWIN_PARAM_STYLES
            | HHWIN_PARAM_EXSTYLES
            | HHWIN_PARAM_RECT
            | HHWIN_PARAM_SHOWSTATE;
        settings.properties = HHWIN_PROP_NOTITLEBAR
            | HHWIN_PROP_NODEF_STYLES
            | HHWIN_PROP_NODEF_EXSTYLES
            | HHWIN_PROP_NO_TOOLBAR;
        settings.caption = caption.as_ptr();
        settings.styles = WS_CHILD | WS_VISIBLE;
        let (x, y, width, height) = self.help_body();
        settings.window_pos = Rect {
            left: x,
            top: y,
            right: x + width,
            bottom: y + height,
        };
        settings.show_state = SW_SHOW;
        settings.caller = self.hwnd;
        // Il tipo è globale al file: va registrato prima di aprire il documento.
        unsafe {
            html_help(
                self.hwnd,
                chm_wide.as_ptr(),
                HH_SET_WIN_TYPE,
                &settings as *const _ as usize,
            );
        }

        let url = wide(&format!("{}::/{topic}>MoneyPane", chm.display()));
        let hwnd = unsafe { html_help(self.hwnd, url.as_ptr(), HH_DISPLAY_TOPIC, 0) };
        if hwnd == 0 {
            self.close_help();
            message(self.hwnd, MISSING_FILE, "Microsoft Money");
            return;
        }
        self.help = Some(Pane { hwnd });
        self.place_help();
    }

    /// Chiude il pannello, se aperto. Il documento appartiene al thread di
    /// `hhctrl.ocx`: la chiusura passa da lì, non da `DestroyWindow`.
    pub(super) fn close_help(&mut self) {
        if let Some(pane) = self.help.take() {
            match html_help() {
                Some(html_help) => unsafe {
                    html_help(self.hwnd, std::ptr::null(), HH_CLOSE_ALL, 0);
                },
                None => unsafe {
                    PostMessageW(pane.hwnd, WM_CLOSE, 0, 0);
                },
            }
        }
    }

    /// Dopo un cambio di pagina il pannello segue la pagina, o si chiude.
    /// Una pagina senza argomento non apre un messaggio da sola: il messaggio
    /// appartiene solo a F1 e al menu.
    pub(super) fn follow_help(&mut self) {
        if self.help.is_none() {
            return;
        }
        if topic(self.page).is_some() {
            self.open_help();
        } else {
            self.close_help();
        }
    }

    /// Porta il documento dentro il riquadro del pannello.
    fn place_help(&mut self) {
        let (x, y, w, h) = self.help_body();
        let Some(pane) = &self.help else { return };
        unsafe {
            SetWindowPos(pane.hwnd, 0, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
        }
    }

    /// Riquadro del documento: margine interno, sotto la fascia.
    fn help_body(&self) -> (i32, i32, i32, i32) {
        let pane = help_rect(self.client);
        let top = pane.top + HEADER_HEIGHT;
        (
            pane.left + BODY_INSET,
            top,
            PANE_WIDTH - 2 * BODY_INSET,
            (pane.bottom - top).max(1),
        )
    }
}

/// Fascia del pannello. La disegna il guscio sopra la pagina; il documento è
/// una finestra figlia e copre da sola il corpo.
pub(super) fn header(shell: &mut Shell, c: &Canvas, client: Rect) {
    if shell.help.is_none() {
        return;
    }
    let pane = help_rect(client);
    let band = pane.top + 40;
    c.fill(
        Rect {
            left: pane.left,
            top: pane.top,
            right: pane.right,
            bottom: client.bottom,
        },
        PANE_BG,
    );
    c.fill(
        Rect {
            left: pane.left + BODY_INSET,
            top: band,
            right: pane.right - BODY_INSET,
            bottom: pane.top + HEADER_HEIGHT,
        },
        WHITE,
    );
    c.vline(pane.left, pane.top, client.bottom, HDR_EDGE);
    c.hline(pane.left, pane.right, band, HDR_EDGE);
    c.text(
        pane.left + 13,
        pane.top + 6,
        "Guida di Money",
        Style::Body,
        INK,
    );
    c.hline(pane.left + 8, pane.right - 8, pane.top + 20, HDR_EDGE);
    // Il testo è quello della testata della guida dell'originale; a 144 px
    // va su due righe come là.
    c.text(
        pane.left + 13,
        pane.top + 42,
        "Come si desidera",
        Style::Bold,
        INK,
    );
    c.text(
        pane.left + 13,
        pane.top + 56,
        "procedere?",
        Style::Bold,
        INK,
    );

    let close = Rect {
        left: pane.right - 21,
        top: pane.top + 4,
        right: pane.right - 5,
        bottom: pane.top + 18,
    };
    c.text_center(close.left, close.right, close.top, "×", Style::Bold, INK);
    shell.hits.add(
        close.left,
        close.top,
        close.right,
        close.bottom,
        Act::HelpClose,
    );
}

fn help_rect(client: Rect) -> Rect {
    Rect {
        left: (client.right - PANE_WIDTH).max(SIDEBAR_WIDTH),
        top: HEADER_BAND_BOTTOM,
        right: client.right,
        bottom: client.bottom,
    }
}

/// Il CHM accanto al programma, in `System\` come nell'installazione, oppure
/// quello incorporato in coda a `MSMONEY.EXE`: così il programma resta un
/// solo file, senza `Moneyfs.chm` da tenere accanto.
fn find_chm() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    if let Some(found) = exe.parent().and_then(chm_in) {
        return Some(found);
    }
    embedded_chm(&exe)
}

/// La guida in coda all'eseguibile va scritta in un file: `hhctrl.ocx` apre
/// percorsi, non memoria. Sta nella cartella dati, che è sempre scrivibile e
/// non viene toccata dalla disinstallazione.
fn embedded_chm(exe: &Path) -> Option<PathBuf> {
    let data = crate::install::embedded_help(exe)?;
    let dir = crate::storage::data_dir();
    let path = dir.join(CHM);
    let current = std::fs::metadata(&path)
        .map(|meta| meta.len())
        .unwrap_or(0);
    if current != data.len() as u64 {
        std::fs::create_dir_all(&dir).ok()?;
        std::fs::write(&path, &data).ok()?;
    }
    path.is_file().then_some(path)
}

fn chm_in(dir: &Path) -> Option<PathBuf> {
    let direct = dir.join(CHM);
    if direct.is_file() {
        return Some(direct);
    }
    let system = dir.join("System").join(CHM);
    system.is_file().then_some(system)
}

fn html_help() -> Option<HtmlHelp> {
    static LIBRARY: OnceLock<Hinstance> = OnceLock::new();
    let library = *LIBRARY.get_or_init(|| unsafe { LoadLibraryW(wide("hhctrl.ocx").as_ptr()) });
    if library == 0 {
        return None;
    }
    let address = unsafe { GetProcAddress(library, b"HtmlHelpW\0".as_ptr()) };
    if address.is_null() {
        return None;
    }
    Some(unsafe { std::mem::transmute::<*const c_void, HtmlHelp>(address) })
}

fn message(parent: Hwnd, text: &str, caption: &str) {
    let body = wide(text);
    let title = wide(caption);
    unsafe {
        MessageBoxW(parent, body.as_ptr(), title.as_ptr(), 0x0000_0030);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_struttura_ha_la_misura_di_htmlhelp() {
        assert_eq!(std::mem::size_of::<WinType>(), 280);
    }

    #[test]
    fn ogni_area_ha_l_argomento_dell_originale() {
        assert_eq!(
            topic(Page::Home),
            Some("LearnaboutmyFinancialHomePageinMoney.htm")
        );
        assert_eq!(
            topic(Page::Accounts),
            Some("LearnabouttheAccountOrganizer.htm")
        );
        assert_eq!(topic(Page::Invoices), Some("businesscentreoverview.html"));
        assert_eq!(topic(Page::Tools), None, "pagina senza riscontro");
    }

    #[test]
    fn trova_il_chm_accanto_o_in_system() {
        let root = std::env::temp_dir().join(format!("money_chm_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("System")).expect("cartella");
        std::fs::write(root.join("System").join(CHM), b"chm").expect("chm in System");
        assert_eq!(chm_in(&root), Some(root.join("System").join(CHM)));

        std::fs::write(root.join(CHM), b"chm").expect("chm accanto");
        assert_eq!(chm_in(&root), Some(root.join(CHM)));
        let _ = std::fs::remove_dir_all(&root);
    }
}
