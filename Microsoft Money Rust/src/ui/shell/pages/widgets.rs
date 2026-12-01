//! widgets — i pezzi di pagina che tutte le pagine usano: sezioni, schede,
//! indicatori, intestazioni di tabella, collegamenti e pulsanti.

use super::super::paint::{Canvas, Head, Table};
use super::super::*;

impl Shell {
    // ------------------------------------------------------------- helpers

    pub(in crate::ui::shell) fn card(&self, hdc: Hdc, rect: Rect) {
        Canvas::new(hdc, self.fonts).round_rect(rect, 12, SURFACE, BORDER);
    }

    /// Scheda del nuovo linguaggio visivo: angoli da 10 px, ombra appena
    /// accennata e bordo freddo. Non sposta i controlli, cambia solo il cromo.
    pub(in crate::ui::shell) fn soft_card(&self, hdc: Hdc, rect: Rect) {
        let c = Canvas::new(hdc, self.fonts);
        // Un'ombra di un pixel e un bordo freddo: la scheda si stacca dal
        // fondo senza la cornice nera del vecchio gestionale.
        c.round_rect(
            Rect {
                left: rect.left + 1,
                top: rect.top + 3,
                right: rect.right + 1,
                bottom: rect.bottom + 3,
            },
            13,
            CARD_SHADOW,
            CARD_SHADOW,
        );
        c.round_rect(rect, 12, SURFACE, BORDER);
    }

    /// Barra di avanzamento sottile: fondo freddo e riempimento in accento.
    pub(in crate::ui::shell) fn progress(
        &self,
        hdc: Hdc,
        left: i32,
        top: i32,
        width: i32,
        ratio: f64,
        color: u32,
    ) {
        let c = Canvas::new(hdc, self.fonts);
        let rail = Rect {
            left,
            top,
            right: left + width,
            bottom: top + 5,
        };
        c.round_rect(rail, 2, SURFACE_MUTED, SURFACE_MUTED);
        let filled = ((width as f64) * ratio.clamp(0.0, 1.0)).round() as i32;
        if filled > 0 {
            c.round_rect(
                Rect {
                    left,
                    top,
                    right: left + filled.max(5),
                    bottom: top + 5,
                },
                2,
                color,
                color,
            );
        }
    }

    /// Pulsante primario pieno, con etichetta bianca centrata.
    pub(in crate::ui::shell) fn primary_button(
        &mut self,
        hdc: Hdc,
        rect: Rect,
        label: &str,
        act: Act,
    ) {
        let c = Canvas::new(hdc, self.fonts);
        let hover = self.hover == Some(act);
        c.round_rect(rect, 7, if hover { ACCENT_DARK } else { ACCENT }, ACCENT);
        let width = c.measure(Style::Bold, label);
        c.text(
            rect.left + (rect.right - rect.left - width).max(2) / 2,
            rect.top + (rect.bottom - rect.top - 15).max(2) / 2,
            label,
            Style::Bold,
            WHITE,
        );
        self.hits
            .add(rect.left, rect.top, rect.right, rect.bottom, act);
    }

    /// Pulsante secondario: superficie bianca e bordo freddo.
    pub(in crate::ui::shell) fn secondary_button(
        &mut self,
        hdc: Hdc,
        rect: Rect,
        label: &str,
        act: Act,
    ) {
        let c = Canvas::new(hdc, self.fonts);
        let hover = self.hover == Some(act);
        c.round_rect(
            rect,
            7,
            if hover { ACCENT_SOFT } else { SURFACE },
            if hover { ACCENT } else { BORDER },
        );
        let width = c.measure(Style::Body, label);
        c.text(
            rect.left + (rect.right - rect.left - width).max(2) / 2,
            rect.top + (rect.bottom - rect.top - 15).max(2) / 2,
            label,
            Style::Bold,
            if hover { ACCENT_DARK } else { INK },
        );
        self.hits
            .add(rect.left, rect.top, rect.right, rect.bottom, act);
    }

    pub(in crate::ui::shell) fn kpi(
        &self,
        hdc: Hdc,
        x: i32,
        y: i32,
        width: i32,
        label: &str,
        value: &str,
        caption: &str,
        value_color: u32,
    ) {
        let f = self.fonts;
        let rect = Rect {
            left: x,
            top: y,
            right: x + width,
            bottom: y + 72,
        };
        self.soft_card(hdc, rect);
        text(hdc, f, x + 14, y + 8, label, Style::Label, MUTED);
        text(hdc, f, x + 12, y + 26, value, Style::Number, value_color);
        // La didascalia sta sotto l'inchiostro del numero da 28 px: a +50 lo
        // attraversava e la cifra sembrava tagliata dal bordo della scheda.
        text(hdc, f, x + 14, y + 56, caption, Style::Small, MUTED);
    }

