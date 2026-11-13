//! engine/reports.rs — rendiconti: conto economico, patrimonio, flusso di cassa,
//! andamento del patrimonio e riepilogo fiscale italiano.

use anyhow::Result;
use chrono::NaiveDate;

use crate::model::*;
use crate::money::Money;
use crate::storage::Db;

#[derive(Clone, Debug)]
pub struct ReportRow {
    pub label: String,
    pub amount: Money,
    pub detail: String,
    /// Categoria dell'archivio da cui viene l'importo; `None` per le righe
    /// calcolate (fisco) che non corrispondono a una categoria.
    pub category_id: Option<i64>,
}

#[derive(Clone, Debug, Default)]
pub struct IncomeStatement {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub income: Vec<ReportRow>,
    pub expenses: Vec<ReportRow>,
    pub total_income: Money,
    pub total_expense: Money,
    pub net: Money,
}

impl IncomeStatement {
    pub fn rows(&self) -> Vec<(&'static str, &ReportRow)> {
        let mut v = Vec::new();
        for r in &self.income {
            v.push(("Entrata", r));
        }
        for r in &self.expenses {
            v.push(("Spesa", r));
        }
        v
    }
}

/// Conto economico per intervallo di date.
///
/// I conti di investimento restano fuori: nell'originale una vendita di titoli
/// non è reddito (cattura «Incassi e spese» 2026, RENDICONTI_ORIGINALE.md).
pub fn income_statement(db: &Db, from: NaiveDate, to: NaiveDate) -> Result<IncomeStatement> {
    let totals = db.category_totals_for_income(from, to)?;
    let mut report = IncomeStatement { from, to, ..Default::default() };
    for t in totals {
        let row = ReportRow {
            label: t.name.clone(),
            amount: t.actual.abs(),
            detail: format!("{} operazioni", t.count),
            category_id: Some(t.category_id),
        };
        match t.kind {
            CategoryKind::Income => {
                report.total_income += row.amount;
                report.income.push(row);
            }
            _ => {
                report.total_expense += row.amount;
                report.expenses.push(row);
            }
        }
    }
    report.income.sort_by(|a, b| b.amount.cmp(&a.amount));
    report.expenses.sort_by(|a, b| b.amount.cmp(&a.amount));
    report.net = report.total_income - report.total_expense;
    Ok(report)
}

#[derive(Clone, Debug, Default)]
pub struct NetWorth {
    pub assets: Money,
    pub liabilities: Money,
    pub net: Money,
    pub accounts: Vec<(String, AccountKind, Money)>,
    pub investments: Money,
    /// Saldo per tipo di conto, con lo stesso segno dei saldi: è quello che il
    /// rendiconto «Patrimonio netto» raggruppa in «Conti bancari e cassa» e
    /// «Altre attività», senza ricalcolare nulla nella pagina.
    pub by_kind: Vec<(AccountKind, Money)>,
}

/// Patrimonio netto a una data, come lo mostra il rendiconto dell'originale.
///
/// Solo i conti non di investimento, anche se chiusi: il rendiconto del
/// 31/12/2026 elenca Fineco Corrente, Postepay, Revolut e «Registro fatture»
/// (0,00), e **non** Fineco Investimenti — né per la liquidità né per il
/// valore di mercato dei titoli (RENDICONTI_ORIGINALE.md, cattura
/// `orig_r_patrimonio-20261231-conti_07_personalizzato.png`).
pub fn net_worth_at(db: &Db, date: NaiveDate) -> Result<NetWorth> {
    let mut nw = NetWorth::default();
    let base = db.base_currency();
    for a in db
        .accounts()?
        .iter()
        .filter(|a| a.kind.enters_net_worth())
    {
        let sum: i64 = db.conn.query_row(
            "SELECT COALESCE(SUM(amount),0) FROM transactions WHERE account_id=?1 AND date<=?2",
            rusqlite::params![a.id, date.to_string()],
            |r| r.get(0),
        )?;
        let balance = a.opening_balance + Money::from_cents(sum);
        // Gli importi dei conti sono nella valuta del conto: per il rendiconto
        // vanno riportati nella valuta base con i cambi dell'archivio.
        let balance = if a.currency.is_empty() || a.currency == base {
            balance
        } else {
            db.convert_currency_at(balance, &a.currency, &base, 1.0, date)?
        };
        if balance.cents() >= 0 {
            nw.assets += balance;
        } else {
            nw.liabilities += balance.abs();
        }
        match nw.by_kind.iter_mut().find(|(kind, _)| *kind == a.kind) {
            Some((_, somma)) => *somma += balance,
            None => nw.by_kind.push((a.kind, balance)),
        }
        nw.accounts.push((a.name.clone(), a.kind, balance));
    }
    nw.net = nw.assets - nw.liabilities;
    Ok(nw)
}

