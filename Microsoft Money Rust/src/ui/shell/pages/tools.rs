//! tools — una pagina del guscio, con le sue misure e i suoi hit.

use super::super::*;
use crate::storage::Db;

impl Shell {
    // -------------------------------------------------------------- Strumenti

    pub(super) fn paint_tools(&mut self, hdc: Hdc, client: Rect) {
        let f = self.fonts;
        let left = Rect { left: 158, top: 86, right: 640, bottom: 470 };
        self.card(hdc, left);
        text(hdc, f, 174, 100, "File di Money", Style::Bold, HEAD_BLUE);
        text(
            hdc,
            f,
            174,
            118,
            "Aprire un archivio .mny originale (MSISAM/Jet 4) senza installare Jet, MDAC o",
            Style::Small,
            MUTED,
        );
        text(hdc, f, 174, 130, "componenti Microsoft.", Style::Small, MUTED);
        let actions: [(&str, i32, Act); 7] = [
            ("Apri file .mny…", 148, Act::OpenArchive),
            ("Importa operazioni QIF…", 178, Act::ImportQif),
            ("Esporta operazioni QIF…", 208, Act::ExportQif),
            ("Esporta operazioni CSV…", 238, Act::ExportCsv),
            ("Backup archivio…", 268, Act::Backup),
            ("Ripristina backup…", 298, Act::RestoreBackup),
            ("Ripristina dati originali…", 328, Act::ResetSeed),
        ];
        for (label, y, act) in actions {
            let width = measure(hdc, f, Style::Body, label) + 24;
            self.action_button(hdc, 174, y, width.max(200), label, act);
        }
        text(hdc, f, 174, 366, "Archivio corrente", Style::Bold, INK);
        let path = self.app.db_path.display().to_string();
        let short = ellipsis(&path, hdc, f, Style::Small, 420);
        text(hdc, f, 174, 382, &short, Style::Small, MUTED);
        text(
            hdc,
            f,
            174,
            400,
            &format!(
                "{} conti · {} operazioni · {} categorie · {} titoli",
                self.app.accounts.len(),
                self.app.snapshot.tx_count,
                self.app.snapshot.category_count,
                self.app.snapshot.security_count
            ),
            Style::Body,
            INK,
        );

        let right = Rect { left: 660, top: 86, right: client.right - 30, bottom: 450 };
        self.card(hdc, right);
        text(hdc, f, 676, 100, "Convertitore valute", Style::Bold, HEAD_BLUE);

        // I campi sono veri: il bordo blu segue il fuoco e il testo viene
        // dallo stato del guscio, non da una costante dipinta.
        let amount_focus = self.converter_focus == Some(0);
        let amount_shown = self.converter_amount.clone();
        self.converter_field(hdc, 676, 120, 130, &amount_shown, amount_focus);
        self.hits
            .add(676, 120, 806, 140, Act::ConverterFocus(0));

        let from = crate::engine::currency::code_at(self.converter_from);
        let to = crate::engine::currency::code_at(self.converter_to);
        self.converter_choice(hdc, 818, 120, 60, from, self.converter_focus == Some(1), 1);
        text(hdc, f, 884, 124, "→", Style::Body, INK);
        self.converter_choice(hdc, 912, 120, 60, to, self.converter_focus == Some(2), 2);
        self.action_button(hdc, 986, 120, 70, "Inverti", Act::ConverterSwap);

        text(hdc, f, 676, 152, "Tasso valore non euro (per 1 EUR)", Style::Small, MUTED);
        let rate_focus = self.converter_focus == Some(3);
        let rate_shown = self.converter_rate.clone();
        self.converter_field(hdc, 676, 166, 130, &rate_shown, rate_focus);
        self.hits
            .add(676, 166, 806, 186, Act::ConverterFocus(3));
        match self.converter_result() {
            Some(result) => {
                let left = format!(
                    "{} {}",
                    crate::money::format_money(
                        crate::money::parse_amount(&self.converter_amount).unwrap_or(Money::ZERO),
                        from
                    ),
                    from
                );
                let _ = left;
                text(
                    hdc,
                    f,
                    676,
                    200,
                    &format!(
                        "{} = {}",
                        crate::money::format_money(
                            crate::money::parse_amount(&self.converter_amount).unwrap_or(Money::ZERO),
                            from
                        ),
                        crate::money::format_money(result, to)
                    ),
                    Style::Body,
                    INK,
                );
            }
            None => text(hdc, f, 676, 200, "Valore non valido", Style::Body, RED),
        }
        if let Some(note) = crate::engine::currency::rate_note(
            from,
            self.app.db.historical_rate(from).ok().flatten(),
        ) {
            text(hdc, f, 676, 216, &note, Style::Small, MUTED);
        }
        hline(hdc, 676, client.right - 46, 240, RULE);
        text(hdc, f, 676, 254, "Impostazioni", Style::Bold, HEAD_BLUE);
        text(hdc, f, 676, 276, "Valuta di visualizzazione", Style::Body, INK);
        let currency = self.app.settings_currency.clone();
        let width = measure(hdc, f, Style::Body, &currency) + 48;
        self.action_button(hdc, 850, 272, width.max(80), &currency, Act::Currency);
        self.action_button(hdc, 676, 306, 210, "Informazioni su Money…", Act::About);
        self.action_button(hdc, 676, 334, 210, "Trova e sostituisci…", Act::Find);
        self.action_button(hdc, 676, 362, 210, "Calcolatrice…", Act::Calculator);
        self.action_button(hdc, 676, 390, 210, "Opzioni…", Act::Options);
        if !self.status.is_empty() {
            text(hdc, f, 676, 430, &ellipsis(&self.status, hdc, f, Style::Small, 520), Style::Small, MUTED);
        }
    }

