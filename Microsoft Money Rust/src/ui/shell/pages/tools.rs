//! tools — una pagina del guscio, con le sue misure e i suoi hit.

use super::super::*;
use crate::storage::Db;

impl Shell {
    // -------------------------------------------------------------- Strumenti

    pub(super) fn paint_tools(&mut self, hdc: Hdc, client: Rect) {
        let f = self.fonts;
        let right = client.right - 20;
        let bottom = client.bottom - 14;
        let left = Rect {
            left: 156,
            top: 76,
            right: 640,
            bottom,
        };
        self.soft_card(hdc, left);
        text(hdc, f, 176, 90, "FILE DI MONEY", Style::Label, ACCENT_DARK);
        text(hdc, f, 176, 104, "Archivio e dati", Style::Heading, INK);
        text(
            hdc,
            f,
            176,
            132,
            "Apri un archivio .mny originale (MSISAM/Jet 4) senza installare",
            Style::Small,
            MUTED,
        );
        text(
            hdc,
            f,
            176,
            146,
            "Jet, MDAC o componenti Microsoft.",
            Style::Small,
            MUTED,
        );
        let actions: [(&str, i32, Act); 7] = [
            ("Apri file .mny…", 168, Act::OpenArchive),
            ("Importa operazioni QIF…", 200, Act::ImportQif),
            ("Esporta operazioni QIF…", 232, Act::ExportQif),
            ("Esporta operazioni CSV…", 264, Act::ExportCsv),
            ("Backup archivio…", 296, Act::Backup),
            ("Ripristina backup…", 328, Act::RestoreBackup),
            ("Ripristina dati originali…", 360, Act::ResetSeed),
        ];
        for (label, y, act) in actions {
            self.secondary_button(
                hdc,
                Rect {
                    left: 176,
                    top: y,
                    right: 596,
                    bottom: y + 26,
                },
                label,
                act,
            );
        }
        text(hdc, f, 176, 418, "ARCHIVIO CORRENTE", Style::Label, MUTED);
        let path = self.app.db_path.display().to_string();
        // Il percorso è un'informazione operativa: va letto per intero, non
        // troncato con un'ellissi che nasconde proprio la cartella dell'archivio.
        for (index, line) in wrap_lines(hdc, f, &path, 420, 2).iter().enumerate() {
            text(
                hdc,
                f,
                176,
                436 + index as i32 * 16,
                line,
                Style::Small,
                INK,
            );
        }
        text(
            hdc,
            f,
            176,
            476,
            &format!(
                "{} conti · {} operazioni · {} categorie · {} titoli",
                self.app.accounts.len(),
                self.app.snapshot.tx_count,
                self.app.snapshot.category_count,
                self.app.snapshot.security_count
            ),
            Style::Small,
            MUTED,
        );

        let right_card = Rect {
            left: 660,
            top: 76,
            right,
            bottom,
        };
        self.soft_card(hdc, right_card);
        text(hdc, f, 680, 90, "STRUMENTI", Style::Label, ACCENT_DARK);
        text(hdc, f, 680, 104, "Convertitore valute", Style::Heading, INK);
        text(
            hdc,
            f,
            680,
            132,
            "Importo, valute e tasso di cambio.",
            Style::Small,
            MUTED,
        );

        // I campi sono veri: il bordo d'accento segue il fuoco e il testo viene
        // dallo stato del guscio, non da una costante dipinta.
        let amount_focus = self.converter_focus == Some(0);
        let amount_shown = self.converter_amount.clone();
        self.converter_field(hdc, 680, 158, 150, &amount_shown, amount_focus);
        self.hits.add(680, 158, 830, 186, Act::ConverterFocus(0));

        let from = crate::engine::currency::code_at(self.converter_from);
        let to = crate::engine::currency::code_at(self.converter_to);
        self.converter_choice(hdc, 842, 158, 84, from, self.converter_focus == Some(1), 1);
        text(hdc, f, 934, 164, "→", Style::Body, MUTED);
        self.converter_choice(hdc, 956, 158, 84, to, self.converter_focus == Some(2), 2);
        self.secondary_button(
            hdc,
            Rect {
                left: 1052,
                top: 158,
                right: 1132,
                bottom: 186,
            },
            "Inverti",
            Act::ConverterSwap,
        );

        text(
            hdc,
            f,
            680,
            198,
            "Tasso valore non euro (per 1 EUR)",
            Style::Small,
            MUTED,
        );
        let rate_focus = self.converter_focus == Some(3);
        let rate_shown = self.converter_rate.clone();
        self.converter_field(hdc, 680, 214, 150, &rate_shown, rate_focus);
        self.hits.add(680, 214, 830, 242, Act::ConverterFocus(3));
        text(hdc, f, 680, 252, "RISULTATO", Style::Label, MUTED);
        match self.converter_result() {
            Some(result) => {
                text(
                    hdc,
                    f,
                    680,
                    268,
                    &ellipsis(
                        &format!(
                            "{} = {}",
                            crate::money::format_money(
                                crate::money::parse_amount(&self.converter_amount)
                                    .unwrap_or(Money::ZERO),
                                from
                            ),
                            crate::money::format_money(result, to)
                        ),
                        hdc,
                        f,
                        Style::Heading,
                        right - 720,
                    ),
                    Style::Heading,
                    ACCENT_DARK,
                );
            }
            None => text(hdc, f, 680, 268, "Valore non valido", Style::Heading, RED),
        }
        if let Some(note) = crate::engine::currency::rate_note(
            from,
            self.app.db.historical_rate(from).ok().flatten(),
        ) {
            text(
                hdc,
                f,
                680,
                296,
                &ellipsis(&note, hdc, f, Style::Small, right - 720),
                Style::Small,
                MUTED,
            );
        }
        hline(hdc, 680, right - 24, 318, GRID);
        text(hdc, f, 680, 332, "IMPOSTAZIONI", Style::Label, MUTED);
        text(hdc, f, 680, 352, "Valuta di visualizzazione", Style::Body, INK);
        let currency = self.app.settings_currency.clone();
        let width = measure(hdc, f, Style::Body, &currency) + 48;
        self.secondary_button(
            hdc,
            Rect {
                left: 900,
                top: 346,
                right: 900 + width.max(84),
                bottom: 372,
            },
            &currency,
            Act::Currency,
        );
        let settings: [(&str, i32, i32, Act); 4] = [
            ("Informazioni su Money…", 680, 388, Act::About),
            ("Trova e sostituisci…", 920, 388, Act::Find),
            ("Calcolatrice…", 680, 424, Act::Calculator),
            ("Opzioni…", 920, 424, Act::Options),
        ];
        for (label, x, y, act) in settings {
            self.secondary_button(
                hdc,
                Rect {
                    left: x,
                    top: y,
                    right: x + 220,
                    bottom: y + 26,
                },
                label,
                act,
            );
        }
        hline(hdc, 680, right - 24, 470, GRID);
        text(hdc, f, 680, 484, "GUIDA", Style::Label, MUTED);
        text(
            hdc,
            f,
            680,
            502,
            "Preparare Cifra in pochi passi: dati, budget e prime operazioni.",
            Style::Small,
            MUTED,
        );
        self.secondary_button(
            hdc,
            Rect {
                left: 680,
                top: 522,
                right: 900,
                bottom: 548,
            },
            "Configurazione guidata",
            Act::GuidedSetup,
        );
        if !self.status.is_empty() {
            text(
                hdc,
                f,
                680,
                bottom - 24,
                &ellipsis(&self.status, hdc, f, Style::Small, right - 720),
                Style::Small,
                MUTED,
            );
        }
    }

