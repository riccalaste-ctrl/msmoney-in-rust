//! Evoluzione del patrimonio netto (PAT-2): scomposizione mensile della
//! variazione in risparmio, mercato, cambio e rivalutazioni.
//!
//! Il modulo vive in `cifra-api` (e non in `cifra-engine`) perché la
//! scomposizione compone `cifra-engine` (stato patrimoniale, conto economico)
//! e `cifra-invest` (attribuzione di performance): `ARCHITECTURE.md` §2
//! vieta frecce tra crate dello stesso livello (`engine`/`invest`), quindi
//! la composizione sta nel livello superiore, `cifra-api`, come già avviene
//! per `Api::rebalance`.
//!
//! Identità di scomposizione (da `pat-02-preparazione.md` §2), per ogni mese:
//! `Δnet = risparmio + mercato + cambio + rivalutazioni + residuo`, dove
//! `Δnet` è la variazione del patrimonio netto tra due fine mese. Il residuo
//! è esposto, mai nascosto né assorbito in una componente.
//!
//! Decisioni sulle ambiguità B1–B6 (la §4 della preparazione è troncata nel
//! file ricevuto: le decisioni seguenti sono prese al checkout e documentate
//! qui, non nella preparazione):
//! - B1 (risparmio): `entrate − uscite` da `income_statement` del mese. I
//!   proventi da titoli registrati solo come `income_event` (senza scrittura
//!   a conto economico) non entrano in risparmio; se un dividendo è anche
//!   accreditato con scrittura di ricavo, entra in risparmio e l'identità
//!   resta comunque chiusa perché `price_effect` è residuale.
//! - B2 (rivalutazioni): `Δother_assets` così com'è. Lo store non registra
//!   acquisti/cessioni di altri beni separatamente dalle valutazioni
//!   (`AssetValuation` non ha costo storico): un acquisto che compare solo
//!   come nuova valutazione è contato come rivalutazione. Limite dichiarato:
//!   lo scorporo acquisti/rivalutazioni richiede una fonte dati che oggi non
//!   esiste (nessuna migrazione schema in questo task).
//! - B3 (cambio su liquidità): effetto cambio sui saldi liquidi in valuta
//!   estera = saldo di inizio mese in valuta × (tasso fine mese − tasso
//!   inizio mese), coerente con `performance_report` (posizioni aperte a
//!   inizio periodo). Se i tassi storici mancano, quella parte è omessa e la
//!   riga va in `missing`; il residuo resta esposto e può risultare diverso
//!   da zero.
//! - B4 (commissioni): `mercato = price_effect + income − costs`
//!   dall'attribuzione di `performance_report`. Nel fixture golden i costi
//!   sono incorporati nel percorso dei prezzi (vedi test): nel registro una
//!   commissione è una scrittura di spesa e rientrerebbe anche in risparmio,
//!   spostando il golden di §3.
//! - B5 (quote): ogni componente è espressa anche in % di `Δnet`; se
//!   `Δnet = 0` le quote sono assenti (`None`), non zero.
//! - B6 (finestra e pietre miliari): ultimi 24 mesi, con punto iniziale =
//!   fine mese precedente il primo mese mostrato. Il punto iniziale è il
//!   primo fine mese con netto diverso da zero (il saldo di apertura
//!   dell'archivio, non crescita): nel golden §3 è il 30/09/2026 e il primo
//!   mese mostrato è ottobre. I mesi senza dati (netto nullo a inizio e fine
//!   mese e tutte le componenti nulle) non producono riga; la finestra si
//!   accorcia e lo si dichiara in `missing`. Le soglie
//!   (10.000, 25.000, 40.000, 50.000, 100.000, 250.000, 500.000, 1.000.000 in
//!   valuta base; 40.000 incluso perché la §3 lo richiede come pietra miliare
//!   anche se la §2 non lo elenca) contano solo se superate dentro la
//!   finestra: un superamento già avvenuto prima dell'inizio non è una pietra
//!   miliare della finestra.

use chrono::{Datelike, Months, NaiveDate};
use cifra_domain::{AccountKind, Period};
use cifra_engine::{income_statement, net_worth_history, NetWorth};
use cifra_invest::performance_report;
use cifra_money::{Currency, Money, RoundingPolicy};
use cifra_store::Store;
use rust_decimal::Decimal;

use crate::ApiError;