/// Patrimonio netto attuale: dopo l'ultima operazione dell'archivio.
pub fn net_worth(db: &Db) -> Result<NetWorth> {
    net_worth_at(db, NaiveDate::from_ymd_opt(9999, 12, 31).unwrap())
}

/// Movimenti e saldi di un conto in un periodo: la riga di «Andamento
/// storico del conto».
#[derive(Clone, Debug)]
pub struct AccountFlow {
    pub name: String,
    pub kind: AccountKind,
    /// Saldo all'inizio del periodo, cioè il giorno prima di `from`.
    pub opening: Money,
    /// Entrate registrate nel periodo (somma degli importi positivi).
    pub inflow: Money,
    /// Uscite registrate nel periodo (somma degli importi negativi, in
    /// positivo).
    pub outflow: Money,
    pub closing: Money,
}

/// I saldi per conto del periodo, con la stessa regola di `net_worth_at`: i
/// conti che non entrano nel patrimonio (investimenti) non compaiono, così il
/// rendiconto e il patrimonio non possono contraddirsi.
pub fn account_flows(db: &Db, from: NaiveDate, to: NaiveDate) -> Result<Vec<AccountFlow>> {
    let mut out = Vec::new();
    let base = db.base_currency();
    for a in db.accounts()?.iter().filter(|a| a.kind.enters_net_worth()) {
        let prima: i64 = db.conn.query_row(
            "SELECT COALESCE(SUM(amount),0) FROM transactions WHERE account_id=?1 AND date<?2",
            rusqlite::params![a.id, from.to_string()],
            |r| r.get(0),
        )?;
        let (entrate, uscite): (i64, i64) = db.conn.query_row(
            "SELECT COALESCE(SUM(CASE WHEN amount>0 THEN amount ELSE 0 END),0),
                    COALESCE(SUM(CASE WHEN amount<0 THEN -amount ELSE 0 END),0)
             FROM transactions WHERE account_id=?1 AND date>=?2 AND date<=?3",
            rusqlite::params![a.id, from.to_string(), to.to_string()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let opening = a.opening_balance + Money::from_cents(prima);
        let inflow = Money::from_cents(entrate);
        let outflow = Money::from_cents(uscite);
        let (opening, inflow, outflow) = if a.currency.is_empty() || a.currency == base {
            (opening, inflow, outflow)
        } else {
            (
                db.convert_currency_at(opening, &a.currency, &base, 1.0, to)?,
                db.convert_currency_at(inflow, &a.currency, &base, 1.0, to)?,
                db.convert_currency_at(outflow, &a.currency, &base, 1.0, to)?,
            )
        };
        out.push(AccountFlow {
            name: a.name.clone(),
            kind: a.kind,
            opening,
            inflow,
            outflow,
            closing: opening + inflow - outflow,
        });
    }
    Ok(out)
}

#[derive(Clone, Debug)]
pub struct CashFlowMonth {
    pub month: String,
    pub inflow: Money,
    pub outflow: Money,
}

impl CashFlowMonth {
    pub fn net(&self) -> Money {
        self.inflow - self.outflow
    }
}

/// Flusso di cassa per mese, a partire da `start`.
pub fn cash_flow(db: &Db, start: NaiveDate, months: usize) -> Result<Vec<CashFlowMonth>> {
    let mut out = Vec::new();
    let base = db.base_currency();
    let mut from = NaiveDate::from_ymd_opt(start.year(), start.month(), 1).unwrap_or(start);
    for _ in 0..months {
        let month = from.format("%Y-%m").to_string();
        let (_, to) = month_bounds(&month);
        // L'originale somma per tipo di categoria, al netto dei rimborsi, e
        // non conta i conti di investimento: «Flusso di cassa mensile» 2026,
        // RENDICONTI_ORIGINALE.md. La somma dei segni grezzi dava un altro
        // flusso (entrate lorde invece che reddito netto).
        let mut st = db.conn.prepare(
            "SELECT c.kind, t.amount, a.currency, t.date
             FROM transactions t
             JOIN categories c ON c.id=t.category_id
             JOIN accounts a ON a.id=t.account_id
             WHERE t.date>=?1 AND t.date<=?2 AND a.kind<>'investment'",
        )?;
        let rows = st.query_map(
            rusqlite::params![from.to_string(), to.to_string()],
            |r| Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            )),
        )?;
        let mut inflow = Money::ZERO;
        let mut outflow = Money::ZERO;
        for row in rows {
            let (kind, cents, currency, date) = row?;
            let amount = Money::from_cents(cents);
            let amount = if currency.is_empty() || currency == base {
                amount
            } else {
                let rate_date = NaiveDate::parse_from_str(&date, "%Y-%m-%d").unwrap_or(to);
                db.convert_currency_at(amount, &currency, &base, 1.0, rate_date)?
            };
            if kind == "reddito" {
                inflow += amount;
            } else {
                outflow += -amount;
            }
        }
        out.push(CashFlowMonth {
            month: month.clone(),
            inflow,
            outflow,
        });
        from = from
            .checked_add_months(chrono::Months::new(1))
            .unwrap_or(from);
    }
    Ok(out)
}

