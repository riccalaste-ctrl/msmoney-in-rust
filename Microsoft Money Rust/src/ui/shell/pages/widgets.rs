//! widgets — i pezzi di pagina che tutte le pagine usano: sezioni, schede,
//! indicatori, intestazioni di tabella, collegamenti e pulsanti.

use super::super::*;
use super::super::paint::{Canvas, Head, Table};

impl Shell {
    // ------------------------------------------------------------- helpers

    pub(in crate::ui::shell) fn card(&self, hdc: Hdc, rect: Rect) {
        fill(hdc, rect, WHITE);
        hline(hdc, rect.left, rect.right, rect.top, HDR_EDGE);
        hline(hdc, rect.left, rect.right, rect.bottom - 1, HDR_EDGE);
        vline(hdc, rect.left, rect.top, rect.bottom, HDR_EDGE);
        vline(hdc, rect.right - 1, rect.top, rect.bottom, HDR_EDGE);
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
        let rect = Rect { left: x, top: y, right: x + width, bottom: y + 64 };
        self.card(hdc, rect);
        text(hdc, f, x + 12, y + 8, label, Style::Body, GRAY);
        text(hdc, f, x + 12, y + 26, value, Style::Number, value_color);
        text(hdc, f, x + 12, y + 50, caption, Style::Small, MUTED);
    }

    pub(in crate::ui::shell) fn table_head(&self, hdc: Hdc, x0: i32, x1: i32, y: i32, cols: &[(&str, i32, bool)]) {
        // La fascia finisce dove cade il filetto: sotto c'è la prima riga.
        let table = Table {
            left: x0,
            right: x1,
            head: Rect { left: x0, top: y, right: x1, bottom: y + 19 },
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
            fill(hdc, Rect { left: x0, top: y, right: x1, bottom: y + 18 }, ROW_BG);
        }
        hline(hdc, x0, x1, y + 17, GRID);
    }

    pub(in crate::ui::shell) fn link(&mut self, hdc: Hdc, x: i32, y: i32, label: &str, act: Act) {
        let f = self.fonts;
        text(hdc, f, x, y, label, Style::Body, INK);
        let width = measure(hdc, f, Style::Body, label);
        self.hits.add(x, y - 3, x + width, y + 12, act);
    }

    pub(in crate::ui::shell) fn action_button(&mut self, hdc: Hdc, x: i32, y: i32, width: i32, label: &str, act: Act) {
        let f = self.fonts;
        fill(hdc, Rect { left: x, top: y, right: x + width, bottom: y + 20 }, WHITE);
        hline(hdc, x, x + width, y, HDR_EDGE);
        hline(hdc, x, x + width, y + 19, HDR_EDGE);
        vline(hdc, x, y, y + 20, HDR_EDGE);
        vline(hdc, x + width - 1, y, y + 20, HDR_EDGE);
        text_center(hdc, f, x, x + width, y + 4, label, Style::Body, INK);
        self.hits.add(x, y, x + width, y + 20, act);
    }

    /// Intestazione di sezione: testo colorato e filetto chiaro sotto.
    pub(in crate::ui::shell) fn section(&mut self, hdc: Hdc, x: i32, y: i32, label: &str, rule_end: i32) {
        self.section_colored(hdc, x, y, label, rule_end, HEAD_BLUE);
    }

    pub(in crate::ui::shell) fn section_colored(&mut self, hdc: Hdc, x: i32, y: i32, label: &str, rule_end: i32, color: u32) {
        let f = self.fonts;
        text(hdc, f, x, y, label, Style::Bold, color);
        hline(hdc, x, rule_end, y + 14, RULE);
    }

    pub(in crate::ui::shell) fn section_icon(&mut self, hdc: Hdc, x: i32, y: i32, label: &str, rule_end: i32, kind: Icon) {
        icon(hdc, x, y, kind);
        self.section_colored(hdc, x + 18, y, label, rule_end, HEAD_BLUE);
    }

    /// Gruppo «Conti giornalieri»: intestazione, colonne e righe vere.
    pub(in crate::ui::shell) fn account_group(&mut self, hdc: Hdc, x: i32, y: i32, accounts: &[Account], link: bool) {
        let f = self.fonts;
        self.section(hdc, x, y, "Conti giornalieri", 851);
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
        let label = if link { "Vai all'elenco conti" } else { "Vai all'elenco conti" };
        self.link(hdc, x, row + 2, label, Act::Go(Page::Accounts));
    }
}