/// Finestra mostrata: ultimi 24 mesi, come PAT-1.
pub const EVOLUTION_WINDOW_MONTHS: u32 = 24;

/// Regola della pagina, da mostrare a margine (preparazione §2).
pub const EVOLUTION_RULE: &str = "Evoluzione del patrimonio netto: variazione mensile scomposta in risparmio (entrate − uscite), mercato (prezzo + proventi − commissioni del portafoglio), cambio (effetto dei cambi su posizioni investite e liquidità in valuta estera) e rivalutazioni (altri beni). Il residuo è la differenza fra variazione effettiva e componenti: zero per costruzione; se diverso da zero, i dati sono incompleti.";

pub const EVOLUTION_EMPTY: &str = "Nessun dato nel periodo: l'evoluzione è vuota.";

/// Soglie delle pietre miliari, in unità maggiori della valuta base.
/// La §2 della preparazione elenca le soglie senza 40.000, ma la §3 richiede
/// la pietra miliare dei 40.000 € in dicembre 2026: la scala include 40.000.
pub const MILESTONE_THRESHOLDS_MAJOR: [i64; 8] = [
    10_000, 25_000, 40_000, 50_000, 100_000, 250_000, 500_000, 1_000_000,
];

/// Un mese dell'evoluzione, con la scomposizione della variazione.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvolutionMonth {
    /// Primo giorno del mese.
    pub month: NaiveDate,
    /// Ultimo giorno del mese (fine mese del punto storico).
    pub end: NaiveDate,
    pub savings: Money,
    pub market: Money,
    pub fx: Money,
    pub revaluations: Money,
    pub delta_net: Money,
    /// `Δnet − (risparmio + mercato + cambio + rivalutazioni)`, mai nascosto.
    pub residual: Money,
    pub net_end: Money,
    /// Quote di `Δnet`, assenti se `Δnet = 0` (B5).
    pub savings_share: Option<Decimal>,
    pub market_share: Option<Decimal>,
    pub fx_share: Option<Decimal>,
    pub revaluations_share: Option<Decimal>,
}

/// Totali sul periodo: somma delle componenti mensili.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvolutionTotals {
    pub savings: Money,
    pub market: Money,
    pub fx: Money,
    pub revaluations: Money,
    pub delta_net: Money,
    pub residual: Money,
    pub savings_share: Option<Decimal>,
    pub market_share: Option<Decimal>,
    pub fx_share: Option<Decimal>,
    pub revaluations_share: Option<Decimal>,
}

/// Primo superamento di una soglia tonda dentro la finestra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvolutionMilestone {
    pub threshold: Money,
    /// Primo giorno del mese del superamento.
    pub month: NaiveDate,
    /// Fine mese del superamento.
    pub reached_on: NaiveDate,
    pub net: Money,
}

/// Evoluzione del patrimonio netto sulla finestra di 24 mesi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetWorthEvolution {
    pub as_of: NaiveDate,
    pub base: Currency,
    /// Netto alla fine del mese precedente il primo mese mostrato.
    pub starting_net: Money,
    pub ending_net: Money,
    pub total_change: Money,
    /// Variazione totale in frazione del netto iniziale; assente se zero.
    pub total_change_percent: Option<Decimal>,
    pub months: Vec<EvolutionMonth>,
    pub totals: EvolutionTotals,
    pub milestones: Vec<EvolutionMilestone>,
    pub max_net: Money,
    pub max_on: NaiveDate,
    pub window_months: u32,
    /// Vero quando i mesi mostrati sono meno di 24 (storia più corta).
    pub window_shortened: bool,
    pub rule: &'static str,
    /// Dati assenti o limiti, dichiarati invece di lasciare la pagina muta.
    pub missing: Vec<String>,
}

fn share(part: Money, total: Money) -> Option<Decimal> {
    if total.is_zero() {
        None
    } else {
        Some(Decimal::from(part.minor()) / Decimal::from(total.minor()))
    }
}

/// Input della scomposizione di un mese: la funzione pura avrebbe 8
/// argomenti (limite clippy: 7), quindi sono raggruppati in una struct.
pub struct DecomposeMonthInputs {
    pub month: NaiveDate,
    pub end: NaiveDate,
    pub net_start: Money,
    pub net_end: Money,
    pub savings: Money,
    pub market: Money,
    pub fx: Money,
    pub revaluations: Money,
}

