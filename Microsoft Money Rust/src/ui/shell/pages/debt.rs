//! debt — il piano aggregato di riduzione del debito.
//!
//! I debiti non sono una tabella nuova: sono i conti con saldo negativo
//! (prestiti, carte, scoperti) già presenti nell'archivio. Per i prestiti il
//! piano usa `loan_terms` e `loan_plan`; per gli altri usa la prima scadenza
//! collegata al conto, senza inventare tassi o rate. Il metodo «valanga»
//! ordina per tasso, «neve» per saldo: cambia l'ordine consigliato, non i dati.

use chrono::{Months, NaiveDate};

use super::super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DebtRow {
    pub account_id: i64,
    pub name: String,
    pub kind: String,
    pub balance: Money,
    pub rate_bp: i32,
    pub monthly: Money,
    pub payoff: Option<NaiveDate>,
    pub interest: Money,
    pub months: Option<u32>,
    pub from_terms: bool,
}

impl DebtRow {
    fn rate(&self) -> f64 {
        self.rate_bp as f64 / 100.0
    }
}

/// Costruisce una riga per ogni conto passivo non chiuso. La prima scadenza
/// negativa del conto è l'unica stima disponibile per carte e scoperti; senza
/// scadenza la rata resta zero invece di essere inventata.
pub(crate) fn rows(shell: &Shell) -> Vec<DebtRow> {
    let mut out = Vec::new();
    for summary in &shell.app.snapshot.accounts {
        let account = &summary.account;
        if account.closed
            || matches!(account.kind, AccountKind::Investment | AccountKind::Asset)
            || summary.balance.0 >= 0
        {
            continue;
        }
        let balance = summary.balance.abs();
        let terms = shell.app.db.loan_terms(account.id).ok().flatten();
        let plan = shell.app.db.loan_plan(account.id).unwrap_or_default();
        let paid = terms
            .as_ref()
            .map(|terms| terms.paid as usize)
            .unwrap_or(0)
            .min(plan.len());
        let future: Vec<&AmortRow> = plan.iter().skip(paid).collect();
        let mut monthly = future.first().map(|row| row.payment).unwrap_or(Money::ZERO);
        let mut payoff = future.last().map(|row| row.date);
        let interest = future
            .iter()
            .map(|row| row.interest)
            .fold(Money::ZERO, |a, b| a + b);
        if monthly.is_zero() {
            let first = shell
                .scheduled
                .iter()
                .filter(|item| item.account_id == account.id && item.amount.0 < 0)
                .min_by_key(|item| item.due_date)
                .map(|item| item.amount.abs());
            monthly = first.unwrap_or(Money::ZERO);
            payoff = None;
        }
        // Per un prestito con piano, i mesi sono le rate che restano davvero:
        // dividere il saldo per la rata ignorerebbe gli interessi e darebbe una
        // data incoerente con quella dell'ultima rata del piano.
        let months = if !future.is_empty() {
            Some(future.len() as u32)
        } else if monthly.0 > 0 {
            Some(((balance.0 + monthly.0 - 1) / monthly.0) as u32)
        } else {
            None
        };
        if payoff.is_none() && terms.is_some() && months.is_some() {
            payoff = terms.as_ref().and_then(|terms| {
                terms
                    .start
                    .checked_add_months(Months::new(months.unwrap_or(0)))
            });
        }
        out.push(DebtRow {
            account_id: account.id,
            name: account.name.clone(),
            kind: account.kind.label().to_string(),
            balance,
            rate_bp: terms
                .as_ref()
                .map(|terms| (terms.annual_rate * 100.0).round() as i32)
                .unwrap_or(0),
            monthly,
            payoff,
            interest,
            months,
            from_terms: terms.is_some(),
        });
    }
    out
}

