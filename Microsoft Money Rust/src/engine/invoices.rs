//! engine/invoices.rs — totali di fattura, registro IVA e liquidazione mensile.
//!
//! Tutti gli importi sono in centesimi interi: ogni riga viene arrotondata al
//! centesimo e poi sommata, come nella stampa delle fatture italiane.

use chrono::{Datelike, NaiveDate};

use crate::model::{Invoice, InvoiceKind, InvoiceLine, InvoiceTotals};
use crate::money::Money;

/// Totali: imponibile = somma degli imponibili di riga arrotondati al centesimo,
/// IVA = somma delle IVA di riga arrotondate, totale = imponibile + IVA.
pub fn totals(lines: &[InvoiceLine]) -> InvoiceTotals {
    let mut taxable = Money::ZERO;
    let mut vat = Money::ZERO;
    for line in lines {
        taxable += line.taxable();
        vat += line.vat();
    }
    InvoiceTotals { taxable, vat, total: taxable + vat }
}

/// Totali con il segno contabile: le note di credito stornano, quindi
/// imponibile, IVA e totale diventano negativi. Le righe restano positive,
/// come sul documento stampato.
pub fn signed_totals(invoice: &Invoice) -> InvoiceTotals {
    let t = totals(&invoice.lines);
    if invoice.kind.is_credit() {
        InvoiceTotals {
            taxable: -t.taxable,
            vat: -t.vat,
            total: -t.total,
        }
    } else {
        t
    }
}

/// Righe raggruppate per aliquota: (aliquota, imponibile, iva), aliquote crescenti.
pub fn vat_breakdown(lines: &[InvoiceLine]) -> Vec<(f64, Money, Money)> {
    // Il raggruppamento usa l'aliquota fissata a 1e-6 come chiave intera: due
    // aliquote che differiscono per un bit di `f64` (22 e 22,000000000000004)
    // finirebbero in due righe del registro IVA con lo stesso 22% stampato.
    let mut groups: Vec<(i64, f64, Money, Money)> = Vec::new();
    for line in lines {
        let key = crate::arith::scale_decimal(line.vat_rate, 6) as i64;
        match groups.iter_mut().find(|(k, ..)| *k == key) {
            Some((_, _, taxable, vat)) => {
                *taxable += line.taxable();
                *vat += line.vat();
            }
            None => groups.push((key, line.vat_rate, line.taxable(), line.vat())),
        }
    }
    groups.sort_by_key(|(k, ..)| *k);
    groups.into_iter().map(|(_, rate, taxable, vat)| (rate, taxable, vat)).collect()
}

/// Una riga del riepilogo IVA: aliquota, registro (vendite o acquisti),
/// imponibile e IVA. Le note di credito stornano imponibile e IVA.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VatRow {
    pub rate: f64,
    pub sales: bool,
    pub taxable: Money,
    pub vat: Money,
}

/// Righe del registro IVA del periodo, una per aliquota e registro, con il
/// segno delle note di credito. Aliquote crescenti, vendite prima degli
/// acquisti a parità di aliquota.
pub fn vat_rows(invoices: &[Invoice], from: NaiveDate, to: NaiveDate) -> Vec<VatRow> {
    let mut rows: Vec<VatRow> = Vec::new();
    for invoice in invoices.iter().filter(|i| i.date >= from && i.date <= to) {
        let sign = if invoice.kind.is_credit() { -1 } else { 1 };
        let sales = invoice.kind.is_sale();
        for line in &invoice.lines {
            let taxable = Money::from_cents(line.taxable().cents() * sign);
            let vat = Money::from_cents(line.vat().cents() * sign);
            match rows
                .iter_mut()
                .find(|r| (r.rate - line.vat_rate).abs() < 1e-9 && r.sales == sales)
            {
                Some(row) => {
                    row.taxable += taxable;
                    row.vat += vat;
                }
                None => rows.push(VatRow { rate: line.vat_rate, sales, taxable, vat }),
            }
        }
    }
    rows.sort_by(|a, b| {
        a.rate
            .partial_cmp(&b.rate)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(b.sales.cmp(&a.sales))
    });
    rows
}