    pub(in crate::ui::shell) fn table_head(
        &self,
        hdc: Hdc,
        x0: i32,
        x1: i32,
        y: i32,
        cols: &[(&str, i32, bool)],
    ) {
        // La fascia finisce dove cade il filetto: sotto c'è la prima riga.
        let table = Table {
            left: x0,
            right: x1,
            head: Rect {
                left: x0,
                top: y,
                right: x1,
                bottom: y + 19,
            },
            rule_end: y + 19,
            rules: &[],
            label_y: y + 4,
            top_rule: false,
            face: HDR_BAND,
            edge: HDR_EDGE,
            body: None,
            row_h: 0,
        };
        let heads: Vec<Head> = cols
            .iter()
            .map(|(label, x, right)| {
                if *right {
                    Head::right(label, *x, 0)
                } else {
                    Head::left(label, *x)
                }
            })
            .collect();
        table.header(&Canvas::new(hdc, self.fonts), &heads);
    }

    pub(in crate::ui::shell) fn table_row(&self, hdc: Hdc, x0: i32, x1: i32, y: i32, alt: bool) {
        if alt {
            fill(
                hdc,
                Rect {
                    left: x0,
                    top: y,
                    right: x1,
                    bottom: y + 18,
                },
                ROW_BG,
            );
        }
        hline(hdc, x0, x1, y + 17, GRID);
    }

    pub(in crate::ui::shell) fn link(&mut self, hdc: Hdc, x: i32, y: i32, label: &str, act: Act) {
        let f = self.fonts;
        let width = measure(hdc, f, Style::Body, label);
        let hover = self.hover == Some(act);
        if hover {
            Canvas::new(hdc, f).round_rect(
                Rect {
                    left: x - 3,
                    top: y - 3,
                    right: x + width + 4,
                    bottom: y + 16,
                },
                4,
                ACCENT_SOFT,
                ACCENT_SOFT,
            );
        }
        // L'originale ritaglia il testo sul bordo del controllo: la colonna
        // x-1 non porta la frangia ClearType.
        text_clipped(hdc, f, x, y, label, Style::Body, ACCENT_DARK);
        if hover {
            hline(hdc, x, x + width, y + 16, ACCENT);
        }
        self.hits.add(x, y - 3, x + width, y + 16, act);
    }

    pub(in crate::ui::shell) fn action_button(
        &mut self,
        hdc: Hdc,
        x: i32,
        y: i32,
        width: i32,
        label: &str,
        act: Act,
    ) {
        let f = self.fonts;
        let c = Canvas::new(hdc, f);
        let hover = self.hover == Some(act);
        c.round_rect(
            Rect {
                left: x,
                top: y,
                right: x + width,
                bottom: y + 20,
            },
            6,
            if hover { ACCENT_SOFT } else { SURFACE },
            if hover { ACCENT } else { BORDER },
        );
        text_center(
            hdc,
            f,
            x,
            x + width,
            y + 4,
            label,
            Style::Bold,
            if hover { ACCENT_DARK } else { INK_SOFT },
        );
        self.hits.add(x, y, x + width, y + 20, act);
    }

    /// Intestazione di sezione: testo colorato e filetto chiaro sotto.
    pub(in crate::ui::shell) fn section(
        &mut self,
        hdc: Hdc,
        x: i32,
        y: i32,
        label: &str,
        rule_end: i32,
    ) {
        self.section_colored(hdc, x, y, label, rule_end, HEAD_BLUE);
    }

    pub(in crate::ui::shell) fn section_colored(
        &mut self,
        hdc: Hdc,
        x: i32,
        y: i32,
        label: &str,
        rule_end: i32,
        color: u32,
    ) {
        let f = self.fonts;
        // Intestazione di sezione: gerarchia vera, senza il filetto sottile
        // che con il testo più grande tagliava le discendenti.
        let _ = rule_end;
        text_clipped(hdc, f, x, y, label, Style::Section, color);
    }

    pub(in crate::ui::shell) fn section_icon(
        &mut self,
        hdc: Hdc,
        x: i32,
        y: i32,
        label: &str,
        rule_end: i32,
        kind: Icon,
    ) {
        icon(hdc, x, y, kind);
        self.section_colored(hdc, x + 18, y, label, rule_end, HEAD_BLUE);
    }

    /// Gruppo «Conti giornalieri»: intestazione, colonne e righe vere.
    pub(in crate::ui::shell) fn account_group(
        &mut self,
        hdc: Hdc,
        x: i32,
        y: i32,
        accounts: &[Account],
        link: bool,
    ) {
        let f = self.fonts;
        let title = if link {
            "Altri conti"
        } else {
            "Conti giornalieri"
        };
        self.section(hdc, x, y, title, 851);
        text(hdc, f, x, y + 22, "Conto", Style::Bold, INK);
        text_right(hdc, f, 851, y + 22, "Saldo finale", Style::Bold, INK);
        let mut row = y + 40;
        for account in accounts.iter().skip(if link { 2 } else { 0 }).take(2) {
            let name = ellipsis(&account.name, hdc, f, Style::Body, 120);
            text(hdc, f, x, row, &name, Style::Body, INK);
            let balance = self.app.db.balance(account.id).unwrap_or_default();
            let shown = money(&self.app, balance);
            text_right(hdc, f, 851, row, &shown, Style::Body, INK);
            let id = account.id;
            self.hits.add(x, row - 3, 851, row + 12, Act::Account(id));
            row += 18;
        }
        let label = if link {
            "Vai all'elenco conti"
        } else {
            "Vai all'elenco conti"
        };
        self.link(hdc, x, row + 2, label, Act::Go(Page::Accounts));
    }
}