pub(crate) fn sort_rows(rows: &mut [DebtRow], strategy: usize) {
    rows.sort_by(|a, b| {
        if strategy == 1 {
            a.balance
                .cmp(&b.balance)
                .then_with(|| b.rate_bp.cmp(&a.rate_bp))
        } else {
            b.rate_bp
                .cmp(&a.rate_bp)
                .then_with(|| b.balance.cmp(&a.balance))
        }
        .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
}

impl Shell {
    pub(super) fn paint_debt_plan(&mut self, hdc: Hdc, client: Rect) {
        let f = self.fonts;
        let c = Canvas::new(hdc, f);
        let right = client.right - 28;
        self.soft_card(
            hdc,
            Rect {
                left: 156,
                top: 76,
                right,
                bottom: 118,
            },
        );
        self.soft_card(
            hdc,
            Rect {
                left: 156,
                top: 128,
                right,
                bottom: 690,
            },
        );
        let mut rows = rows(self);
        sort_rows(&mut rows, self.debt_strategy);
        let total: Money = rows
            .iter()
            .map(|row| row.balance)
            .fold(Money::ZERO, |a, b| a + b);
        let monthly: Money = rows
            .iter()
            .map(|row| row.monthly)
            .fold(Money::ZERO, |a, b| a + b);
        let interest: Money = rows
            .iter()
            .map(|row| row.interest)
            .fold(Money::ZERO, |a, b| a + b);
        let all_known = rows.iter().all(|row| row.payoff.is_some());
        // Un conto corrente in scoperto non è un prestito senza condizioni:
        // la scheda di avviso riguarda solo i prestiti con condizioni note.
        let missing_terms = rows.iter().any(|row| row.from_terms && row.payoff.is_none());
        let payoff = rows.iter().filter_map(|row| row.payoff).max();

        // Linguette del metodo, come le linguette delle fatture.
        let strategies = ["Valanga (tasso)", "Neve (saldo)"];
        let mut left = 158;
        for (index, label) in strategies.iter().enumerate() {
            let width = measure(hdc, f, Style::Body, label) + 22;
            let rect = Rect {
                left,
                top: 84,
                right: left + width,
                bottom: 108,
            };
            if self.debt_strategy == index {
                self.primary_button(hdc, rect, label, Act::DebtStrategy(index));
            } else {
                self.secondary_button(hdc, rect, label, Act::DebtStrategy(index));
            }
            left += width + 4;
        }
        hline(hdc, 158, right, 106, HDR_EDGE);
        c.text(
            158,
            112,
            "Ordine consigliato per uscire prima dal debito più costoso.",
            Style::Small,
            MUTED,
        );

        let table_top = 132;
        self.table_head(
            hdc,
            158,
            right,
            table_top,
            &[
                ("Ordine", 164, false),
                ("Debito", 220, false),
                ("Tipo", 460, false),
                ("Saldo", 700, true),
                ("Tasso", 790, true),
                ("Rata", 900, true),
                ("Uscita", 1050, true),
                ("Interessi", 1180, true),
                ("Mesi", 1300, true),
            ],
        );

        let start = self.scroll.max(0) as usize / 18;
        let mut y = table_top + 20;
        let mut shown = 0;
        for (index, row) in rows.iter().enumerate().skip(start) {
            if y + 18 > client.bottom - 58 {
                break;
            }
            self.table_row(hdc, 158, right, y, shown % 2 == 1);
            c.text(164, y + 3, &(index + 1).to_string(), Style::Body, MUTED);
            c.text(
                220,
                y + 3,
                &ellipsis(&row.name, hdc, f, Style::Body, 220),
                Style::Body,
                INK,
            );
            c.text(
                460,
                y + 3,
                &ellipsis(&row.kind, hdc, f, Style::Body, 150),
                Style::Body,
                MUTED,
            );
            text_right(
                hdc,
                f,
                700,
                y + 3,
                &money(&self.app, row.balance),
                Style::Body,
                NEGATIVE,
            );
            if row.from_terms {
                text_right(
                    hdc,
                    f,
                    790,
                    y + 3,
                    &format!("{:.2}%", row.rate()).replace('.', ","),
                    Style::Body,
                    INK,
                );
            } else {
                text_right(hdc, f, 790, y + 3, "—", Style::Body, MUTED);
            }
            text_right(
                hdc,
                f,
                900,
                y + 3,
                &money(&self.app, row.monthly),
                Style::Body,
                INK,
            );
            text_right(
                hdc,
                f,
                1050,
                y + 3,
                &row.payoff
                    .map(date_it)
                    .unwrap_or_else(|| "da definire".into()),
                Style::Body,
                if row.payoff.is_some() { MUTED } else { WARNING },
            );
            text_right(
                hdc,
                f,
                1180,
                y + 3,
                &money(&self.app, row.interest),
                Style::Body,
                if row.interest.is_zero() {
                    MUTED
                } else {
                    NEGATIVE
                },
            );
            text_right(
                hdc,
                f,
                1300,
                y + 3,
                &row.months
                    .map(|months| months.to_string())
                    .unwrap_or_else(|| "—".into()),
                Style::Body,
                MUTED,
            );
            self.hits.add_labeled(
                158,
                y,
                right,
                y + 18,
                Act::DebtOpen(row.account_id),
                "Debito",
            );
            y += 18;
            shown += 1;
        }
        if shown == 0 {
            c.text(
                170,
                table_top + 34,
                "Nessun debito con saldo negativo. I prestiti e le carte compaiono qui.",
                Style::Body,
                MUTED,
            );
        }
        if shown > 0 && missing_terms {
            let top = (y + 28).min(client.bottom - 260);
            let bottom = top + 150;
            self.soft_card(
                hdc,
                Rect {
                    left: 178,
                    top,
                    right: right - 16,
                    bottom,
                },
            );
            c.text(200, top + 20, "Mancano le condizioni", Style::Heading, INK);
            c.text(
                200,
                top + 48,
                "Per stimare uscita e interessi servono tasso, rata e durata del prestito.",
                Style::Body,
                MUTED,
            );
            c.text(
                200,
                top + 68,
                "Apri il prestito, completa le condizioni e torna qui: il piano si aggiorna.",
                Style::Body,
                MUTED,
            );
            self.secondary_button(
                hdc,
                Rect {
                    left: 200,
                    top: top + 96,
                    right: 344,
                    bottom: top + 124,
                },
                "Apri prestiti",
                Act::Go(Page::Loans),
            );
        }

        let status = if rows.is_empty() {
            "Nessun debito da pianificare.".to_string()
        } else {
            let fine = if all_known {
                format!(
                    "Estinzione stimata {}",
                    payoff.map(date_it).unwrap_or_else(|| "da definire".into())
                )
            } else {
                "Data parziale: mancano condizioni o scadenze".to_string()
            };
            format!(
                "Debito totale {} · Rata mensile {} · Interessi residui {} · {fine}",
                money(&self.app, total),
                money(&self.app, monthly),
                money(&self.app, interest)
            )
        };
        c.text(
            158,
            client.bottom - 46,
            &ellipsis(&status, hdc, f, Style::Body, 900),
            Style::Body,
            GRAY,
        );

        let y_btn = client.bottom - 28;
        self.action_button(
            hdc,
            right - 300,
            y_btn,
            130,
            "Apri prestiti",
            Act::Go(Page::Loans),
        );
        self.action_button(hdc, right - 160, y_btn, 160, "Nuovo prestito", Act::LoanNew);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(name: &str, balance: i64, rate_bp: i32) -> DebtRow {
        DebtRow {
            account_id: 1,
            name: name.into(),
            kind: "Prestito".into(),
            balance: Money(balance),
            rate_bp,
            monthly: Money::ZERO,
            payoff: None,
            interest: Money::ZERO,
            months: None,
            from_terms: true,
        }
    }

    #[test]
    fn la_valanga_ordina_prima_il_tasso_piu_alto() {
        let mut rows = vec![row("Basso", 500_00, 200), row("Alto", 900_00, 1200)];
        sort_rows(&mut rows, 0);
        assert_eq!(rows[0].name, "Alto");
    }

    #[test]
    fn la_neve_ordina_prima_il_saldo_piu_piccolo() {
        let mut rows = vec![row("Grande", 900_00, 1200), row("Piccolo", 500_00, 200)];
        sort_rows(&mut rows, 1);
        assert_eq!(rows[0].name, "Piccolo");
    }

    #[test]
    fn senza_condizioni_il_tasso_resta_sconosciuto() {
        let mut row = row("Carta", 100_00, 0);
        row.from_terms = false;
        assert_eq!(row.rate(), 0.0);
    }
}