/// Scompone un mese: `Δnet` e residuo dall'identità di scomposizione.
/// Funzione pura, senza accesso allo store: è qui che vive l'identità.
pub fn decompose_month(inputs: DecomposeMonthInputs) -> Result<EvolutionMonth, ApiError> {
    let DecomposeMonthInputs {
        month,
        end,
        net_start,
        net_end,
        savings,
        market,
        fx,
        revaluations,
    } = inputs;
    let delta_net = net_end.checked_sub(net_start)?;
    let residual = delta_net
        .checked_sub(savings)?
        .checked_sub(market)?
        .checked_sub(fx)?
        .checked_sub(revaluations)?;
    Ok(EvolutionMonth {
        month,
        end,
        savings,
        market,
        fx,
        revaluations,
        delta_net,
        residual,
        net_end,
        savings_share: share(savings, delta_net),
        market_share: share(market, delta_net),
        fx_share: share(fx, delta_net),
        revaluations_share: share(revaluations, delta_net),
    })
}

/// Effetto cambio sui saldi liquidi in valuta estera (B3): saldo di inizio
/// mese in valuta × (tasso fine mese − tasso inizio mese). Se un tasso
/// storico manca, la valuta è saltata e la riga va in `missing`.
fn liquid_fx_effect(
    store: &Store,
    start: NaiveDate,
    end: NaiveDate,
    base: Currency,
    missing: &mut Vec<String>,
) -> Result<Money, ApiError> {
    let mut effect = Money::zero(base);
    for row in store.balances(start)? {
        if row.kind != AccountKind::Asset || row.currency == base || row.balance.is_zero() {
            continue;
        }
        let start_rate = store.fx_at(row.currency, base, start)?;
        let end_rate = store.fx_at(row.currency, base, end)?;
        match (start_rate, end_rate) {
            (Some(start_rate), Some(end_rate)) => {
                let delta = row.balance.to_decimal() * (end_rate - start_rate);
                effect = effect.checked_add(Money::from_major(
                    delta,
                    base,
                    RoundingPolicy::HalfEven,
                )?)?;
            }
            _ => missing.push(format!(
                "Cambio {} → {} mancante: effetto cambio sulla liquidità non calcolato.",
                row.currency.code(),
                base.code()
            )),
        }
    }
    Ok(effect)
}

fn month_start(date: NaiveDate) -> Result<NaiveDate, ApiError> {
    NaiveDate::from_ymd_opt(date.year(), date.month(), 1)
        .ok_or_else(|| ApiError::Invalid("data".into()))
}

