//! tools — una pagina del guscio, con le sue misure e i suoi hit.

use super::super::*;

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
        fill(hdc, Rect { left: 676, top: 120, right: 806, bottom: 140 }, WHITE);
        hline(hdc, 676, 806, 120, HDR_EDGE);
        hline(hdc, 676, 806, 139, HDR_EDGE);
        text(hdc, f, 680, 124, "1.000.000", Style::Body, INK);
        self.hits.add(676, 120, 806, 140, Act::Calculator);
        fill(hdc, Rect { left: 818, top: 120, right: 878, bottom: 140 }, WHITE);
        hline(hdc, 818, 878, 120, HDR_EDGE);
        hline(hdc, 818, 878, 139, HDR_EDGE);
        text(hdc, f, 822, 124, "ITL", Style::Body, INK);
        self.hits.add(818, 120, 878, 140, Act::Calculator);
        text(hdc, f, 890, 124, "→", Style::Body, INK);
        fill(hdc, Rect { left: 912, top: 120, right: 972, bottom: 140 }, WHITE);
        hline(hdc, 912, 972, 120, HDR_EDGE);
        hline(hdc, 912, 972, 139, HDR_EDGE);
        text(hdc, f, 916, 124, "EUR", Style::Body, INK);
        self.hits.add(912, 120, 972, 140, Act::Calculator);
        text(hdc, f, 676, 152, "Tasso valore non euro (per 1 EUR)", Style::Small, MUTED);
        fill(hdc, Rect { left: 676, top: 166, right: 806, bottom: 186 }, WHITE);
        hline(hdc, 676, 806, 166, HDR_EDGE);
        hline(hdc, 676, 806, 185, HDR_EDGE);
        text(hdc, f, 680, 170, "1,08", Style::Body, INK);
        self.hits.add(676, 166, 806, 186, Act::Calculator);
        text(hdc, f, 676, 200, "L. 1.000.000 = € 516,46", Style::Body, INK);
        text(hdc, f, 676, 216, "Cambio irrevocabile: 1 EUR = 1936,27 ITL", Style::Small, MUTED);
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
}