#[derive(Clone, Debug)]
pub struct NetWorthPoint {
    pub month: String,
    pub net: Money,
}

/// Andamento del patrimonio netto: saldo di tutti i conti a fine mese.
pub fn net_worth_trend(db: &Db, end: NaiveDate, months: usize) -> Result<Vec<NetWorthPoint>> {
    let mut points = Vec::new();
    let base = db.base_currency();
    let mut start = NaiveDate::from_ymd_opt(end.year(), end.month(), 1).unwrap_or(end);
    for _ in 1..months {
        start = start
            .checked_sub_months(chrono::Months::new(1))
            .unwrap_or(start);
    }
    let accounts = db.accounts()?;
    let mut d = start;
    for _ in 0..months {
        let month = d.format("%Y-%m").to_string();
        let (_, to) = month_bounds(&month);
        let mut net = Money::ZERO;
        for a in &accounts {
            let opening = a.opening_balance;
            let sum: i64 = db.conn.query_row(
                "SELECT COALESCE(SUM(amount),0) FROM transactions WHERE account_id=?1 AND date<=?2",
                rusqlite::params![a.id, to.to_string()],
                |r| r.get(0),
            )?;
            let balance = opening + Money::from_cents(sum);
            net += if a.currency.is_empty() || a.currency == base {
                balance
            } else {
                db.convert_currency_at(balance, &a.currency, &base, 1.0, to)?
            };
        }
        points.push(NetWorthPoint { month: month.clone(), net });
        d = d
            .checked_add_months(chrono::Months::new(1))
            .unwrap_or(d);
    }
    Ok(points)
}

#[derive(Clone, Debug, Default)]
pub struct TaxSummary {
    pub year: i32,
    pub income: Money,
    pub deductible: Money,
    pub taxable: Money,
    pub estimated_tax: Money,
    pub brackets: Vec<(String, Money)>,
    pub rows: Vec<ReportRow>,
}