/// Costruisce l'evoluzione dalla serie storica del patrimonio netto.
/// Finestra: ultimi 24 mesi fino al mese di `as_of`, con punto iniziale =
/// fine mese precedente il primo mese mostrato (B6).
pub fn net_worth_evolution(
    store: &Store,
    as_of: NaiveDate,
    base: Currency,
) -> Result<NetWorthEvolution, ApiError> {
    let end_month = month_start(as_of)?;
    let window_start = end_month
        .checked_sub_months(Months::new(EVOLUTION_WINDOW_MONTHS - 1))
        .ok_or_else(|| ApiError::Invalid("finestra".into()))?;
    let history_start = window_start
        .checked_sub_months(Months::new(1))
        .ok_or_else(|| ApiError::Invalid("finestra".into()))?;
    let history_period = Period::new(history_start, as_of)?;
    let history: Vec<(NaiveDate, NetWorth)> = net_worth_history(store, history_period, base)?;

    // Baseline (B6): il primo fine mese con netto diverso da zero è il
    // saldo di apertura dell'archivio, non crescita: è il punto iniziale e
    // il primo mese mostrato è quello successivo. Nel golden §3 è il
    // 30/09/2026 (35.000 €); ottobre è il primo mese mostrato. Se il netto
    // è sempre zero, la baseline non esiste e si mostra il primo mese con
    // componenti non nulle (es. entrate = uscite).
    let baseline_idx = history
        .iter()
        .position(|(_, snapshot)| !snapshot.net.is_zero());

    let mut missing = Vec::new();
    let mut months = Vec::new();
    // Pietre miliari e massimo sulla serie dalla baseline in poi (il
    // superamento da zero al saldo di apertura non è una pietra miliare).
    let series_start = baseline_idx.unwrap_or(0);
    let mut milestones: Vec<EvolutionMilestone> = Vec::new();
    let mut crossed = [false; MILESTONE_THRESHOLDS_MAJOR.len()];
    let mut max_net = Money::zero(base);
    let mut max_on = as_of;
    let mut first_series_point = true;
    for (date, snapshot) in history.iter().skip(series_start) {
        if first_series_point || snapshot.net.minor() > max_net.minor() {
            max_net = snapshot.net;
            max_on = *date;
        }
        first_series_point = false;
    }
    for index in series_start..history.len().saturating_sub(1) {
        let (_, prev) = &history[index];
        let (end, cur) = &history[index + 1];
        for (threshold_index, threshold_major) in MILESTONE_THRESHOLDS_MAJOR.iter().enumerate() {
            if crossed[threshold_index] {
                continue;
            }
            let threshold = Money::from_minor(threshold_major * 100, base);
            if prev.net.minor() < threshold.minor() && cur.net.minor() >= threshold.minor() {
                crossed[threshold_index] = true;
                let month = month_start(*end)?;
                milestones.push(EvolutionMilestone {
                    threshold,
                    month,
                    reached_on: *end,
                    net: cur.net,
                });
            }
        }
    }

    let mut starting_net: Option<Money> = None;
    let mut ending_net = Money::zero(base);
    for window in history.windows(2) {
        let (prev_date, prev) = &window[0];
        let (end, cur) = &window[1];
        // Prima della baseline non c'è storia: nessun mese mostrato.
        if let Some(baseline) = baseline_idx {
            if *end <= history[baseline].0 {
                continue;
            }
        }
        let month = Period::month(end.year(), end.month())?;
        let month_first = month_start(*end)?;
        let savings = income_statement(store, month, base)?.net;
        let performance = performance_report(store, month_first, *end, base)?;
        let attribution = performance.attribution;
        if !attribution.taxes.is_zero() {
            missing.push(
                "Imposte valorizzate nell'attribuzione di performance: non scorporate, restano nel residuo."
                    .to_string(),
            );
        }
        let market = attribution
            .price_effect
            .checked_add(attribution.income)?
            .checked_sub(attribution.costs)?;
        let liquid_fx = liquid_fx_effect(store, *prev_date, *end, base, &mut missing)?;
        let fx = attribution.fx_effect.checked_add(liquid_fx)?;
        let revaluations = cur.other_assets.checked_sub(prev.other_assets)?;
        // Mesi senza dati: riga assente, non zero (B6).
        if prev.net.is_zero()
            && cur.net.is_zero()
            && savings.is_zero()
            && market.is_zero()
            && fx.is_zero()
            && revaluations.is_zero()
        {
            continue;
        }
        let row = decompose_month(DecomposeMonthInputs {
            month: month_first,
            end: *end,
            net_start: prev.net,
            net_end: cur.net,
            savings,
            market,
            fx,
            revaluations,
        })?;
        if starting_net.is_none() {
            starting_net = Some(prev.net);
        }
        ending_net = cur.net;
        months.push(row);
    }

    let starting_net = starting_net.unwrap_or_else(|| {
        history
            .last()
            .map(|(_, snapshot)| snapshot.net)
            .unwrap_or_else(|| Money::zero(base))
    });
    if months.is_empty() {
        ending_net = starting_net;
    }
    let zero = Money::zero(base);
    let mut totals = EvolutionTotals {
        savings: zero,
        market: zero,
        fx: zero,
        revaluations: zero,
        delta_net: zero,
        residual: zero,
        savings_share: None,
        market_share: None,
        fx_share: None,
        revaluations_share: None,
    };
    for row in &months {
        totals.savings = totals.savings.checked_add(row.savings)?;
        totals.market = totals.market.checked_add(row.market)?;
        totals.fx = totals.fx.checked_add(row.fx)?;
        totals.revaluations = totals.revaluations.checked_add(row.revaluations)?;
        totals.delta_net = totals.delta_net.checked_add(row.delta_net)?;
        totals.residual = totals.residual.checked_add(row.residual)?;
    }
    totals.savings_share = share(totals.savings, totals.delta_net);
    totals.market_share = share(totals.market, totals.delta_net);
    totals.fx_share = share(totals.fx, totals.delta_net);
    totals.revaluations_share = share(totals.revaluations, totals.delta_net);

    let total_change = ending_net.checked_sub(starting_net)?;
    let total_change_percent = if starting_net.is_zero() {
        None
    } else {
        Some(Decimal::from(total_change.minor()) / Decimal::from(starting_net.minor()))
    };
    let window_months = months.len() as u32;
    let window_shortened = window_months < EVOLUTION_WINDOW_MONTHS;
    if months.is_empty() {
        if baseline_idx.is_some() {
            missing.push(
                "Solo il saldo di apertura è presente: nessun mese completo da mostrare."
                    .to_string(),
            );
        } else {
            missing.push(EVOLUTION_EMPTY.to_string());
        }
    } else if window_shortened {
        missing.push(format!(
            "Finestra accorciata a {window_months} mesi: i mesi senza dati non sono mostrati."
        ));
    }
    Ok(NetWorthEvolution {
        as_of,
        base,
        starting_net,
        ending_net,
        total_change,
        total_change_percent,
        months,
        totals,
        milestones,
        max_net,
        max_on,
        window_months,
        window_shortened,
        rule: EVOLUTION_RULE,
        missing,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cifra_crypto::SecretKey;
    use cifra_domain::{
        Account, AssetValuation, CostMethod, EntrySource, EntryStatus, IncomeEvent,
        IncomeEventKind, JournalEntry, Lot, LotDisposal, Posting, PricePoint, Security,
        SecurityKind, ValuationKind,
    };
    use proptest::prelude::*;
    use std::str::FromStr;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn money(minor: i64) -> Money {
        Money::from_minor(minor, Currency::EUR)
    }

    fn entry(date: NaiveDate, memo: &str, mut postings: Vec<Posting>) -> JournalEntry {
        let id = cifra_domain::EntryId::new();
        for posting in &mut postings {
            posting.entry_id = id;
        }
        JournalEntry {
            id,
            booked_on: date,
            value_on: date,
            payee_id: None,
            memo: memo.into(),
            status: EntryStatus::Cleared,
            source: EntrySource::Manual,
            import_batch_id: None,
            postings,
        }
    }

    /// L'identità di scomposizione chiude per costruzione: il residuo è la
    /// differenza fra `Δnet` e componenti, le quote sono assenti solo con
    /// `Δnet = 0`.
    #[test]
    fn decompose_month_exposes_identity_and_residual() {
        let row = decompose_month(DecomposeMonthInputs {
            month: date(2026, 10, 1),
            end: date(2026, 10, 31),
            net_start: money(3_500_000),
            net_end: money(3_768_000),
            savings: money(150_000),
            market: money(88_000),
            fx: money(0),
            revaluations: money(30_000),
        })
        .unwrap();
        assert_eq!(row.delta_net.minor(), 268_000);
        assert_eq!(row.residual.minor(), 0);
        assert_eq!(row.net_end.minor(), 3_768_000);
        assert_eq!(
            row.savings_share,
            Some(Decimal::from(150_000) / Decimal::from(268_000))
        );
        // Con Δnet nullo le quote sono assenti, non zero (B5).
        let flat = decompose_month(DecomposeMonthInputs {
            month: date(2026, 10, 1),
            end: date(2026, 10, 31),
            net_start: money(1_000_000),
            net_end: money(1_000_000),
            savings: money(50_000),
            market: money(-50_000),
            fx: money(0),
            revaluations: money(0),
        })
        .unwrap();
        assert_eq!(flat.delta_net.minor(), 0);
        assert_eq!(flat.residual.minor(), 0);
        assert_eq!(flat.savings_share, None);
        assert_eq!(flat.market_share, None);
    }

    proptest! {
        #[test]
        fn decompose_month_identity_holds_for_any_amounts(
            net_start in -1_000_000_000i64..1_000_000_000i64,
            delta in -100_000_000i64..100_000_000i64,
            savings in -100_000_000i64..100_000_000i64,
            market in -100_000_000i64..100_000_000i64,
            fx in -100_000_000i64..100_000_000i64,
            revaluations in -100_000_000i64..100_000_000i64,
        ) {
            let net_end = net_start + delta;
            let row = decompose_month(DecomposeMonthInputs {
                month: date(2026, 10, 1),
                end: date(2026, 10, 31),
                net_start: money(net_start),
                net_end: money(net_end),
                savings: money(savings),
                market: money(market),
                fx: money(fx),
                revaluations: money(revaluations),
            })
            .unwrap();
            // Somma componenti + residuo = Δnet, sempre.
            let rebuilt = row.savings.minor() + row.market.minor() + row.fx.minor()
                + row.revaluations.minor() + row.residual.minor();
            prop_assert_eq!(rebuilt, row.delta_net.minor());
            prop_assert_eq!(row.delta_net.minor(), delta);
            if delta == 0 {
                prop_assert_eq!(row.savings_share, None);
                prop_assert_eq!(row.market_share, None);
            } else {
                prop_assert_eq!(
                    row.savings_share,
                    Some(Decimal::from(savings) / Decimal::from(delta))
                );
            }
        }
    }

    /// Fixture golden §3 della preparazione: archivio sintetico tutto in EUR.
    /// Liquidità, investito e altri beni seguono la tabella §3; i proventi
    /// sono `income_event` (senza scrittura di ricavo) e i costi 20/10/30 €
    /// sono incorporati nel percorso dei prezzi (B4): nel registro una
    /// commissione è una scrittura di spesa e rientrerebbe anche in
    /// risparmio, spostando il golden da 1.500 a 1.480 € a ottobre.
    fn golden_store() -> Store {
        let mut store = Store::in_memory(SecretKey::from_bytes([41_u8; 32])).unwrap();
        let bank = Account::new(
            AccountKind::Asset,
            "Conto corrente",
            Currency::EUR,
            date(2026, 1, 1),
        );
        let equity = Account::new(
            AccountKind::Equity,
            "Capitale iniziale",
            Currency::EUR,
            date(2026, 1, 1),
        );
        let salary = Account::new(
            AccountKind::Income,
            "Stipendio",
            Currency::EUR,
            date(2026, 1, 1),
        );
        let expenses = Account::new(
            AccountKind::Expense,
            "Spese",
            Currency::EUR,
            date(2026, 1, 1),
        );
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            date(2026, 1, 1),
        );
        for account in [&bank, &equity, &salary, &expenses, &broker] {
            store.insert_account(account).unwrap();
        }
        let security = Security::new("ETF mondo", SecurityKind::Etf, Currency::EUR);
        store.insert_security(&security).unwrap();

        // Apertura al 30/09/2026: liquidità 10.000, investito 20.000 (200
        // quote a 100), altri beni 5.000.
        store
            .insert_entry(
                &JournalEntry::transfer(
                    date(2026, 9, 30),
                    bank.id,
                    equity.id,
                    money(1_000_000),
                    "Capitale iniziale",
                )
                .unwrap(),
            )
            .unwrap();
        store
            .insert_lot(&Lot::new(
                security.id,
                broker.id,
                Decimal::from(200),
                Decimal::from(100),
                Currency::EUR,
                date(2026, 9, 30),
            ))
            .unwrap();
        store
            .insert_valuation(&AssetValuation::new(
                ValuationKind::Other,
                "Altri beni",
                date(2026, 9, 30),
                money(500_000),
            ))
            .unwrap();

        // Stipendi e spese: ott 4.000/2.500, nov 4.200/2.700, dic 4.000/3.000.
        for (month, income, expense) in [
            (10, 400_000, 250_000),
            (11, 420_000, 270_000),
            (12, 400_000, 300_000),
        ] {
            store
                .insert_entry(
                    &JournalEntry::transfer(
                        date(2026, month, 5),
                        bank.id,
                        salary.id,
                        money(income),
                        "Stipendio",
                    )
                    .unwrap(),
                )
                .unwrap();
            store
                .insert_entry(
                    &JournalEntry::transfer(
                        date(2026, month, 10),
                        bank.id,
                        expenses.id,
                        money(-expense),
                        "Spese",
                    )
                    .unwrap(),
                )
                .unwrap();
        }

        // Ottobre: versamento 1.000 in investito (10 quote a 100).
        let buy = entry(
            date(2026, 10, 15),
            "Versamento in investito",
            vec![
                Posting::new(cifra_domain::EntryId::new(), broker.id, money(100_000))
                    .with_security(Decimal::from(10), Decimal::from(100), None),
                Posting::new(cifra_domain::EntryId::new(), bank.id, money(-100_000)),
            ],
        );
        store.insert_entry(&buy).unwrap();
        let mut buy_lot = Lot::new(
            security.id,
            broker.id,
            Decimal::from(10),
            Decimal::from(100),
            Currency::EUR,
            date(2026, 10, 15),
        );
        buy_lot.fees = Money::zero(Currency::EUR);
        store.insert_lot(&buy_lot).unwrap();
        // Novembre: disinvestimento 500 (5 quote a 100).
        let sell = entry(
            date(2026, 11, 15),
            "Disinvestimento",
            vec![
                Posting::new(cifra_domain::EntryId::new(), broker.id, money(-50_000))
                    .with_security(Decimal::from(5), Decimal::from(100), None),
                Posting::new(cifra_domain::EntryId::new(), bank.id, money(50_000)),
            ],
        );
        store.insert_entry(&sell).unwrap();
        let opening_lot = store
            .lots(Some(security.id))
            .unwrap()
            .into_iter()
            .find(|lot| lot.acquired_on == date(2026, 9, 30))
            .unwrap();
        store
            .insert_disposal(&LotDisposal {
                id: uuid::Uuid::now_v7(),
                lot_id: opening_lot.id,
                entry_id: Some(sell.id),
                qty: Decimal::from(5),
                proceeds: money(50_000),
                method: CostMethod::Fifo,
                disposed_on: date(2026, 11, 15),
            })
            .unwrap();

        // Proventi: dividendi 100 a ottobre, 50 a novembre, 0 a dicembre.
        for (day, month, gross) in [(20, 10, 10_000), (20, 11, 5_000)] {
            store
                .insert_income_event(&IncomeEvent {
                    id: uuid::Uuid::now_v7(),
                    security_id: Some(security.id),
                    account_id: broker.id,
                    entry_id: None,
                    kind: IncomeEventKind::Dividend,
                    paid_on: date(2026, month, day),
                    gross: money(gross),
                    memo: "Dividendo".into(),
                })
                .unwrap();
        }

        // Prezzi di fine mese: 100 al 30/09; poi 21.880/210, 21.020/205 e
        // 22.190/205 quote (costi incorporati nel prezzo, B4).
        for (month, day, price) in [
            (9, 30, "100"),
            (10, 31, "104.19047619047619"),
            (11, 30, "102.53658536585366"),
            (12, 31, "108.24390243902439"),
        ] {
            store
                .upsert_price(&PricePoint {
                    security_id: security.id,
                    on: date(2026, month, day),
                    value: Decimal::from_str(price).unwrap(),
                    currency: Currency::EUR,
                    source: "manuale".into(),
                    fetched_at: None,
                })
                .unwrap();
        }
        // Altri beni: 5.300 a ottobre, 5.200 a novembre e dicembre.
        for (month, day, value) in [(10, 31, 530_000), (11, 30, 520_000), (12, 31, 520_000)] {
            store
                .insert_valuation(&AssetValuation::new(
                    ValuationKind::Other,
                    "Altri beni",
                    date(2026, month, day),
                    money(value),
                ))
                .unwrap();
        }
        store
    }

    #[test]
    fn evolution_matches_golden_example_section_3() {
        let store = golden_store();
        let report = net_worth_evolution(&store, date(2026, 12, 31), Currency::EUR).unwrap();
        assert_eq!(report.starting_net.minor(), 3_500_000);
        assert_eq!(report.ending_net.minor(), 4_089_000);
        assert_eq!(report.total_change.minor(), 589_000);
        assert_eq!(
            report.total_change_percent,
            Some(Decimal::from(589_000) / Decimal::from(3_500_000))
        );
        assert_eq!(report.window_months, 3);
        assert!(report.window_shortened);
        assert_eq!(report.months.len(), 3);
        // Ottobre, novembre, dicembre: valori della tabella §3.
        let expected = [
            ("2026-10", 150_000, 88_000, 0, 30_000, 268_000, 3_768_000),
            ("2026-11", 150_000, -36_000, 0, -10_000, 104_000, 3_872_000),
            ("2026-12", 100_000, 117_000, 0, 0, 217_000, 4_089_000),
        ];
        for (row, (month, savings, market, fx, revaluations, delta, net)) in
            report.months.iter().zip(expected)
        {
            assert_eq!(row.month.format("%Y-%m").to_string(), month, "mese {month}");
            assert_eq!(row.savings.minor(), savings, "risparmio {month}");
            assert_eq!(row.market.minor(), market, "mercato {month}");
            assert_eq!(row.fx.minor(), fx, "cambio {month}");
            assert_eq!(
                row.revaluations.minor(),
                revaluations,
                "rivalutazioni {month}"
            );
            assert_eq!(row.delta_net.minor(), delta, "Δnet {month}");
            assert_eq!(row.net_end.minor(), net, "netto {month}");
            assert_eq!(row.residual.minor(), 0, "residuo {month}");
        }
        let totals = &report.totals;
        assert_eq!(totals.savings.minor(), 400_000);
        assert_eq!(totals.market.minor(), 169_000);
        assert_eq!(totals.fx.minor(), 0);
        assert_eq!(totals.revaluations.minor(), 20_000);
        assert_eq!(totals.delta_net.minor(), 589_000);
        assert_eq!(totals.residual.minor(), 0);
        // Pietre miliari: solo 40.000 €, superata in dicembre; massimo storico
        // 40.890 € al 31/12/2026.
        assert_eq!(report.milestones.len(), 1);
        assert_eq!(report.milestones[0].threshold.minor(), 4_000_000);
        assert_eq!(
            report.milestones[0].month.format("%Y-%m").to_string(),
            "2026-12"
        );
        assert_eq!(report.milestones[0].reached_on, date(2026, 12, 31));
        assert_eq!(report.milestones[0].net.minor(), 4_089_000);
        assert_eq!(report.max_net.minor(), 4_089_000);
        assert_eq!(report.max_on, date(2026, 12, 31));
        assert!(report.rule.contains("residuo"));
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains("Finestra accorciata")));
    }

    #[test]
    fn empty_archive_has_empty_evolution() {
        let store = Store::in_memory(SecretKey::from_bytes([42_u8; 32])).unwrap();
        let report = net_worth_evolution(&store, date(2026, 12, 31), Currency::EUR).unwrap();
        assert!(report.months.is_empty());
        assert_eq!(report.window_months, 0);
        assert!(report.window_shortened);
        assert_eq!(report.starting_net.minor(), 0);
        assert_eq!(report.ending_net.minor(), 0);
        assert_eq!(report.total_change.minor(), 0);
        assert_eq!(report.total_change_percent, None);
        assert!(report.milestones.is_empty());
        assert!(report
            .missing
            .iter()
            .any(|line| line.contains(EVOLUTION_EMPTY)));
    }

    /// Effetto cambio sulla liquidità in valuta estera (B3): 1.000 USD fermi,
    /// tasso USD→EUR da 1,00 a 1,10: +100 € di cambio, residuo zero.
    #[test]
    fn liquid_fx_effect_uses_opening_balance() {
        use cifra_domain::FxPoint;
        let mut store = Store::in_memory(SecretKey::from_bytes([43_u8; 32])).unwrap();
        let bank = Account::new(
            AccountKind::Asset,
            "Conto USD",
            Currency::USD,
            date(2026, 1, 1),
        );
        let equity = Account::new(
            AccountKind::Equity,
            "Capitale iniziale",
            Currency::USD,
            date(2026, 1, 1),
        );
        store.insert_account(&bank).unwrap();
        store.insert_account(&equity).unwrap();
        store
            .insert_entry(
                &JournalEntry::transfer(
                    date(2026, 9, 30),
                    bank.id,
                    equity.id,
                    Money::from_minor(100_000, Currency::USD),
                    "Capitale iniziale",
                )
                .unwrap(),
            )
            .unwrap();
        for (month, day, rate) in [(9, 30, "1"), (10, 31, "1.1")] {
            store
                .upsert_fx(&FxPoint {
                    on: date(2026, month, day),
                    base: Currency::USD,
                    quote: Currency::EUR,
                    value: Decimal::from_str(rate).unwrap(),
                    source: "manuale".into(),
                })
                .unwrap();
        }
        let report = net_worth_evolution(&store, date(2026, 10, 31), Currency::EUR).unwrap();
        assert_eq!(report.months.len(), 1);
        let october = &report.months[0];
        assert_eq!(october.savings.minor(), 0);
        assert_eq!(october.market.minor(), 0);
        assert_eq!(october.fx.minor(), 10_000);
        assert_eq!(october.delta_net.minor(), 10_000);
        assert_eq!(october.residual.minor(), 0);
        assert_eq!(october.net_end.minor(), 110_000);
    }
}
