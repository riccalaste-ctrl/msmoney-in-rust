//! style — il vocabolario visivo del guscio: colori, disegni e loro misure.
//!
//! Sono i valori letti uno per uno dalle catture certificate. Stanno qui e non
//! nelle pagine perché più aree li condividono; il colore di una pagina sola
//! resta accanto al disegno di quella pagina.

/// Striscia della barra di scorrimento a destra della pagina.
pub(super) const SCROLL_STRIP: u32 = 0x00F0_F0F0;
pub(super) const SCROLL_ARROW: u32 = 0x00A4_A4A4;

/// Colori letti dall'originale (COLORREF: 0x00BBGGRR).
pub(super) const CREAM: u32 = 0x00F9_FEFF; // (255,254,249)
pub(super) const WHITE: u32 = 0x00FF_FFFF;
/// Testo delle voci della barra laterale: bianco caldo, non bianco puro.
pub(super) const SIDEBAR_TEXT: u32 = 0x00EF_F7F7; // (247,247,239)
pub(super) const INK: u32 = 0x0000_0000;
pub(super) const HEAD_BLUE: u32 = 0x008F_5345; // (69,83,143)
pub(super) const HEAD_GREEN: u32 = 0x0040_6B31; // (49,107,64)
pub(super) const GREEN_DARK: u32 = 0x0000_3300; // (0,51,0)
pub(super) const GREEN: u32 = 0x0000_6600; // (0,102,0)
pub(super) const GRAY: u32 = 0x002A_2A2A; // (42,42,42)
pub(super) const MUTED: u32 = 0x0060_6060; // (96,96,96)
pub(super) const RED: u32 = 0x0000_00BB; // (187,0,0)
pub(super) const RULE: u32 = 0x00BD_C9CD; // (205,201,189) filetto sotto le intestazioni
pub(super) const GRID: u32 = 0x00CF_CFCF; // (207,207,207) righe del registro
pub(super) const ROW_BG: u32 = 0x00EF_F7F7; // (247,247,239)
pub(super) const HDR_BAND: u32 = 0x00D9_E5E9; // (233,229,217)
pub(super) const HDR_EDGE: u32 = 0x00B3_BFC3; // (195,191,179)
pub(super) const SIDEBAR_BG: u32 = 0x0037_3737; // (55,55,55)
pub(super) const HOME_SIDEBAR_BG: u32 = 0x0019_1919; // (25,25,25), sotto il disegno della Panoramica
pub(super) const SIDEBAR_BAND: u32 = 0x005E_8152; // (82,129,94)
pub(super) const TOOLBAR_BG: u32 = 0x005B_5B5B; // (91,91,91)
pub(super) const TOOLBAR_TEXT: u32 = 0x00EC_EEF0; // (240,238,236)
pub(super) const SCROLL_THUMB: u32 = 0x00A4_A4A4;
pub(super) const YELLOW: u32 = 0x0000_CCFF;

/// Pittura presa dall'originale: pulsanti tondi, collage laterale, fasce.
pub(super) const NAV_ICONS: &[u8] = include_bytes!("../../../assets/shell/nav_icons.bgra");
/// La stessa striscia su una pagina con cronologia: Indietro acceso.
pub(super) const NAV_ICONS_BACK: &[u8] = include_bytes!("../../../assets/shell/nav_icons_back.bgra");
/// Il «?» della Guida, in cima a destra: 16x16 a (1338,2).
pub(super) const HELP_ICON: &[u8] = include_bytes!("../../../assets/shell/help_icon.bgra");
pub(super) const HELP_ICON_AT: (i32, i32) = (1338, 2);
pub(super) const HELP_ICON_SIZE: (i32, i32) = (16, 16);
/// La colonna della Panoramica, ritagliata dalla cattura certificata
/// `screenshots/orig/home.png` (x 0..144, y 20..698): porta il nome del file
/// personale e il controllo «Visualizza:». Le tre varianti differiscono solo
/// per il pallino del radio scelto, come nell'originale.
pub(super) const SIDEBAR_ART: &[u8] = include_bytes!("../../../assets/shell/sidebar.bgra");
pub(super) const SIDEBAR_ART_COMPLETA: &[u8] =
    include_bytes!("../../../assets/shell/sidebar_completa.bgra");
pub(super) const SIDEBAR_ART_PERSONALIZZATA: &[u8] =
    include_bytes!("../../../assets/shell/sidebar_personalizzata.bgra");