/// Riepilogo fiscale semplificato (persone fisiche, aliquote italiane 2024-2026).
pub fn tax_summary(db: &Db, year: i32) -> Result<TaxSummary> {
    let from = NaiveDate::from_ymd_opt(year, 1, 1).unwrap();
    let to = NaiveDate::from_ymd_opt(year, 12, 31).unwrap();
    let mut stmt = db.conn.prepare(
        "SELECT COALESCE(SUM(CASE WHEN amount>0 THEN amount ELSE 0 END),0),
                COALESCE(SUM(CASE WHEN amount<0 THEN -amount ELSE 0 END),0)
         FROM transactions WHERE date>=?1 AND date<=?2",
    )?;
    let (income, _expense): (i64, i64) = stmt.query_row(
        rusqlite::params![from.to_string(), to.to_string()],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    // Le spese mediche e previdenziali sono deducibili al 19% (stima semplificata).
    let deductible_cat: i64 = db.conn.query_row(
        "SELECT COALESCE(SUM(-amount),0) FROM (
             SELECT t.amount AS amount, t.category_id AS category_id
             FROM transactions t
             WHERE t.date>=?1 AND t.date<=?2 AND t.amount<0
               AND NOT EXISTS(SELECT 1 FROM tx_splits s WHERE s.transaction_id=t.id)
             UNION ALL
             SELECT s.amount AS amount, s.category_id AS category_id
             FROM tx_splits s JOIN transactions t ON t.id=s.transaction_id
             WHERE t.date>=?1 AND t.date<=?2 AND s.amount<0
         ) x JOIN categories c ON c.id=x.category_id
         WHERE (c.name LIKE '%medic%' OR c.name LIKE '%sanitar%' OR c.name LIKE '%previdenz%'
                OR c.name LIKE '%assicuraz%' OR c.name LIKE '%mutuo%')",
        rusqlite::params![from.to_string(), to.to_string()],
        |r| r.get(0),
    )?;
    let income_m = Money::from_cents(income);
    let deductible = Money::from_cents(deductible_cat).min(income_m);
    let taxable = (income_m - deductible).max(Money::ZERO);
    // Il rendiconto fiscale è espresso in euro: il cambio viene dall'archivio
    // (ITL irreversibile, oppure cambio storico per un'altra valuta base).
    let per_eur = db.rate_per_eur(&db.base_currency(), 1.0)?;
    let (tax, brackets) = italian_irpef_with_rate(taxable, per_eur);
    let mut rows = vec![
        ReportRow { label: "Redditi complessivi".into(), amount: income_m, detail: format!("anno {}", year), category_id: None },
        ReportRow { label: "Oneri deducibili (19%)".into(), amount: -deductible, detail: "stima".into(), category_id: None },
        ReportRow { label: "Imponibile".into(), amount: taxable, detail: String::new(), category_id: None },
        ReportRow { label: "IRPEF stimata".into(), amount: tax, detail: "aliquote 2026".into(), category_id: None },
    ];
    rows.push(ReportRow {
        label: "Aliquota media".into(),
        amount: Money::from_cents(if taxable.is_zero() { 0 } else { ((tax.units() / taxable.units()) * 100.0 * 100.0) as i64 }),
        detail: "%".into(),
        category_id: None,
    });
    Ok(TaxSummary {
        year,
        income: income_m,
        deductible,
        taxable,
        estimated_tax: tax,
        brackets,
        rows,
    })
}

/// IRPEF 2026 a scaglioni (23% / 33% / 43%).
pub fn italian_irpef(taxable: Money) -> (Money, Vec<(String, Money)>) {
    italian_irpef_with_rate(taxable, 1936.27)
}

/// IRPEF calcolata convertendo l'imponibile in euro al tasso indicato
/// (unità della valuta base per 1 EUR).
pub fn italian_irpef_with_rate(taxable: Money, per_eur: f64) -> (Money, Vec<(String, Money)>) {
    const BRACKETS: [(f64, f64, &str); 3] = [
        (28_000.0, 23.0, "fino a 28.000 €"),
        (50_000.0, 33.0, "da 28.000 a 50.000 €"),
        (f64::INFINITY, 43.0, "oltre 50.000 €"),
    ];
    // Il dominio è nella valuta base dell'archivio: si converte in euro per
    // applicare le aliquote.
    let per_eur = if per_eur.is_finite() && per_eur > 0.0 { per_eur } else { 1936.27 };
    let taxable_eur = taxable.units() / per_eur;
    let mut remaining = taxable_eur;
    let mut lower = 0.0;
    let mut tax_eur = 0.0;
    let mut detail = Vec::new();
    for (upper, rate, label) in BRACKETS {
        let slice = (remaining.min(upper - lower)).max(0.0);
        if slice > 0.0 {
            tax_eur += slice * rate / 100.0;
        }
        detail.push((label.to_string(), Money::from_float(slice * rate / 100.0 * per_eur)));
        remaining -= slice;
        lower = upper;
        if remaining <= 0.0 {
            break;
        }
    }
    (Money::from_float(tax_eur * per_eur), detail)
}

/// Proiezione del saldo a fine mese sulla base delle scadenze pianificate.
pub fn projected_balance(db: &Db, account_id: i64, month: &str) -> Result<Money> {
    let (_, to) = month_bounds(month);
    let mut balance = db.balance(account_id)?;
    for s in db.scheduled()? {
        if s.account_id == account_id && s.due_date <= to {
            balance += s.amount;
        }
    }
    Ok(balance)
}

use chrono::Datelike;

