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
        // Una sola superficie larga come l'elenco Money: la pagina originale
        // non ha una seconda colonna di riepilogo.
        let card_right = (self.client.right - 176).max(760);
        let amount_right = card_right - 74;
        let rule_right = card_right - 68;
        self.soft_card(
            hdc,
            Rect {
                left: 150,
                top: 76,
                right: card_right,
                bottom: 701,
            },
        );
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
        // a 73, filo a +17, primo conto a +23, passo 21, subtotale a +22
        // dall'ultimo conto, intestazione dopo +15. La pagina è più larga
        // dell'originale, quindi gli importi non vanno più a capo.
        const HEADER_TOP: i32 = 146;
        const ROW_PITCH: i32 = 21;
        const SUBTOTAL_GAP: i32 = 22;
        let listed = self.app.db.listed_accounts().unwrap_or_default();
        text(hdc, f, 174, 94, "Tutti i conti", Style::Heading, INK);
        text(
            hdc,
            f,
            174,
            116,
            &format!("{} conti · saldi aggiornati dal registro", listed.len()),
            Style::Small,
            MUTED,
        );
        self.primary_button(
            hdc,
            Rect {
                left: card_right - 166,
                top: 92,
                right: card_right - 24,
                bottom: 120,
            },
            "Nuovo conto",
            Act::AccountNew,
        );
        hline(hdc, 166, rule_right, 134, BORDER);
        let mut y = HEADER_TOP;
        let mut total = Money::ZERO;
        let mut last_label = "";
        // I conti di cassa collegati (`hacctRel`) non sono righe dell'elenco
        // e i conti investimenti non entrano nei totali: le righe e i saldi
        // vengono da `Db::listed_accounts` / `Db::listed_balance`, la regola
        // unica che legge anche il rendiconto Patrimonio.
        for (group_index, (label, kind)) in groups.into_iter().enumerate() {
            let mut accounts: Vec<Account> =
                listed.iter().filter(|a| a.kind == kind).cloned().collect();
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
                hline(hdc, 166, rule_right, y + 17, HDR_EDGE);
                // La casella del gruppo chiude e riapre i conti, come
                // l'albero dell'originale.
                self.hits
                    .add(158, y, 170, y + 15, Act::AccountGroup(group_index));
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
                let listed_balance = self.app.db.listed_balance(account).unwrap_or(None);
                // I conti investimento non hanno un saldo di cassa nell'elenco
                // dell'originale: uno zero esplicito è più leggibile di una
                // cella vuota, senza cambiarne il subtotale (che resta 0,00).
                let shown_balance = if listed_balance.is_none()
                    && account.kind == AccountKind::Investment
                {
                    Some(Money::ZERO)
                } else {
                    listed_balance
                };
                if let Some(value) = shown_balance {
                    subtotal += value;
                }
                let name =
                    ellipsis(&account.name, hdc, f, Style::Body, (amount_right - 172 - 190).max(220));
                text(hdc, f, 172, y, &name, Style::Body, INK);
                if let Some(value) = shown_balance {
                    let shown = money(&self.app, value);
                    let color = if value.0 < 0 { RED } else { INK };
                    text_right(hdc, f, amount_right + 1, y, &shown, Style::Body, color);
                }
                // L'originale separa ogni conto dal successivo con un filo
                // chiarissimo (240,238,236); sotto l'ultimo del gruppo il filo
                // è più caldo, (243,239,227).
                let rule = if index == last_index {
                    0x00E3_EFF3
                } else {
                    0x00EC_EEF0
                };
                hline(hdc, 166, rule_right, y + 15, rule);
                let id = account.id;
                self.hits
                    .add(160, y - 3, rule_right, y + 12, Act::OpenAccount(id));
                y += ROW_PITCH;
            }
            let sub_y = last_row + SUBTOTAL_GAP;
            text_right(
                hdc,
                f,
                amount_right + 1,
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
        hline(hdc, 166, rule_right, rule_y, GRAY);
        let total_y = rule_y + 9;
        text_right(
            hdc,
            f,
            amount_right + 1,
            total_y,
            &format!("Saldo conti totale: {}", money(&self.app, total)),
            Style::Bold,
            GRAY,
        );
        let inst_y = total_y + 27;
        text(
            hdc,
            f,
            173,
            inst_y,
            "Istituti finanziari",
            Style::Body,
            0x0050_5050,
        );
        hline(hdc, 174, rule_right, inst_y + 15, HDR_EDGE);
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
