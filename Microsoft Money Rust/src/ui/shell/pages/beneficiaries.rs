//! beneficiaries — la rubrica dei beneficiari vissuta sui dati dell'archivio.
//!
//! Non esiste una tabella «beneficiari» separata: Money conserva il nome
//! scritto sull'operazione e sulla scadenza. Questa facciata li raggruppa senza
//! distinguere maiuscole e minuscole, somma spese e incassi e conserva l'ultima
//! data vista. Il dettaglio apre il registro già filtrato sul nome scelto.

use std::collections::HashMap;

use chrono::NaiveDate;

use super::super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Beneficiary {
    pub name: String,
    pub count: usize,
    pub spent: Money,
    pub received: Money,
    pub last: Option<NaiveDate>,
    pub category: String,
    pub scheduled: usize,
}

impl Beneficiary {
    fn matches(&self, filter: usize) -> bool {
        match filter {
            1 => !self.spent.is_zero(),
            2 => !self.received.is_zero(),
            _ => true,
        }
    }
}

struct Acc {
    name: String,
    count: usize,
    spent: Money,
    received: Money,
    last: Option<NaiveDate>,
    categories: HashMap<String, usize>,
    scheduled: usize,
}

impl Acc {
    fn new(name: String) -> Self {
        Acc {
            name,
            count: 0,
            spent: Money::ZERO,
            received: Money::ZERO,
            last: None,
            categories: HashMap::new(),
            scheduled: 0,
        }
    }

    fn finish(self) -> Beneficiary {
        let category = self
            .categories
            .iter()
            .max_by(|a, b| a.1.cmp(b.1).then_with(|| b.0.cmp(a.0)))
            .map(|(name, _)| name.clone())
            .unwrap_or_default();
        Beneficiary {
            name: self.name,
            count: self.count,
            spent: self.spent,
            received: self.received,
            last: self.last,
            category,
            scheduled: self.scheduled,
        }
    }
}

