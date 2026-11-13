//! accounts — una pagina del guscio, con le sue misure e i suoi hit.

use super::super::*;

impl Shell {
    // ------------------------------------------------------ Elenco dei conti

    /// Ordinamento puro dell'elenco conti. È separato dal disegno perché la
    /// scelta della barra laterale possa essere verificata senza GDI.
    pub(crate) fn sorted_accounts(&self, mut accounts: Vec<Account>) -> Vec<Account> {
        match self.account_sort {
            1 => accounts.sort_by_key(|a| {
                std::cmp::Reverse(
                    self.app
                        .db
                        .listed_balance(a)
                        .ok()
                        .flatten()
                        .unwrap_or(Money::ZERO)
                        .units()
                        .abs() as i64,
                )
            }),
            2 => accounts.sort_by(|a, b| {
                a.institution
                    .to_lowercase()
                    .cmp(&b.institution.to_lowercase())
                    .then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            }),
            _ => accounts.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase())),
        }
        accounts
    }

    pub(super) fn paint_accounts(&mut self, hdc: Hdc) {
        let f = self.fonts;
        let groups: [(&str, AccountKind); 7] = [
            ("Conti bancari", AccountKind::Bank),
            ("Contanti", AccountKind::Cash),
            ("Carte di credito", AccountKind::CreditCard),
            ("Conti investimenti", AccountKind::Investment),
            ("Prestiti", AccountKind::Loan),
            ("Conti attività", AccountKind::Asset),
            // Anche il registro fatture sta sotto «Conti attività».
            ("Conti attività", AccountKind::Invoice),
        ];
        // Misure lette su screenshots/orig/conti.png (ink del testo): intestazione
        // a 73, filo a +17, primo conto a +23, passo 21, valuta a capo +13,
        // subtotale a +22 dall'ultimo conto, intestazione dopo +15. La colonna
        // degli importi finisce a 600 e i fili a 606; quando l'importo supera
        // 90 px la valuta va a capo, come nell'originale.
        const HEADER_TOP: i32 = 73;
        const ROW_PITCH: i32 = 21;
        const WRAP_EXTRA: i32 = 13;
        const SUBTOTAL_GAP: i32 = 22;
        const AMOUNT_RIGHT: i32 = 600;
        const RULE_RIGHT: i32 = 606;
        // La valuta va a capo solo quando l'importo intero non sta nella
        // colonna: «295.000.000,00 Lit» (92 px) resta su una riga,
        // «1.200.100.000,00 Lit» (102 px) no, come nella cattura.
        const WRAP_WIDTH: i32 = 96;
        let mut y = HEADER_TOP;
        let mut total = Money::ZERO;
        let mut last_label = "";
        // I conti di cassa collegati (`hacctRel`) non sono righe dell'elenco
        // e i conti investimenti non entrano nei totali: le righe e i saldi
        // vengono da `Db::listed_accounts` / `Db::listed_balance`, la regola
        // unica che legge anche il rendiconto Patrimonio.
        let listed = self.app.db.listed_accounts().unwrap_or_default();
        for (group_index, (label, kind)) in groups.into_iter().enumerate() {
            let mut accounts: Vec<Account> = listed
                .iter()
                .filter(|a| a.kind == kind)
                .cloned()
                .collect();
            if accounts.is_empty() {
                continue;
            }

            // L'originale elenca i conti nel gruppo secondo la scelta della
            // barra laterale: nome, saldo o istituto. Il nome resta il default.
            accounts = self.sorted_accounts(accounts);
            if label != last_label {
                blit_masked(hdc, 158, y, GROUP_ICON_SIZE, GROUP_ICON);
                // L'intestazione di gruppo è verde (49,107,64) e il suo
                // inchiostro cade 2 px sotto quello del filo, come nella cattura.
                text(hdc, f, 173, y + 2, label, Style::Bold, HEAD_GREEN);
                // Il filo d'intestazione è più scuro del grigio delle righe:
                // (195,191,179) sulla cattura.
                hline(hdc, 166, RULE_RIGHT, y + 17, HDR_EDGE);
                // La casella del gruppo chiude e riapre i conti, come
                // l'albero dell'originale.
                self.hits.add(158, y, 170, y + 15, Act::AccountGroup(group_index));
                y += 23;
                last_label = label;
            }
            if self.collapsed_accounts.contains(&group_index) {
                continue;
            }
            let mut subtotal = Money::ZERO;
            let mut last_row = y;
            let last_index = accounts.len().saturating_sub(1);
            for (index, account) in accounts.iter().enumerate() {
                last_row = y;
                // L'originale elenca il conto investimenti senza importo e il
                // suo subtotale è 0,00: la liquidità delle vendite non entra
                // nel totale dell'elenco (cattura conti.png: 1.001,30). La
                // regola è una sola, in `Db::listed_balance`.
                let shown_balance = self.app.db.listed_balance(account).unwrap_or(None);
                if let Some(value) = shown_balance {
                    subtotal += value;
                }
                let name = ellipsis(&account.name, hdc, f, Style::Body, 200);
                text(hdc, f, 172, y, &name, Style::Body, INK);
                let mut advance = ROW_PITCH;
                if let Some(value) = shown_balance {
                    let shown = money(&self.app, value);
                    let color = if value.0 < 0 { RED } else { INK };
                    let (number, unit) = split_amount(&shown, &self.app.settings_currency);
                    if !unit.is_empty() && measure(hdc, f, Style::Body, &shown) > WRAP_WIDTH {
                        text_right(hdc, f, AMOUNT_RIGHT + 1, y, &number, Style::Body, color);
                        text_right(hdc, f, AMOUNT_RIGHT + 1, y + WRAP_EXTRA, &unit, Style::Body, color);
                        advance += WRAP_EXTRA;
                    } else {
                        text_right(hdc, f, AMOUNT_RIGHT + 1, y, &shown, Style::Body, color);
                    }
                }
                // L'originale separa ogni conto dal successivo con un filo
                // chiarissimo (240,238,236); sotto l'ultimo del gruppo il filo
                // è più caldo, (243,239,227).
                let rule = if index == last_index { 0x00E3_EFF3 } else { 0x00EC_EEF0 };
                hline(hdc, 166, RULE_RIGHT, y + 15, rule);
                let id = account.id;
                self.hits.add(160, y - 3, RULE_RIGHT, y + 12, Act::OpenAccount(id));
                y += advance;
            }
            let sub_y = last_row + SUBTOTAL_GAP;
            text_right(
                hdc,
                f,
                AMOUNT_RIGHT + 1,
                sub_y,
                &format!("Subtotale: {}", money(&self.app, subtotal)),
                Style::Body,
                INK,
            );
            total += subtotal;
            y = sub_y + 15;
        }

        // Filo scuro (42,42,42) e totale, come nella cattura: filo a +33
        // dall'ultimo subtotale, totale a +9 dal filo.
        let rule_y = y + 19;
        hline(hdc, 166, RULE_RIGHT, rule_y, GRAY);
        let total_y = rule_y + 9;
        text_right(
            hdc,
            f,
            AMOUNT_RIGHT + 1,
            total_y,
            &format!("Saldo conti totale: {}", money(&self.app, total)),
            Style::Bold,
            GRAY,
        );
        let inst_y = total_y + 27;
        text(hdc, f, 173, inst_y, "Istituti finanziari", Style::Body, 0x0050_5050);
        hline(hdc, 174, RULE_RIGHT, inst_y + 15, HDR_EDGE);
        text(
            hdc,
            f,
            172,
            inst_y + 21,
            "Selezionare una banca o una società di intermediazione per visualizzare le informazioni",
            Style::Body,
            0x0019_1919,
        );
        text(
            hdc,
            f,
            172,
            inst_y + 34,
            "contatto o modificare le impostazioni dei Servizi in linea.",
            Style::Body,
            0x0019_1919,
        );
        let mut inst_row = inst_y + 59;
        let mut institutions: Vec<String> = self
            .app
            .accounts
            .iter()
            .map(|a| a.institution.clone())
            .filter(|name| !name.is_empty())
            .collect();
        institutions.sort();
        institutions.dedup();
        for name in &institutions {
            let width = measure(hdc, f, Style::Body, name).max(120);
            // Il nome dell'istituto è un collegamento all'area Servizi in
            // linea: quella funzione non esiste più, ma il controllo risponde
            // con il messaggio classico invece di lasciare un clic muto.
            self.hits.add_labeled(
                172,
                inst_row,
                172 + width,
                inst_row + 15,
                Act::OnlineMissing("Servizi in linea dell'istituto"),
                "Istituto finanziario",
            );
            text(hdc, f, 172, inst_row + 1, name, Style::Body, INK);
            inst_row += 15;
        }
    }
}


