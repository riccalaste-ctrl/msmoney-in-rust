//! style — il vocabolario visivo del guscio: colori, disegni e loro misure.
//!
//! Sono i valori letti uno per uno dalle catture certificate. Stanno qui e non
//! nelle pagine perché più aree li condividono; il colore di una pagina sola
//! resta accanto al disegno di quella pagina.

use super::look::{self, *};

/// Striscia della barra di scorrimento a destra della pagina.
pub(super) const SCROLL_STRIP: u32 = PAGE_BG;

/// Superfici e inchiostro del tema Cifra.
pub(super) const CREAM: u32 = PAGE_BG;
pub(super) const GROUP_FILL: u32 = SURFACE_MUTED;
pub(super) const WHITE: u32 = 0x00FF_FFFF;
pub(super) const SIDEBAR_TEXT: u32 = RAIL_TEXT;
pub(super) const HEAD_BLUE: u32 = ACCENT;
pub(super) const HEAD_GREEN: u32 = ACCENT;
pub(super) const GREEN_DARK: u32 = POSITIVE;
pub(super) const GREEN: u32 = POSITIVE;
pub(super) const GRAY: u32 = INK_SOFT;
pub(super) const RED: u32 = NEGATIVE;
pub(super) const RULE: u32 = BORDER;
pub(super) const GRID: u32 = CHART_GRID;
pub(super) const ROW_BG: u32 = rgb(0xFA, 0xFA, 0xFC);
pub(super) const HDR_BAND: u32 = rgb(0xF5, 0xF5, 0xF7);
pub(super) const HDR_EDGE: u32 = BORDER;
pub(super) const SIDEBAR_BG: u32 = RAIL;
pub(super) const HOME_SIDEBAR_BG: u32 = RAIL;
pub(super) const SIDEBAR_BAND: u32 = ACCENT_DARK;
pub(super) const TOOLBAR_BG: u32 = SURFACE;
pub(super) const TOOLBAR_TEXT: u32 = INK;
pub(super) const SCROLL_THUMB: u32 = BORDER_STRONG;
pub(super) const YELLOW: u32 = CHART_AMBER;

/// Testate originali delle aree, 660x46 a x=700, lette dalle catture
/// certificate. La sfumatura è la striscia di 345 colonne che raccorda il
/// crema al disegno e cambia con la tinta dell'area.
pub(super) const HEADER_HOME: &[u8] = include_bytes!("../../../assets/shell/header_home.bgra");
pub(super) const HOME_IE: &[u8] = include_bytes!("../../../assets/shell/home_ie.bgra");
pub(super) const HEADER_CONTI: &[u8] = include_bytes!("../../../assets/shell/header_conti.bgra");
pub(super) const HEADER_PAGAMENTI: &[u8] =
    include_bytes!("../../../assets/shell/header_pagamenti.bgra");
pub(super) const HEADER_INVESTIMENTI: &[u8] =
    include_bytes!("../../../assets/shell/header_investimenti.bgra");
pub(super) const HEADER_RENDICONTI: &[u8] =
    include_bytes!("../../../assets/shell/header_rendiconti.bgra");
pub(super) const HEADER_FADE_HOME: &[u8] =
    include_bytes!("../../../assets/shell/header_fade_home.bgra");
pub(super) const HEADER_FADE_CONTI: &[u8] =
    include_bytes!("../../../assets/shell/header_fade_conti.bgra");
pub(super) const HEADER_FADE_PAGAMENTI: &[u8] =
    include_bytes!("../../../assets/shell/header_fade_pagamenti.bgra");
pub(super) const HEADER_FADE_INVESTIMENTI: &[u8] =
    include_bytes!("../../../assets/shell/header_fade_investimenti.bgra");
pub(super) const HEADER_FADE_RENDICONTI: &[u8] =
    include_bytes!("../../../assets/shell/header_fade_rendiconti.bgra");

/// Pittura originale della barra comandi, dei pulsanti tondi e del collage
/// laterale: la struttura resta quella certificata, il tema cambia solo i
/// colori delle superfici.
pub(super) const NAV_ICONS: &[u8] = include_bytes!("../../../assets/shell/nav_icons.bgra");
pub(super) const NAV_ICONS_BACK: &[u8] =
    include_bytes!("../../../assets/shell/nav_icons_back.bgra");
pub(super) const NAV_ICONS_SIZE: (i32, i32) = (156, 23);
pub(super) const HELP_ICON: &[u8] = include_bytes!("../../../assets/shell/help_icon.bgra");
pub(super) const HELP_ICON_AT: (i32, i32) = (1338, 2);
pub(super) const HELP_ICON_SIZE: (i32, i32) = (16, 16);
pub(super) const SIDEBAR_ART: &[u8] = include_bytes!("../../../assets/shell/sidebar.bgra");
pub(super) const SIDEBAR_ART_COMPLETA: &[u8] =
    include_bytes!("../../../assets/shell/sidebar_completa.bgra");
pub(super) const SIDEBAR_ART_PERSONALIZZATA: &[u8] =
    include_bytes!("../../../assets/shell/sidebar_personalizzata.bgra");
pub(super) const SIDEBAR_SIZE: (i32, i32) = (144, 678);