    fn converter_field(
        &mut self,
        hdc: Hdc,
        left: i32,
        top: i32,
        width: i32,
        value: &str,
        focus: bool,
    ) {
        let f = self.fonts;
        let c = Canvas::new(hdc, f);
        let rect = Rect {
            left,
            top,
            right: left + width,
            bottom: top + 28,
        };
        c.round_rect(
            rect,
            6,
            SURFACE,
            if focus { ACCENT } else { BORDER },
        );
        text(hdc, f, left + 9, top + 7, value, Style::Body, INK);
        if focus {
            let caret = left + 9 + measure(hdc, f, Style::Body, value).min(width - 22);
            fill(
                hdc,
                Rect {
                    left: caret,
                    top: top + 7,
                    right: caret + 1,
                    bottom: top + 21,
                },
                ACCENT,
            );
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
        let c = Canvas::new(hdc, f);
        let right = left + width;
        c.round_rect(
            Rect {
                left,
                top,
                right,
                bottom: top + 28,
            },
            6,
            SURFACE,
            if focus { ACCENT } else { BORDER },
        );
        text(hdc, f, left + 9, top + 8, "◀", Style::Small, MUTED);
        text(hdc, f, left + 22, top + 7, code, Style::Body, INK);
        text(hdc, f, right - 13, top + 8, "▶", Style::Small, MUTED);
        self.hits.add(
            left,
            top,
            left + 18,
            top + 28,
            Act::ConverterCycle(field, -1),
        );
        self.hits.add(
            left + 18,
            top,
            right - 18,
            top + 28,
            Act::ConverterFocus(field),
        );
        self.hits.add(
            right - 18,
            top,
            right,
            top + 28,
            Act::ConverterCycle(field, 1),
        );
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