    fn converter_field(&mut self, hdc: Hdc, left: i32, top: i32, width: i32, value: &str, focus: bool) {
        let f = self.fonts;
        let right = left + width;
        fill(hdc, Rect { left, top, right, bottom: top + 20 }, WHITE);
        let edge = if focus { HEAD_BLUE } else { HDR_EDGE };
        hline(hdc, left, right, top, edge);
        hline(hdc, left, right, top + 19, edge);
        vline(hdc, left, top, top + 20, edge);
        vline(hdc, right - 1, top, top + 20, edge);
        text(hdc, f, left + 4, top + 4, value, Style::Body, INK);
        if focus {
            let caret = left + 4 + measure(hdc, f, Style::Body, value).min(width - 18);
            fill(hdc, Rect { left: caret, top: top + 4, right: caret + 1, bottom: top + 17 }, INK);
        }
    }

    fn converter_choice(
        &mut self,
        hdc: Hdc,
        left: i32,
        top: i32,
        width: i32,
        code: &str,
        focus: bool,
        field: usize,
    ) {
        let f = self.fonts;
        let right = left + width;
        fill(hdc, Rect { left, top, right, bottom: top + 20 }, WHITE);
        let edge = if focus { HEAD_BLUE } else { HDR_EDGE };
        hline(hdc, left, right, top, edge);
        hline(hdc, left, right, top + 19, edge);
        vline(hdc, left, top, top + 20, edge);
        vline(hdc, right - 1, top, top + 20, edge);
        text(hdc, f, left + 3, top + 4, "◀", Style::Small, GRAY);
        text(hdc, f, left + 16, top + 4, code, Style::Body, INK);
        text(hdc, f, right - 11, top + 4, "▶", Style::Small, GRAY);
        self.hits
            .add(left, top, left + 14, top + 20, Act::ConverterCycle(field, -1));
        self.hits
            .add(left + 14, top, right - 14, top + 20, Act::ConverterFocus(field));
        self.hits
            .add(right - 14, top, right, top + 20, Act::ConverterCycle(field, 1));
    }

    /// Converte il testo del campo con il tasso manuale e le valute scelte.
    pub(in crate::ui::shell) fn converter_result(&self) -> Option<Money> {
        convert_amount(
            &self.converter_amount,
            crate::engine::currency::code_at(self.converter_from),
            crate::engine::currency::code_at(self.converter_to),
            &self.converter_rate,
            &self.app.db,
        )
    }

    pub(in crate::ui::shell) fn converter_active(&self) -> bool {
        self.page == Page::Tools && self.converter_focus.is_some()
    }