/// Icone di riga dei Pagamenti, 11x9, ritagliate dalla cattura certificata.
pub(super) const ROW_PAYMENT: &[u8] = include_bytes!("../../../assets/shell/row_payment.bgra");
pub(super) const ROW_DEPOSIT: &[u8] = include_bytes!("../../../assets/shell/row_deposit.bgra");
pub(super) const ROW_TRANSFER: &[u8] = include_bytes!("../../../assets/shell/row_transfer.bgra");
/// Freccia dei sottomenu della barra laterale, 4x7 a (134,y+1): un triangolo
/// pieno, non il glifo «>».
pub(super) const ROW_ARROW: &[u8] = include_bytes!("../../../assets/shell/row_arrow.bgra");
pub(super) const ROW_ARROW_SIZE: (i32, i32) = (4, 7);
/// Triangolo che apre l'elenco delle viste dei Pagamenti, 8x4 a (165,133).
pub(super) const VIEW_TRIANGLE: &[u8] = include_bytes!("../../../assets/shell/view_triangle.bgra");
pub(super) const VIEW_TRIANGLE_SIZE: (i32, i32) = (8, 4);
/// Icona dei gruppi dell'elenco conti, 12x11 a (158,73): un foglio rigato
/// nero, non la griglia blu che il guscio disegnava.
pub(super) const GROUP_ICON: &[u8] = include_bytes!("../../../assets/shell/group_icon.bgra");
pub(super) const GROUP_ICON_SIZE: (i32, i32) = (9, 9);
/// Variante con il rettangolo puntinato del fuoco, sulla prima intestazione.
pub(super) const GROUP_ICON_FOCUS: &[u8] =
    include_bytes!("../../../assets/shell/group_icon_focus.bgra");
pub(super) const GROUP_ICON_FOCUS_SIZE: (i32, i32) = (12, 11);
/// Frecce della barra dell'elenco Pagamenti, 10x6, alla sua destra.
pub(super) const SCROLL_UP: &[u8] = include_bytes!("../../../assets/shell/scroll_up.bgra");
pub(super) const SCROLL_DOWN: &[u8] = include_bytes!("../../../assets/shell/scroll_down.bgra");
pub(super) const SCROLL_ARROW_SIZE: (i32, i32) = (10, 6);
/// Il segno che l'originale disegna dentro la fascia del gruppo investimenti,
/// subito dopo il nome del conto (19x9 a 270,109 in
/// `screenshots/orig/investimenti_portafoglio.png`): è un glifo, non una
/// forma da ridisegnare, quindi si copia dalla cattura.
pub(super) const GROUP_MARK: &[u8] = include_bytes!("../../../assets/shell/group_mark.bgra");
pub(super) const GROUP_MARK_SIZE: (i32, i32) = (19, 9);
/// Icone della barra dei rendiconti: posizione e misura sono quelle lette sulla
/// cattura certificata del rendiconto, il disegno è estratto (non ridisegnato).
/// L'icona del rendiconto personalizzato è ritagliata a (216,700) da
/// `screenshots/orig/rendiconto_destinazioni.png`; la versione precedente
/// aveva il foglio blu invece che beige.
/// Le stesse tre icone nel loro stato spento, ritagliate da
/// `rendiconto_categorie` (i rendiconti a elenco le mostrano grigie).
pub(super) const REPORT_ICONS_OFF: [&[u8]; 3] = [
    include_bytes!("../../../assets/shell/report_bars_off.bgra"),
    include_bytes!("../../../assets/shell/report_line_off.bgra"),
    include_bytes!("../../../assets/shell/report_pie_off.bgra"),
];
/// L'icona «Personalizza» accesa dei rendiconti Disponibilità e Impegni:
/// foglio blu, come nelle catture di Patrimonio, Saldo e Scadenzario.
pub(super) const REPORT_CUSTOM_ON: ((i32, i32), (i32, i32), &[u8]) = (
    (216, 700),
    (18, 16),
    include_bytes!("../../../assets/shell/report_custom_on.bgra"),
);
pub(super) const REPORT_ICONS: [((i32, i32), (i32, i32), &[u8]); 5] = [
    (
        (15, 702),
        (12, 14),
        include_bytes!("../../../assets/shell/report_page.bgra"),
    ),
    (
        (41, 701),
        (16, 15),
        include_bytes!("../../../assets/shell/report_bars.bgra"),
    ),
    (
        (71, 701),
        (16, 15),
        include_bytes!("../../../assets/shell/report_line.bgra"),
    ),
    (
        (102, 701),
        (15, 15),
        include_bytes!("../../../assets/shell/report_pie.bgra"),
    ),
    (
        (216, 700),
        (18, 16),
        include_bytes!("../../../assets/shell/report_custom.bgra"),
    ),
];
/// Riga scelta negli elenchi dell'area Investimenti (255,240,194).
pub(super) const SELECTED_ROW: u32 = SELECTED;

/// Fascia della barra laterale delle aree «a pagina di attività»
/// (Fatturazione e Pianificazione): (75,90,138), misurata sulla cattura.
pub(super) const AREA_BAND_BLUE: u32 = ACCENT_DARK;