/// IVA del periodo raggruppata per soggetto: imponibile e IVA di cliente o
/// fornitore, con il segno delle note di credito. I soggetti senza id restano
/// in testa, quelli noti in ordine di id.
pub fn vat_by_party(
    invoices: &[Invoice],
    from: NaiveDate,
    to: NaiveDate,
) -> Vec<(Option<i64>, Money, Money)> {
    let mut rows: Vec<(Option<i64>, Money, Money)> = Vec::new();
    for invoice in invoices.iter().filter(|i| i.date >= from && i.date <= to) {
        let totals = signed_totals(invoice);
        match rows.iter_mut().find(|(party, _, _)| *party == invoice.party_id) {
            Some((_, taxable, vat)) => {
                *taxable += totals.taxable;
                *vat += totals.vat;
            }
            None => rows.push((invoice.party_id, totals.taxable, totals.vat)),
        }
    }
    rows.sort_by_key(|(party, _, _)| party.unwrap_or(i64::MAX));
    rows
}

/// Liquidazione IVA di un periodo (mese).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VatPeriod {
    pub year: i32,
    pub month: u32,
    pub sales_taxable: Money,
    pub sales_vat: Money,
    pub purchases_taxable: Money,
    pub purchases_vat: Money,
    pub credit_previous: Money,
    /// Saldo a debito del periodo al netto del credito precedente (>= 0).
    pub balance: Money,
    /// IVA da versare (balance positivo, altrimenti zero).
    pub payable: Money,
    /// Credito IVA riportato al periodo successivo.
    pub credit_forward: Money,
}

/// Liquidazione IVA mensile: considera le fatture con data nel mese indicato.
///
/// L'IVA sulle vendite è a debito, quella sugli acquisti a credito. Il credito
/// del periodo precedente si sottrae al saldo; l'eventuale eccedenza diventa
/// credito da riportare.
pub fn vat_period(
    invoices: &[Invoice],
    year: i32,
    month: u32,
    credit_previous: Money,
) -> VatPeriod {
    let mut period = VatPeriod {
        year,
        month,
        credit_previous,
        ..Default::default()
    };
    for invoice in invoices {
        if invoice.date.year() != year || invoice.date.month() != month {
            continue;
        }
        let t = signed_totals(invoice);
        match invoice.kind {
            InvoiceKind::Sale | InvoiceKind::SaleCredit => {
                period.sales_taxable += t.taxable;
                period.sales_vat += t.vat;
            }
            InvoiceKind::Purchase | InvoiceKind::PurchaseCredit => {
                period.purchases_taxable += t.taxable;
                period.purchases_vat += t.vat;
            }
        }
    }
    let raw = period.sales_vat - period.purchases_vat - credit_previous;
    if raw.cents() >= 0 {
        period.balance = raw;
        period.payable = raw;
        period.credit_forward = Money::ZERO;
    } else {
        period.balance = Money::ZERO;
        period.payable = Money::ZERO;
        period.credit_forward = -raw;
    }
    period
}