    pub(in crate::ui::shell) fn converter_char(&mut self, ch: char) -> bool {
        let Some(field) = self.converter_focus else {
            return false;
        };
        if field != 0 && field != 3 {
            return false;
        }
        if ch.is_control() || !(ch.is_ascii_digit() || ch == ',' || ch == '.' || ch == '-') {
            return false;
        }
        let value = if field == 0 {
            &mut self.converter_amount
        } else {
            &mut self.converter_rate
        };
        if self.converter_replace {
            value.clear();
            self.converter_replace = false;
        }
        if value.len() < 18 {
            value.push(ch);
        }
        true
    }

    pub(in crate::ui::shell) fn converter_key(&mut self, code: usize) -> bool {
        let Some(field) = self.converter_focus else {
            return false;
        };
        match code {
            0x09 => {
                self.converter_focus = Some((field + 1) % 4);
                self.converter_replace = true;
                true
            }
            0x1B => {
                self.converter_focus = None;
                true
            }
            0x08 => {
                let value = if field == 0 {
                    &mut self.converter_amount
                } else if field == 3 {
                    &mut self.converter_rate
                } else {
                    return false;
                };
                value.pop();
                true
            }
            0x26 | 0x28 if field == 1 || field == 2 => {
                self.converter_cycle(field, if code == 0x26 { -1 } else { 1 });
                true
            }
            _ => false,
        }
    }

    pub(in crate::ui::shell) fn converter_cycle(&mut self, field: usize, delta: i32) {
        let len = crate::engine::currency::CURRENCIES.len() as i32;
        if len == 0 {
            return;
        }
        let slot = if field == 1 {
            &mut self.converter_from
        } else if field == 2 {
            &mut self.converter_to
        } else {
            return;
        };
        *slot = ((*slot as i32 + delta).rem_euclid(len)) as usize;
        self.converter_focus = Some(field);
        self.converter_replace = true;
    }

    pub(in crate::ui::shell) fn converter_swap(&mut self) {
        let result = self.converter_result();
        std::mem::swap(&mut self.converter_from, &mut self.converter_to);
        if let Some(result) = result {
            self.converter_amount = format!("{:.2}", result.units()).replace('.', ",");
        }
        self.converter_focus = Some(0);
        self.converter_replace = true;
    }
}

/// Converte un importo scritto dall'utente. È separata dal guscio per poter
/// provare i due sensi senza aprire una finestra.
fn convert_amount(amount: &str, from: &str, to: &str, rate: &str, db: &Db) -> Option<Money> {
    let amount = crate::money::parse_amount(amount)?;
    let rate = crate::money::parse_decimal(rate).unwrap_or(1.0).max(0.0001);
    Some(
        db.convert_currency(amount, from, to, rate)
            .unwrap_or_else(|_| crate::engine::currency::convert(amount, from, to, rate)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn il_convertitore_converte_nei_due_sensi() {
        let db = Db::memory(false).unwrap();
        let eur = convert_amount("1.000.000", "ITL", "EUR", "1,08", &db).unwrap();
        assert_eq!(crate::money::format_money(eur, "EUR"), "516,46 €");
        let itl = convert_amount("516,46", "EUR", "ITL", "1,08", &db).unwrap();
        // Il risultato passa per il centesimo dell'euro: il ritorno a lire
        // può discostarsi di pochi centesimi, non di un importo arbitrario.
        assert!((itl.units() - 1_000_000.0).abs() < 10.0, "{itl:?}");
    }

    #[test]
    fn un_importo_non_valido_non_finge_un_risultato() {
        let db = Db::memory(false).unwrap();
        assert_eq!(convert_amount("", "EUR", "ITL", "1,08", &db), None);
        assert_eq!(convert_amount("abc", "EUR", "ITL", "1,08", &db), None);
    }

    #[test]
    fn i_campi_del_convertitore_accettano_la_tastiera_e_invertono_i_lati() {
        let mut shell = Shell::new(crate::ui::app::headless_app());
        shell.converter_focus = Some(0);
        shell.converter_replace = true;
        for ch in "250000".chars() {
            assert!(shell.converter_char(ch));
        }
        assert_eq!(shell.converter_amount, "250000");
        let (from, to) = (shell.converter_from, shell.converter_to);
        shell.converter_swap();
        assert_eq!((shell.converter_from, shell.converter_to), (to, from));
        assert_ne!(shell.converter_amount, "250000");
    }
}