/// Il globo con la freccia rossa delle due voci «in linea» della Panoramica:
/// ritagliato dalla cattura certificata (20x16, identico nelle due posizioni).
pub(super) const HOME_IE: &[u8] = include_bytes!("../../../assets/shell/home_ie.bgra");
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
pub(super) const GROUP_ICON_SIZE: (i32, i32) = (12, 11);
/// Il ricciolo blu accanto al titolo «Consigli di Money», 16x18 a (872,126).
pub(super) const CONSIGLI_ICON: &[u8] = include_bytes!("../../../assets/shell/cons_icon.bgra");
pub(super) const CONSIGLI_ICON_SIZE: (i32, i32) = (16, 18);
/// Frecce della barra dell'elenco Pagamenti, 10x6, alla sua destra.
pub(super) const SCROLL_UP: &[u8] = include_bytes!("../../../assets/shell/scroll_up.bgra");
pub(super) const SCROLL_DOWN: &[u8] = include_bytes!("../../../assets/shell/scroll_down.bgra");
pub(super) const SCROLL_ARROW_SIZE: (i32, i32) = (10, 6);
pub(super) const HEADER_HOME: &[u8] = include_bytes!("../../../assets/shell/header_home.bgra");
pub(super) const HEADER_CONTI: &[u8] = include_bytes!("../../../assets/shell/header_conti.bgra");
pub(super) const HEADER_PAGAMENTI: &[u8] = include_bytes!("../../../assets/shell/header_pagamenti.bgra");
pub(super) const HEADER_INVESTIMENTI: &[u8] = include_bytes!("../../../assets/shell/header_investimenti.bgra");
pub(super) const HEADER_RENDICONTI: &[u8] = include_bytes!("../../../assets/shell/header_rendiconti.bgra");
/// Raccordo crema/disegno: una striscia di 345 colonne, uguale su ogni riga
/// della fascia e diversa per area perché arriva alla tinta del disegno.
pub(super) const HEADER_FADE_HOME: &[u8] = include_bytes!("../../../assets/shell/header_fade_home.bgra");
pub(super) const HEADER_FADE_CONTI: &[u8] = include_bytes!("../../../assets/shell/header_fade_conti.bgra");
pub(super) const HEADER_FADE_PAGAMENTI: &[u8] =
    include_bytes!("../../../assets/shell/header_fade_pagamenti.bgra");
pub(super) const HEADER_FADE_INVESTIMENTI: &[u8] =
    include_bytes!("../../../assets/shell/header_fade_investimenti.bgra");
pub(super) const HEADER_FADE_RENDICONTI: &[u8] =
    include_bytes!("../../../assets/shell/header_fade_rendiconti.bgra");
pub(super) const SIDEBAR_INVEST: &[u8] = include_bytes!("../../../assets/shell/sidebar_investimenti.bgra");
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
pub(super) const REPORT_ICONS: [((i32, i32), (i32, i32), &[u8]); 5] = [
    ((15, 702), (12, 14), include_bytes!("../../../assets/shell/report_page.bgra")),
    ((41, 701), (16, 15), include_bytes!("../../../assets/shell/report_bars.bgra")),
    ((71, 701), (16, 15), include_bytes!("../../../assets/shell/report_line.bgra")),
    ((102, 701), (15, 15), include_bytes!("../../../assets/shell/report_pie.bgra")),
    ((216, 700), (18, 16), include_bytes!("../../../assets/shell/report_custom.bgra")),
];
/// Le icone della barra sono alte 23 righe: le tre righe sotto la cella di
/// 20 portano l'arco inferiore dei cerchi, che la cattura mostra.
pub(super) const NAV_ICONS_SIZE: (i32, i32) = (156, 23);
pub(super) const SIDEBAR_SIZE: (i32, i32) = (144, 678);
/// Illustrazione della barra laterale Investimenti: dalla fascia dell'area
/// in giù, come nella cattura.
pub(super) const SIDEBAR_INVEST_SIZE: (i32, i32) = (144, 592);
/// Riga scelta negli elenchi dell'area Investimenti (255,240,194).
pub(super) const SELECTED_ROW: u32 = 0x00C2_F0FF;

/// Fascia della barra laterale delle aree «a pagina di attività»
/// (Fatturazione e Pianificazione): (75,90,138), misurata sulla cattura.
pub(super) const AREA_BAND_BLUE: u32 = 0x008A_5A4B;