/// Prossimo numero progressivo per tipo e anno, formato "2026/001" (3 cifre).
///
/// Vengono considerate solo le fatture dello stesso tipo il cui numero inizia
/// con l'anno; il suffisso dopo la barra viene interpretato come progressivo.
pub fn next_number(existing: &[Invoice], kind: InvoiceKind, year: i32) -> String {
    let prefix = format!("{year}/");
    let mut max = 0u32;
    for invoice in existing {
        if invoice.kind != kind {
            continue;
        }
        let number = invoice.number.trim();
        if !number.starts_with(&prefix) {
            continue;
        }
        let suffix = number[prefix.len()..].trim();
        if let Ok(n) = suffix.parse::<u32>() {
            max = max.max(n);
        }
    }
    format!("{prefix}{:03}", max + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn line(description: &str, quantity: f64, unit_cents: i64, vat: f64) -> InvoiceLine {
        InvoiceLine::new(description, quantity, Money::from_cents(unit_cents), vat)
    }

    fn invoice(kind: InvoiceKind, date: (i32, u32, u32), lines: Vec<InvoiceLine>) -> Invoice {
        let date = NaiveDate::from_ymd_opt(date.0, date.1, date.2).unwrap();
        let mut inv = Invoice::new(kind, None, date);
        inv.lines = lines;
        inv
    }

    #[test]
    fn totali_con_aliquote_miste() {
        let lines = vec![
            line("Consulenza", 1.0, 100_000, 22.0), // 1.000,00 + 220,00
            line("Libri", 2.0, 25_000, 10.0),       //   500,00 +  50,00
        ];
        let t = totals(&lines);
        assert_eq!(t.taxable, Money::from_cents(150_000));
        assert_eq!(t.vat, Money::from_cents(27_000));
        assert_eq!(t.total, Money::from_cents(177_000));
    }

    #[test]
    fn arrotondamento_quantita_frazionaria() {
        // 1,5 ore a 33,33 € = 49,995 € -> 50,00 € di imponibile.
        let lines = vec![line("Ore", 1.5, 3_333, 22.0)];
        let t = totals(&lines);
        assert_eq!(t.taxable, Money::from_cents(5_000));
        // 22% di 50,00 € = 11,00 €.
        assert_eq!(t.vat, Money::from_cents(1_100));
        assert_eq!(t.total, Money::from_cents(6_100));
    }

    #[test]
    fn riepilogo_iva_per_aliquota() {
        let lines = vec![
            line("A", 1.0, 10_000, 22.0),
            line("B", 1.0, 20_000, 10.0),
            line("C", 1.0, 5_000, 22.0),
        ];
        let rows = vat_breakdown(&lines);
        assert_eq!(rows.len(), 2);
        assert!((rows[0].0 - 10.0).abs() < 1e-9);
        assert_eq!(rows[0].1, Money::from_cents(20_000));
        assert_eq!(rows[0].2, Money::from_cents(2_000));
        assert!((rows[1].0 - 22.0).abs() < 1e-9);
        assert_eq!(rows[1].1, Money::from_cents(15_000));
        assert_eq!(rows[1].2, Money::from_cents(3_300));
    }

    #[test]
    fn liquidazione_mensile_con_credito() {
        let invoices = vec![
            invoice(
                InvoiceKind::Sale,
                (2026, 3, 10),
                vec![line("Vendita", 1.0, 100_000, 22.0)],
            ),
            invoice(
                InvoiceKind::Purchase,
                (2026, 3, 12),
                vec![line("Acquisto", 1.0, 50_000, 22.0)],
            ),
            // Fuori periodo: non deve entrare nella liquidazione.
            invoice(
                InvoiceKind::Sale,
                (2026, 4, 2),
                vec![line("Aprile", 1.0, 999_999, 22.0)],
            ),
        ];
        // 220 di debito - 110 di credito - 50 di credito precedente = 60.
        let period = vat_period(&invoices, 2026, 3, Money::from_cents(5_000));
        assert_eq!(period.sales_taxable, Money::from_cents(100_000));
        assert_eq!(period.purchases_vat, Money::from_cents(11_000));
        assert_eq!(period.balance, Money::from_cents(6_000));
        assert_eq!(period.payable, Money::from_cents(6_000));
        assert!(period.credit_forward.is_zero());

        // Credito superiore al saldo: nessun versamento e credito riportato.
        let period = vat_period(&invoices, 2026, 3, Money::from_cents(20_000));
        assert!(period.payable.is_zero());
        assert_eq!(period.credit_forward, Money::from_cents(9_000));
    }

    #[test]
    fn nota_di_credito_storna_la_liquidazione() {
        let invoices = vec![
            invoice(
                InvoiceKind::Sale,
                (2026, 3, 10),
                vec![line("Vendita", 1.0, 100_000, 22.0)],
            ),
            invoice(
                InvoiceKind::SaleCredit,
                (2026, 3, 20),
                vec![line("Reso", 0.4, 100_000, 22.0)],
            ),
        ];
        let signed = signed_totals(&invoices[1]);
        assert_eq!(signed.taxable, Money::from_cents(-40_000));
        assert_eq!(signed.vat, Money::from_cents(-8_800));
        assert_eq!(signed.total, Money::from_cents(-48_800));

        let period = vat_period(&invoices, 2026, 3, Money::ZERO);
        assert_eq!(period.sales_taxable, Money::from_cents(60_000));
        assert_eq!(period.sales_vat, Money::from_cents(13_200));
        assert_eq!(period.payable, Money::from_cents(13_200));

        // La numerazione delle note di credito è una serie a sé.
        let mut sale = invoices[0].clone();
        sale.number = "2026/001".into();
        let mut credit = invoices[1].clone();
        credit.number = "2026/004".into();
        let list = vec![sale, credit];
        assert_eq!(next_number(&list, InvoiceKind::SaleCredit, 2026), "2026/005");
        assert_eq!(next_number(&list, InvoiceKind::Sale, 2026), "2026/002");
    }

    #[test]
    fn riepilogo_iva_per_aliquota_e_registro() {
        let invoices = vec![
            invoice(InvoiceKind::Sale, (2026, 3, 10), vec![line("Consulenza", 1.0, 100_000, 22.0)]),
            invoice(
                InvoiceKind::SaleCredit,
                (2026, 3, 20),
                vec![line("Reso", 1.0, 20_000, 22.0)],
            ),
            invoice(InvoiceKind::Purchase, (2026, 4, 2), vec![line("Carta", 1.0, 50_000, 10.0)]),
        ];
        let rows = vat_rows(&invoices, NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(), NaiveDate::from_ymd_opt(2026, 12, 31).unwrap());
        assert_eq!(rows.len(), 2);
        // Aliquota 10, acquisti: 500,00 + 50,00.
        assert!(!rows[0].sales);
        assert_eq!(rows[0].taxable, Money::from_cents(50_000));
        assert_eq!(rows[0].vat, Money::from_cents(5_000));
        // Aliquota 22, vendite al netto della nota di credito: 800,00 + 176,00.
        assert!(rows[1].sales);
        assert_eq!(rows[1].taxable, Money::from_cents(80_000));
        assert_eq!(rows[1].vat, Money::from_cents(17_600));
    }

    #[test]
    fn riepilogo_iva_per_soggetto() {
        let mut alfa = invoice(InvoiceKind::Sale, (2026, 3, 10), vec![line("A", 1.0, 100_000, 22.0)]);
        alfa.party_id = Some(1);
        let mut beta = invoice(InvoiceKind::Purchase, (2026, 4, 2), vec![line("B", 1.0, 50_000, 22.0)]);
        beta.party_id = Some(2);
        let rows = vat_by_party(&[alfa, beta], NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(), NaiveDate::from_ymd_opt(2026, 12, 31).unwrap());
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].0, Some(1));
        assert_eq!(rows[0].1, Money::from_cents(100_000));
        assert_eq!(rows[1].0, Some(2));
        assert_eq!(rows[1].2, Money::from_cents(11_000));
    }

    #[test]
    fn numerazione_progressiva() {
        let mut first = invoice(
            InvoiceKind::Sale,
            (2026, 1, 10),
            vec![line("A", 1.0, 1_000, 22.0)],
        );
        first.number = "2026/001".into();
        let mut second = first.clone();
        second.number = "2026/009".into();
        let mut other_kind = first.clone();
        other_kind.kind = InvoiceKind::Purchase;
        other_kind.number = "2026/050".into();
        let mut other_year = first.clone();
        other_year.number = "2025/099".into();
        let list = vec![first, second, other_kind, other_year];
        assert_eq!(next_number(&list, InvoiceKind::Sale, 2026), "2026/010");
        assert_eq!(next_number(&list, InvoiceKind::Purchase, 2026), "2026/051");
        assert_eq!(next_number(&list, InvoiceKind::Sale, 2027), "2027/001");
    }
}