/// I valori letti dall'originale e l'archivio su cui sono stati letti.
///
/// Vivono fuori dal modulo dei test dei rendiconti perché li usano anche i
/// test del guscio: la pagina deve mostrare gli stessi numeri, e un'unica
/// costante evita che le due prove divergano. Compilato solo per i test.
#[cfg(test)]
pub(crate) mod dati_originale {
    use crate::storage::Db;

    /// «Incassi e spese», 01/01/2026–31/12/2026. Cattura e manifest:
    /// `screenshots/orig/orig_r_incassi-2026_07_personalizzato.{png,json}`.
    pub(crate) const ENTRATE_2026: i64 = 413_816;
    pub(crate) const SPESE_2026: i64 = 389_104;
    pub(crate) const NETTO_2026: i64 = 24_712;

    /// Le voci assegnate della stessa pagina, lette riga per riga.
    pub(crate) const ASSEGNO_2026: i64 = 2_910;
    pub(crate) const ALIMENTAZIONE_2026: i64 = 4_198;
    pub(crate) const GIROCONTO_2026: i64 = 2_000;
    pub(crate) const VACANZE_2026: i64 = 1_810;

    /// Le due categorie radice del conto economico, mostrate come «Reddito -
    /// non assegnato» e «Spesa - non assegnato», stesso intervallo.
    pub(crate) const RADICE_REDDITO_2026: i64 = 410_906;
    pub(crate) const RADICE_SPESA_2026: i64 = 381_096;

    /// «Patrimonio netto», in data 31/12/2026 e 31/12/2024. Catture e manifest:
    /// `screenshots/orig/orig_r_patrimonio-20261231_07_personalizzato.{png,json}`
    /// e `screenshots/orig/orig_r_patrimonio-20241231_07_personalizzato.{png,json}`.
    /// L'originale non mostra una riga di passività su questo archivio.
    pub(crate) const ATTIVITA_2026: i64 = 100_130;
    pub(crate) const PATRIMONIO_2026: i64 = 100_130;
    pub(crate) const ATTIVITA_2024: i64 = 46_393;
    pub(crate) const PATRIMONIO_2024: i64 = 46_393;

    /// Dettaglio «Conti» al 31/12/2026. Cattura e manifest:
    /// `screenshots/orig/orig_r_patrimonio-20261231-conti_07_personalizzato.{png,json}`.
    pub(crate) const CONTI_2026: [(&str, i64); 4] = [
        ("Fineco Corrente", 64_928),
        ("Postepay Evolution", 32_894),
        ("Revolut Corrente", 2_308),
        ("Registro fatture", 0),
    ];

    /// «Flusso di cassa mensile», 01/01/2026–31/12/2026, colonne mensili e
    /// colonna Totale. Cattura e manifest:
    /// `screenshots/orig/orig_r_flusso-2026_07_personalizzato.{png,json}`.
    /// Novembre e dicembre non hanno righe nell'originale (colonne vuote):
    /// qui valgono zero.
    pub(crate) const MESI_ENTRATE: [i64; 12] = [
        14_870, 13_910, 12_250, 17_180, 54_820, 93_810, 142_400, 9_286, 48_960, 6_330, 0, 0,
    ];
    pub(crate) const MESI_SPESE: [i64; 12] = [
        12_167, 12_987, 20_222, 14_885, 28_651, 166_610, 69_840, 8_955, 15_209, 39_578, 0, 0,
    ];
    pub(crate) const MESI_NETTO: [i64; 12] = [
        2_703, 923, -7_972, 2_295, 26_169, -72_800, 72_560, 331, 33_751, -33_248, 0, 0,
    ];