/// Raggruppa per nome ignorando spazi e maiuscole. Il primo nome visto resta
/// quello mostrato, così l'archivio non cambia grafia a ogni ricalcolo.
pub(crate) fn build(transactions: &[TransactionView], scheduled: &[Scheduled]) -> Vec<Beneficiary> {
    let mut groups: HashMap<String, Acc> = HashMap::new();
    let mut order: Vec<String> = Vec::new();
    for view in transactions {
        let name = view.tx.payee.trim();
        if name.is_empty() {
            continue;
        }
        let key = name.to_lowercase();
        if !groups.contains_key(&key) {
            order.push(key.clone());
            groups.insert(key.clone(), Acc::new(name.to_string()));
        }
        let entry = groups.get_mut(&key).expect("gruppo inserito");
        entry.count += 1;
        if view.tx.amount.0 < 0 {
            entry.spent += view.tx.amount.abs();
        } else if view.tx.amount.0 > 0 {
            entry.received += view.tx.amount;
        }
        entry.last = entry.last.max(Some(view.tx.date));
        let category = view.category_name.trim();
        if !category.is_empty() {
            *entry.categories.entry(category.to_string()).or_default() += 1;
        }
    }
    for series in scheduled {
        let name = series.payee.trim();
        if name.is_empty() {
            continue;
        }
        let key = name.to_lowercase();
        if !groups.contains_key(&key) {
            order.push(key.clone());
            groups.insert(key.clone(), Acc::new(name.to_string()));
        }
        let entry = groups.get_mut(&key).expect("gruppo inserito");
        entry.scheduled += 1;
        entry.last = entry.last.max(Some(series.due_date));
    }
    let mut rows: Vec<Beneficiary> = order
        .into_iter()
        .filter_map(|key| groups.remove(&key).map(Acc::finish))
        .collect();
    rows.sort_by(|a, b| {
        b.spent
            .cmp(&a.spent)
            .then(b.received.cmp(&a.received))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    rows
}

impl Shell {
    pub(crate) fn reload_beneficiaries(&mut self) {
        let all = self
            .app
            .db
            .transactions(&TxFilter::default())
            .unwrap_or_default();
        self.beneficiaries = build(&all, &self.scheduled);
        if self.beneficiary_selected >= self.beneficiaries.len() {
            self.beneficiary_selected = 0;
        }
    }

    pub(crate) fn beneficiary_filtered_len(&self) -> usize {
        self.beneficiaries
            .iter()
            .filter(|row| row.matches(self.beneficiary_filter))
            .count()
    }

    pub(crate) fn selected_beneficiary(&self) -> Option<&Beneficiary> {
        self.beneficiaries
            .get(self.beneficiary_selected)
            .filter(|row| row.matches(self.beneficiary_filter))
            .or_else(|| {
                self.beneficiaries
                    .iter()
                    .find(|row| row.matches(self.beneficiary_filter))
            })
    }

    pub(super) fn paint_beneficiaries(&mut self, hdc: Hdc, client: Rect) {
        let f = self.fonts;
        let c = Canvas::new(hdc, f);
        let right = client.right - 20;
        let rows: Vec<(usize, Beneficiary)> = self
            .beneficiaries
            .iter()
            .enumerate()
            .filter(|(_, row)| row.matches(self.beneficiary_filter))
            .map(|(index, row)| (index, row.clone()))
            .collect();
        let total_spent: Money = rows
            .iter()
            .map(|(_, row)| row.spent)
            .fold(Money::ZERO, |a, b| a + b);
        let total_received: Money = rows
            .iter()
            .map(|(_, row)| row.received)
            .fold(Money::ZERO, |a, b| a + b);
        let scheduled_count: usize = rows.iter().map(|(_, row)| row.scheduled).sum();
        let selected = self.selected_beneficiary().map(|row| row.name.clone());

        // ---------------------------------------------------------- testata
        self.soft_card(
            hdc,
            Rect {
                left: 156,
                top: 76,
                right,
                bottom: 170,
            },
        );
        text(hdc, f, 176, 90, "BENEFICIARI", Style::Label, ACCENT_DARK);
        text(hdc, f, 176, 104, "Rubrica", Style::Heading, INK);
        text(
            hdc,
            f,
            176,
            136,
            &format!(
                "{} beneficiari · {} scadenze collegate",
                rows.len(),
                scheduled_count
            ),
            Style::Body,
            MUTED,
        );
        self.primary_button(
            hdc,
            Rect {
                left: right - 300,
                top: 96,
                right: right - 20,
                bottom: 124,
            },
            "Vedi operazioni",
            Act::BeneficiaryOpen,
        );
        self.secondary_button(
            hdc,
            Rect {
                left: right - 300,
                top: 130,
                right: right - 20,
                bottom: 158,
            },
            "Nuova scadenza",
            Act::BeneficiarySchedule,
        );

        // ------------------------------------------------------------- KPI
        let gap = 12;
        let card_width = (right - 156 - gap * 2) / 3;
        self.kpi(
            hdc,
            156,
            180,
            card_width,
            "SPESE",
            &money(&self.app, total_spent),
            "pagamenti verso i beneficiari",
            NEGATIVE,
        );
        self.kpi(
            hdc,
            156 + card_width + gap,
            180,
            card_width,
            "ENTRATE",
            &money(&self.app, total_received),
            "incassi dai beneficiari",
            POSITIVE,
        );
        self.kpi(
            hdc,
            156 + (card_width + gap) * 2,
            180,
            card_width,
            "SCADENZE COLLEGATE",
            &scheduled_count.to_string(),
            "voci ricorrenti in rubrica",
            INK,
        );

        // ---------------------------------------------------------- elenco
        let table_bottom = client.bottom - 14;
        self.soft_card(
            hdc,
            Rect {
                left: 156,
                top: 254,
                right,
                bottom: table_bottom,
            },
        );
        let filters = ["Tutti", "Spese", "Entrate"];
        let mut x = 176;
        for (index, label) in filters.iter().enumerate() {
            let width = measure(hdc, f, Style::Body, label) + 28;
            let rect = Rect {
                left: x,
                top: 270,
                right: x + width,
                bottom: 296,
            };
            if self.beneficiary_filter == index {
                c.round_rect(rect, 13, ACCENT, ACCENT);
                text_center(hdc, f, rect.left, rect.right, 276, label, Style::Bold, WHITE);
            } else {
                c.round_rect(rect, 13, SURFACE, BORDER);
                text_center(hdc, f, rect.left, rect.right, 276, label, Style::Body, INK_SOFT);
            }
            self.hits
                .add(rect.left, rect.top, rect.right, rect.bottom, Act::BeneficiaryFilter(index));
            x += width + 8;
        }
        text_right(
            hdc,
            f,
            right - 24,
            276,
            &format!("{} in elenco", rows.len()),
            Style::Small,
            MUTED,
        );

        let table_top = 312;
        self.table_head(
            hdc,
            164,
            right - 16,
            table_top,
            &[
                ("Beneficiario", 176, false),
                ("Categoria", 470, false),
                ("Movimenti", 740, true),
                ("Scadenze", 830, true),
                ("Ultimo", 980, true),
                ("Spese", 1150, true),
                ("Entrate", right - 24, true),
            ],
        );

        let start = self.scroll.max(0) as usize / 20;
        let mut y = table_top + 20;
        let rows_bottom = table_bottom - 28;
        let mut shown = 0;
        for (index, row) in rows.iter().skip(start) {
            if y + 20 > rows_bottom {
                break;
            }
            self.table_row(hdc, 164, right - 16, y, shown % 2 == 1);
            if selected.as_deref() == Some(row.name.as_str()) {
                fill(
                    hdc,
                    Rect {
                        left: 164,
                        top: y,
                        right: right - 16,
                        bottom: y + 20,
                    },
                    ACCENT_SOFT,
                );
                fill(
                    hdc,
                    Rect {
                        left: 160,
                        top: y,
                        right: 163,
                        bottom: y + 20,
                    },
                    ACCENT,
                );
            }
            text(
                hdc,
                f,
                176,
                y + 3,
                &ellipsis(&row.name, hdc, f, Style::Body, 260),
                Style::Body,
                INK,
            );
            let category = if row.category.is_empty() {
                "—".to_string()
            } else {
                ellipsis(&row.category, hdc, f, Style::Body, 220)
            };
            text(hdc, f, 470, y + 3, &category, Style::Body, MUTED);
            text_right(
                hdc,
                f,
                740,
                y + 3,
                &row.count.to_string(),
                Style::Body,
                MUTED,
            );
            text_right(
                hdc,
                f,
                830,
                y + 3,
                &row.scheduled.to_string(),
                Style::Body,
                MUTED,
            );
            text_right(
                hdc,
                f,
                980,
                y + 3,
                &row.last.map(date_it).unwrap_or_else(|| "—".into()),
                Style::Body,
                MUTED,
            );
            text_right(
                hdc,
                f,
                1150,
                y + 3,
                &money(&self.app, row.spent),
                Style::Body,
                if row.spent.is_zero() { MUTED } else { NEGATIVE },
            );
            text_right(
                hdc,
                f,
                right - 24,
                y + 3,
                &money(&self.app, row.received),
                Style::Body,
                if row.received.is_zero() {
                    MUTED
                } else {
                    POSITIVE
                },
            );
            self.hits.add_labeled(
                164,
                y,
                right - 16,
                y + 20,
                Act::BeneficiarySelect(*index),
                "Beneficiario",
            );
            y += 20;
            shown += 1;
        }
        if shown == 0 {
            text(
                hdc,
                f,
                176,
                table_top + 40,
                "Nessun beneficiario: registra un'operazione o una scadenza.",
                Style::Body,
                MUTED,
            );
            text(
                hdc,
                f,
                176,
                table_top + 58,
                "La rubrica si costruisce dai nomi scritti sui movimenti.",
                Style::Small,
                GRAY,
            );
        }

        let summary = if self.status.is_empty() {
            format!(
                "{} beneficiari · Spese {} · Entrate {} · {} scadenze collegate",
                rows.len(),
                money(&self.app, total_spent),
                money(&self.app, total_received),
                scheduled_count
            )
        } else {
            self.status.clone()
        };
        text(
            hdc,
            f,
            176,
            table_bottom - 20,
            &ellipsis(&summary, hdc, f, Style::Small, 1100),
            Style::Small,
            MUTED,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Scheduled, Transaction, TransactionView};

    fn day(value: &str) -> NaiveDate {
        NaiveDate::parse_from_str(value, "%Y-%m-%d").unwrap()
    }

    fn view(payee: &str, amount: i64, date: &str, category: &str) -> TransactionView {
        TransactionView {
            tx: Transaction {
                id: 1,
                account_id: 1,
                date: day(date),
                amount: Money(amount),
                payee: payee.into(),
                category_id: None,
                memo: String::new(),
                number: String::new(),
                cleared: false,
                transfer_account_id: None,
                security_id: None,
                shares: 0.0,
                vat: None,
                vat_user: None,
            },
            account_name: "Conto".into(),
            category_name: category.into(),
            transfer_name: String::new(),
            running_balance: Money::ZERO,
            splits: Vec::new(),
        }
    }

    fn scheduled(payee: &str, due: &str) -> Scheduled {
        Scheduled {
            id: 1,
            account_id: 1,
            due_date: day(due),
            amount: Money(-100),
            payee: payee.into(),
            category_id: None,
            recurrence: "monthly".into(),
            every: 1,
            anchor_day: 0,
            remaining: None,
            auto: false,
            notice: 0,
            memo: String::new(),
            splits: Vec::new(),
        }
    }

    #[test]
    fn raggruppa_i_nomi_senza_distinguere_maiuscole() {
        let rows = build(
            &[
                view("Affitto", -100_00, "2026-01-01", "Casa"),
                view("affitto", -50_00, "2026-02-01", "Casa"),
                view("Stipendio", 200_00, "2026-02-02", "Reddito"),
            ],
            &[],
        );
        assert_eq!(rows.len(), 2);
        let affitto = rows.iter().find(|row| row.name == "Affitto").unwrap();
        assert_eq!(affitto.count, 2);
        assert_eq!(affitto.spent, Money(150_00));
        assert_eq!(affitto.last, Some(day("2026-02-01")));
    }

    #[test]
    fn le_scadenze_senza_movimenti_entrano_nel_riepilogo() {
        let rows = build(&[], &[scheduled("Bolletta", "2026-03-01")]);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].scheduled, 1);
        assert_eq!(rows[0].count, 0);
    }

    #[test]
    fn il_filtro_distingue_spese_e_entrate() {
        let rows = build(
            &[
                view("Fornitore", -10_00, "2026-01-01", "Casa"),
                view("Cliente", 20_00, "2026-01-02", "Reddito"),
            ],
            &[],
        );
        assert_eq!(rows.iter().filter(|row| row.matches(1)).count(), 1);
        assert_eq!(rows.iter().filter(|row| row.matches(2)).count(), 1);
        assert_eq!(rows.iter().filter(|row| row.matches(0)).count(), 2);
    }
}
