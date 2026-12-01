//! look — identità e token visivi del guscio "Cifra".
//!
//! Il prodotto non usa più la tavolozza, i caratteri o le illustrazioni del
//! gestionale storico: qui vivono i soli valori condivisi dalla cornice e
//! dalle pagine. I colori sono COLORREF (0x00BBGGRR), come le API GDI.

pub const APP_NAME: &str = "Cifra";
pub const APP_TAGLINE: &str = "Le tue finanze, chiare.";
pub const APP_TITLE: &str = "Cifra — Archivio personale";
pub const FILE_DESCRIPTION: &str = "Archivio di Cifra";

/// Converte un colore RGB leggibile nel COLORREF usato da GDI.
pub const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    ((b as u32) << 16) | ((g as u32) << 8) | (r as u32)
}

// Tavolozza «Cifra 9»: superfici chiare, inchiostro freddo e un solo accento
// verde-petrolio. Il rail non è più una lastra nera: è la stessa superficie
// della finestra, separata da un filo, e lascia respirare i contenuti.
pub const PAGE_BG: u32 = rgb(0xF3, 0xF5, 0xF7);
pub const SURFACE: u32 = rgb(0xFF, 0xFF, 0xFF);
pub const SURFACE_MUTED: u32 = rgb(0xEC, 0xF1, 0xF3);
pub const RAIL: u32 = rgb(0xF8, 0xFA, 0xFB);
pub const RAIL_HOVER: u32 = rgb(0xE4, 0xF1, 0xEE);
pub const RAIL_LINE: u32 = rgb(0xDD, 0xE5, 0xE8);
pub const INK: u32 = rgb(0x17, 0x23, 0x2B);
pub const INK_SOFT: u32 = rgb(0x3C, 0x4B, 0x55);
pub const MUTED: u32 = rgb(0x6D, 0x7C, 0x87);
pub const RAIL_TEXT: u32 = rgb(0x24, 0x31, 0x3A);
pub const RAIL_MUTED: u32 = rgb(0x76, 0x84, 0x8E);
pub const ACCENT: u32 = rgb(0x0E, 0x7C, 0x6B);
pub const ACCENT_DARK: u32 = rgb(0x0A, 0x5C, 0x51);
pub const ACCENT_SOFT: u32 = rgb(0xE3, 0xF3, 0xEF);
pub const ACCENT_LIGHT: u32 = rgb(0x6A, 0xC7, 0xB5);
pub const BORDER: u32 = rgb(0xDD, 0xE3, 0xE7);
pub const BORDER_STRONG: u32 = rgb(0xC3, 0xCD, 0xD3);
pub const CARD_SHADOW: u32 = rgb(0xE7, 0xEC, 0xEF);
pub const POSITIVE: u32 = rgb(0x24, 0x8A, 0x3D);
pub const NEGATIVE: u32 = rgb(0xC6, 0x28, 0x28);
pub const WARNING: u32 = rgb(0xB2, 0x50, 0x00);
pub const CHART_AMBER: u32 = rgb(0xE0, 0x9B, 0x32);
pub const AMBER_LIGHT: u32 = rgb(0xF2, 0xC2, 0x7A);
pub const CHART_INDIGO: u32 = rgb(0x5E, 0x5C, 0xE6);
pub const CHART_ROSE: u32 = rgb(0xD9, 0x4A, 0x6A);
pub const CHART_SLATE: u32 = rgb(0x64, 0x74, 0x8B);
pub const CHART_GREEN: u32 = rgb(0x24, 0x8A, 0x3D);
pub const CHART_GRID: u32 = rgb(0xE8, 0xE8, 0xED);
pub const CHART_BLUE: u32 = rgb(0x2F, 0x6F, 0xED);
pub const SELECTED: u32 = rgb(0xE3, 0xF3, 0xEF);

// Tinte delle aree: abbastanza diverse da orientarsi, abbastanza vicine da
// non trasformare la cornice in un arcobaleno.
pub const AREA_HOME: u32 = rgb(0x0E, 0x7C, 0x6B);
pub const AREA_CONTI: u32 = rgb(0x25, 0x63, 0xEB);
pub const AREA_PAGAMENTI: u32 = rgb(0x0E, 0x7C, 0x6B);
pub const AREA_INVESTIMENTI: u32 = rgb(0xB4, 0x53, 0x09);
pub const AREA_ATTIVITA: u32 = rgb(0x4F, 0x46, 0xE5);
pub const AREA_RENDICONTI: u32 = rgb(0xBE, 0x12, 0x3C);
pub const AREA_ALTRO: u32 = rgb(0x47, 0x55, 0x69);