    /// L'archivio su cui è stato guidato l'originale, importato con lo stesso
    /// percorso di `--import-mny` ma in memoria: la cartella utente non viene
    /// toccata. Il conteggio fissa l'archivio: se cambia, i valori non sono più
    /// le attese di queste prove.
    pub(crate) fn archivio() -> Db {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(".parity")
            .join("reference.mny");
        assert!(
            path.is_file(),
            "archivio di riferimento assente: {}",
            path.display()
        );
        let mut db = Db::memory(false).expect("database in memoria");
        let report = crate::mny::import_mny(&mut db, &path).expect("importazione dell'archivio");
        assert_eq!(report.transactions, 1_063, "operazioni importate");
        db
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::dati_originale::*;

    #[test]
    fn conto_economico_seed() {
        let db = Db::memory(true).unwrap();
        let from = NaiveDate::from_ymd_opt(1995, 1, 1).unwrap();
        let to = NaiveDate::from_ymd_opt(2000, 12, 31).unwrap();
        let r = income_statement(&db, from, to).unwrap();
        assert!(r.total_income.cents() > 0);
        assert!(r.total_expense.cents() > 0);
        assert_eq!(r.net, r.total_income - r.total_expense);
    }

    #[test]
    fn patrimonio_coerente() {
        let db = Db::memory(true).unwrap();
        let nw = net_worth(&db).unwrap();
        assert_eq!(nw.net, nw.assets - nw.liabilities);
        assert!(nw.assets.cents() > 0);
    }

    #[test]
    fn irpef_scaglioni() {
        // 30.000 € imponibili → 28.000*23% + 2.000*33% = 6.440 + 660 = 7.100 €
        let (tax, _) = italian_irpef(Money::from_float(30_000.0 * 1936.27));
        assert!((tax.units() / 1936.27 - 7_100.0).abs() < 2.0, "tassa € {}", tax.units() / 1936.27);
    }

    fn confronto(problemi: &mut Vec<String>, campo: &str, guscio: Money, originale: i64) {
        if guscio.cents() != originale {
            problemi.push(format!(
                "{campo}: guscio {} cent, originale {} cent, differenza {:+} cent",
                guscio.cents(),
                originale,
                guscio.cents() - originale
            ));
        }
    }

    /// Confronto dei rendiconti con i totali letti dall'originale.
    ///
    /// L'archivio è lo stesso su cui è stato guidato l'originale; viene
    /// importato con lo stesso percorso di `--import-mny`, ma in memoria, così
    /// la cartella utente non viene toccata. I valori attesi sono le costanti
    /// qui sopra: nessuno è ricavato dal database.
    #[test]
    fn rendiconti_dell_archivio_di_riferimento_coincidono_con_l_originale() {
        let db = archivio();
        let mut problemi: Vec<String> = Vec::new();

        let inizio = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        let fine = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap();
        let conto = income_statement(&db, inizio, fine).unwrap();
        confronto(&mut problemi, "entrate 2026", conto.total_income, ENTRATE_2026);
        confronto(&mut problemi, "spese 2026", conto.total_expense, SPESE_2026);
        confronto(&mut problemi, "netto 2026", conto.net, NETTO_2026);

        let radice = |righe: &[ReportRow], nome: &str| {
            righe
                .iter()
                .find(|r| r.label.eq_ignore_ascii_case(nome))
                .map(|r| r.amount)
        };
        match radice(&conto.income, "REDDITO") {
            Some(v) => confronto(&mut problemi, "radice REDDITO 2026", v, RADICE_REDDITO_2026),
            None => problemi.push("radice REDDITO assente dal conto economico".into()),
        }
        match radice(&conto.expenses, "SPESA") {
            Some(v) => confronto(&mut problemi, "radice SPESA 2026", v, RADICE_SPESA_2026),
            None => problemi.push("radice SPESA assente dal conto economico".into()),
        }

        let nw = net_worth_at(&db, fine).unwrap();
        confronto(&mut problemi, "attività 31/12/2026", nw.assets, ATTIVITA_2026);
        confronto(&mut problemi, "patrimonio 31/12/2026", nw.net, PATRIMONIO_2026);
        for (nome, atteso) in CONTI_2026 {
            match nw.accounts.iter().find(|(n, _, _)| n == nome) {
                Some((_, _, saldo)) => confronto(
                    &mut problemi,
                    &format!("conto {nome} al 31/12/2026"),
                    *saldo,
                    atteso,
                ),
                None => problemi.push(format!("conto {nome} assente dal patrimonio 2026")),
            }
        }
        assert!(
            !nw.accounts.iter().any(|(n, _, _)| n == "Fineco Investimenti"),
            "il patrimonio non deve elencare il conto di investimento"
        );

        let nw2024 = net_worth_at(&db, NaiveDate::from_ymd_opt(2024, 12, 31).unwrap()).unwrap();
        confronto(&mut problemi, "attività 31/12/2024", nw2024.assets, ATTIVITA_2024);
        confronto(&mut problemi, "patrimonio 31/12/2024", nw2024.net, PATRIMONIO_2024);

        let flusso = cash_flow(&db, inizio, 12).unwrap();
        assert_eq!(flusso.len(), 12, "dodici colonne mensili");
        for (i, mese) in flusso.iter().enumerate() {
            assert_eq!(mese.month, format!("2026-{:02}", i + 1), "colonna {}", i + 1);
            confronto(
                &mut problemi,
                &format!("entrate {}", mese.month),
                mese.inflow,
                MESI_ENTRATE[i],
            );
            confronto(
                &mut problemi,
                &format!("spese {}", mese.month),
                mese.outflow,
                MESI_SPESE[i],
            );
            confronto(
                &mut problemi,
                &format!("netto {}", mese.month),
                mese.net(),
                MESI_NETTO[i],
            );
        }
        // La colonna «Totale» della pagina: la somma delle dodici colonne.
        let totale_entrate = flusso.iter().fold(Money::ZERO, |a, m| a + m.inflow);
        let totale_spese = flusso.iter().fold(Money::ZERO, |a, m| a + m.outflow);
        let totale_netto = flusso.iter().fold(Money::ZERO, |a, m| a + m.net());
        confronto(&mut problemi, "totale flusso entrate 2026", totale_entrate, ENTRATE_2026);
        confronto(&mut problemi, "totale flusso spese 2026", totale_spese, SPESE_2026);
        confronto(&mut problemi, "totale flusso netto 2026", totale_netto, NETTO_2026);

        assert!(
            problemi.is_empty(),
            "{} campi divergono dall'originale:\n{}",
            problemi.len(),
            problemi.join("\n")
        );
    }

    /// Il rendiconto «Andamento storico del conto» legge da qui: per ogni
    /// conto, saldo iniziale, entrate, uscite e saldo finale. La somma deve
    /// tornare, e il saldo finale è quello che il patrimonio elenca alla
    /// stessa data: la regola dei conti è una sola (`enters_net_worth`).
    #[test]
    fn i_saldi_per_conto_tornano_con_il_patrimonio() {
        let db = archivio();
        let from = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        let to = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap();
        let flussi = account_flows(&db, from, to).unwrap();
        let nomi: Vec<&str> = flussi.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(
            nomi,
            vec![
                "Fineco Corrente",
                "Postepay Evolution",
                "Revolut Corrente",
                "Registro fatture"
            ]
        );
        let nw = net_worth_at(&db, to).unwrap();
        assert_eq!(flussi.len(), nw.accounts.len());
        for (flusso, (nome, _, saldo)) in flussi.iter().zip(&nw.accounts) {
            assert_eq!(&flusso.name, nome);
            assert_eq!(
                flusso.opening + flusso.inflow - flusso.outflow,
                flusso.closing,
                "{}",
                flusso.name
            );
            assert_eq!(flusso.closing, *saldo, "{}", flusso.name);
        }
        for (nome, atteso) in CONTI_2026 {
            let flusso = flussi.iter().find(|f| f.name == nome).expect(nome);
            assert_eq!(flusso.closing.cents(), atteso, "saldo finale {nome}");
        }
        let totale = flussi.iter().fold(Money::ZERO, |a, f| a + f.closing);
        assert_eq!(totale.cents(), ATTIVITA_2026);
        assert!(!flussi.iter().any(|f| f.name == "Fineco Investimenti"));
    }

    /// Il periodo conta: il saldo iniziale è quello del giorno prima di
    /// `from`, non il saldo di apertura del conto. Su un anno successivo
    /// all'archivio non ci sono movimenti, quindi i saldi non cambiano.
    #[test]
    fn il_saldo_iniziale_e_quello_del_giorno_prima() {
        let db = archivio();
        let vuoto = account_flows(
            &db,
            NaiveDate::from_ymd_opt(2027, 1, 1).unwrap(),
            NaiveDate::from_ymd_opt(2027, 12, 31).unwrap(),
        )
        .unwrap();
        for flusso in &vuoto {
            assert_eq!(flusso.inflow, Money::ZERO, "{}", flusso.name);
            assert_eq!(flusso.outflow, Money::ZERO, "{}", flusso.name);
            assert_eq!(flusso.opening, flusso.closing, "{}", flusso.name);
        }
        let totale = vuoto.iter().fold(Money::ZERO, |a, f| a + f.closing);
        assert_eq!(totale.cents(), ATTIVITA_2026);

        let dal_2024 = account_flows(
            &db,
            NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            NaiveDate::from_ymd_opt(2024, 12, 31).unwrap(),
        )
        .unwrap();
        let totale = dal_2024.iter().fold(Money::ZERO, |a, f| a + f.closing);
        assert_eq!(totale.cents(), ATTIVITA_2024);
    }
}
