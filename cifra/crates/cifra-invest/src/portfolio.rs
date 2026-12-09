//! Portafoglio: posizioni, valore di mercato, P/L latente e pesi.
//!
//! Il valore di mercato usa il prezzo più recente **alla data** richiesta; se il
//! prezzo manca si usa il costo e la posizione lo dichiara (`priced = false`).

use chrono::NaiveDate;
use cifra_domain::{Period, SecurityKind};
use cifra_money::{Currency, Money, MoneyError, RoundingPolicy};
use cifra_store::{SecurityMovement, Store, StoreError};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;

/// Errori di costruzione del portafoglio.
#[derive(Debug, Error)]
pub enum PortfolioError {
    #[error("dati: {0}")]
    Store(#[from] StoreError),
    #[error("importo: {0}")]
    Money(#[from] MoneyError),
    #[error("analisi: {0}")]
    Analysis(#[from] super::analysis::AnalysisError),
    #[error("cambio mancante {0}→{1} al {2}")]
    MissingFx(String, String, NaiveDate),
    #[error("benchmark non trovato")]
    BenchmarkNotFound,
    #[error("benchmark senza una quotazione entro il {0}")]
    BenchmarkMissingPoint(NaiveDate),
    #[error("periodo non valido")]
    InvalidPeriod,
}

/// Posizione su uno strumento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Position {
    pub security_id: cifra_domain::SecurityId,
    pub name: String,
    pub kind: SecurityKind,
    pub currency: Currency,
    pub quantity: Decimal,
    pub average_cost: Decimal,
    pub cost: Money,
    pub price: Decimal,
    pub market_value: Money,
    pub unrealized_gain: Money,
    pub weight: Decimal,
    /// False se la valutazione usa il costo perché manca un prezzo.
    pub priced: bool,
    pub price_on: Option<NaiveDate>,
}

/// Impatto dei costi sulla giacenza media: `costi / giacenza media`.
///
/// Con una giacenza non positiva non esiste un denominatore valido e il
/// risultato resta `None`; nessun valore viene inventato.
pub fn cost_impact(fees: Money, average_balance: Money) -> Option<Decimal> {
    if average_balance.minor() > 0 {
        Some(Decimal::from(fees.minor()) / Decimal::from(average_balance.minor()))
    } else {
        None
    }
}

/// Riepilogo del portafoglio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortfolioSummary {
    pub as_of: NaiveDate,
    pub base: Currency,
    pub positions: Vec<Position>,
    pub total_value: Money,
    pub total_cost: Money,
    pub unrealized_gain: Money,
    pub realized_gain: Money,
}

/// Rendimento del portafoglio in un periodo, calcolato con Modified Dietz.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeriodPerformance {
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub start_value: Money,
    pub end_value: Money,
    /// Flussi esterni netti: acquisti positivi (versamenti), vendite negative.
    pub net_flows: Money,
    /// Dividendi e cedole collegati a strumenti, convertiti nella valuta base.
    pub income: Money,
    /// Commissioni delle operazioni titoli registrate nello stesso periodo.
    pub fees: Money,
    pub realized_gain: Money,
    /// None quando il capitale iniziale non è positivo: nessun valore inventato.
    pub return_rate: Option<Decimal>,
    /// Modified Dietz al lordo delle commissioni.
    pub gross_return: Option<Decimal>,
    /// Time-weighted return del periodo (già concatenato, non annualizzato).
    pub twr: Option<Decimal>,
    pub twr_annualized: Option<Decimal>,
    /// Money-weighted return annualizzato (XIRR).
    pub mwr: Option<Decimal>,
    /// Lo stesso MWR riportato al periodo, non annualizzato.
    pub mwr_period: Option<Decimal>,
    /// MWRR lordo annualizzato: è il rendimento da confrontare con i costi.
    pub mwr_gross: Option<Decimal>,
    /// MWRR lordo riportato al periodo, non annualizzato.
    pub mwr_gross_period: Option<Decimal>,
    /// Rendimento netto additivo: MWRR lordo − impatto dei costi espliciti.
    /// Usa la stessa giacenza media del MWRR, come nella raccomandazione Consob.
    pub net_return: Option<Decimal>,
    /// Netto riportato al periodo, per i trimestri.
    pub net_return_period: Option<Decimal>,
    /// Saldo medio ponderato per i flussi (denominatore del MWRR), non una
    /// semplice media dei saldi di fine mese.
    pub average_balance: Money,
    /// Inflazione del periodo dai numeri indice disponibili.
    pub inflation: Option<Decimal>,
    pub real_return: Option<Decimal>,
    /// Rendimento reale calcolato sul netto additivo.
    pub real_return_net: Option<Decimal>,
    /// Commissioni / giacenza media.
    pub cost_impact: Option<Decimal>,
}

/// Confronto del portafoglio con un indice importato, replicato con gli
/// stessi flussi del portafoglio e valutato nella valuta base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BenchmarkComparison {
    pub benchmark_id: uuid::Uuid,
    pub name: String,
    pub currency: Currency,
    pub benchmark_start_value: Money,
    pub benchmark_end_value: Money,
    pub benchmark_return: Option<Decimal>,
    pub portfolio: PeriodPerformance,
    pub difference: Option<Decimal>,
}

pub(crate) fn to_base(
    store: &Store,
    amount: Money,
    base: Currency,
    on: NaiveDate,
) -> Result<Money, PortfolioError> {
    if amount.currency() == base {
        return Ok(amount);
    }
    let rate = store.fx_at(amount.currency(), base, on)?.ok_or_else(|| {
        PortfolioError::MissingFx(
            amount.currency().code().to_string(),
            base.code().to_string(),
            on,
        )
    })?;
    Ok(cifra_domain::convert(
        amount,
        rate,
        base,
        RoundingPolicy::HalfEven,
    )?)
}

/// Ricavo lordo di un movimento titoli. Quantità e prezzo sono quelli
/// originali, quindi il valore non dipende dal metodo di scarico dei lotti.
fn movement_gross(movement: &SecurityMovement) -> Result<Money, PortfolioError> {
    Ok(Money::from_major(
        movement.quantity * movement.unit_price,
        movement.amount.currency(),
        RoundingPolicy::HalfEven,
    )?)
}

/// Plusvalenza/minusvalenza realizzata da vendite fino alla data, al lordo di
/// imposte e commissioni. Le commissioni sono una spesa separata.
fn realized_gain(store: &Store, as_of: NaiveDate, base: Currency) -> Result<Money, PortfolioError> {
    let mut total = Money::zero(base);
    for movement in store.security_movements(Some(as_of))? {
        if movement.amount.minor() >= 0 {
            continue;
        }
        let gain = movement_gross(&movement)?.checked_add(movement.amount)?;
        total = total.checked_add(to_base(store, gain, base, movement.on)?)?;
    }
    Ok(total)
}

/// Costruisce le posizioni raggruppando i lotti per strumento.
pub fn portfolio(
    store: &Store,
    as_of: NaiveDate,
    base: Currency,
) -> Result<PortfolioSummary, PortfolioError> {
    let securities = store.securities()?;
    let disposals = store.disposals()?;
    let splits = store.lot_splits()?;
    let transfers = store.lot_transfers()?;
    let mut by_security: BTreeMap<
        cifra_domain::SecurityId,
        (Decimal, Decimal, Currency, String, SecurityKind),
    > = BTreeMap::new();

    for lot in store.lots(None)? {
        if lot.acquired_on > as_of {
            continue;
        }
        // Il lotto di destinazione conserva la data di acquisizione originaria
        // per la durata fiscale, ma non esiste nel portafoglio prima del
        // trasferimento: senza questo filtro un trasferimento parziale
        // conterebbe due volte la stessa posizione.
        let transferred_in_on = transfers
            .iter()
            .filter(|transfer| transfer.to_lot_id == lot.id)
            .map(|transfer| transfer.on)
            .min();
        if transferred_in_on.is_some_and(|on| on > as_of) {
            continue;
        }
        let Some(security) = securities.iter().find(|item| item.id == lot.security_id) else {
            continue;
        };
        let quantity = lot.qty_open_at_with_events(as_of, &disposals, &splits, &transfers);
        if quantity <= Decimal::ZERO {
            continue;
        }
        let entry = by_security.entry(lot.security_id).or_insert_with(|| {
            (
                Decimal::ZERO,
                Decimal::ZERO,
                security.currency,
                security.name.clone(),
                security.kind,
            )
        });
        entry.0 += quantity;
        entry.1 += quantity * lot.unit_cost_at(as_of, &splits);
    }

    let mut positions = Vec::new();
    let mut total_value = Money::zero(base);
    let mut total_cost = Money::zero(base);

    for (security_id, (quantity, cost_decimal, currency, name, kind)) in by_security {
        if quantity.is_zero() {
            continue;
        }
        let latest = store.price_at(security_id, as_of)?;
        // Il PMC della banca può cambiare a ogni chiusura annuale anche senza
        // movimenti: il costo di riferimento più recente ha precedenza sul
        // costo dei lotti. Il prezzo di mercato resta indipendente.
        let cost_reference = store.cost_at(security_id, as_of)?;
        let (cost_decimal, average_cost) = match &cost_reference {
            Some(point) => (quantity * point.value, point.value),
            None => (
                cost_decimal,
                if quantity.is_zero() {
                    Decimal::ZERO
                } else {
                    cost_decimal / quantity
                },
            ),
        };
        let (price, priced, price_on) = match &latest {
            Some(point) => (point.value, true, Some(point.on)),
            None => {
                let average = if quantity.is_zero() {
                    Decimal::ZERO
                } else {
                    cost_decimal / quantity
                };
                (average, false, None)
            }
        };
        let cost = Money::from_major(cost_decimal, currency, RoundingPolicy::HalfEven)?;
        let market_value = Money::from_major(
            quantity * price,
            latest
                .as_ref()
                .map(|point| point.currency)
                .unwrap_or(currency),
            RoundingPolicy::HalfEven,
        )?;
        let cost_base = to_base(store, cost, base, as_of)?;
        let value_base = to_base(store, market_value, base, as_of)?;
        let gain = value_base.checked_sub(cost_base)?;
        total_value = total_value.checked_add(value_base)?;
        total_cost = total_cost.checked_add(cost_base)?;
        positions.push(Position {
            security_id,
            name,
            kind,
            currency: market_value.currency(),
            quantity,
            average_cost,
            cost: cost_base,
            price,
            market_value: value_base,
            unrealized_gain: gain,
            weight: Decimal::ZERO,
            priced,
            price_on,
        });
    }

    for position in &mut positions {
        position.weight = if total_value.is_zero() {
            Decimal::ZERO
        } else {
            Decimal::from(position.market_value.minor()) / Decimal::from(total_value.minor())
        };
    }
    positions.sort_by_key(|item| std::cmp::Reverse(item.market_value.minor()));

    let unrealized_gain = total_value.checked_sub(total_cost)?;
    let realized_gain = realized_gain(store, as_of, base)?;
    Ok(PortfolioSummary {
        as_of,
        base,
        positions,
        total_value,
        total_cost,
        unrealized_gain,
        realized_gain,
    })
}

/// Limite di righe del registro: oltre, le righe restano ordinate per valore e
/// il motore dichiara quante posizioni sono fuori dalla tavola.
pub const PORTFOLIO_LIMIT: usize = 100;

/// Dichiarazione di registro vuoto.
pub const PORTFOLIO_EMPTY_ARCHIVE: &str = "Nessuna posizione registrata: il registro è vuoto.";

/// Dichiarazione di filtri che non selezionano nulla.
pub const PORTFOLIO_EMPTY_FILTERS: &str = "Nessuna posizione corrisponde ai filtri scelti.";

/// Regola del registro, mostrata sotto la tavola.
pub const PORTFOLIO_RULE: &str = "Valore al prezzo più recente alla data, costo al PMC del conto quando presente e al costo dei lotti altrimenti. Il realizzato del registro è ricavo meno costo dei lotti scaricati, per lotto e al lordo di imposte e commissioni, e comprende le posizioni chiuse: è una definizione diversa dal realizzato dei movimenti usato nel resto del motore, e i due valori possono differire. I pesi sono sul valore filtrato, il registro si ferma a cento righe. Nessun valore è calcolato nell'interfaccia.";

/// Quota di uno strumento in un conto titoli alla data del registro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortfolioLineAccount {
    pub id: String,
    pub name: String,
    pub quantity: Decimal,
}

/// Riga del registro: strumento, conti che lo detengono, valore e P/L.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortfolioLine {
    pub security_id: cifra_domain::SecurityId,
    pub name: String,
    pub kind: SecurityKind,
    pub currency: Currency,
    pub accounts: Vec<PortfolioLineAccount>,
    pub quantity: Decimal,
    pub average_cost: Decimal,
    pub price: Decimal,
    pub cost: Money,
    pub market_value: Money,
    pub unrealized_gain: Money,
    pub realized_gain: Money,
    pub weight: Decimal,
    pub priced: bool,
    pub price_on: Option<NaiveDate>,
}

/// Filtri del registro. Nessuno è obbligatorio.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PortfolioFilter {
    pub account: Option<cifra_domain::AccountId>,
    pub kind: Option<SecurityKind>,
    pub currency: Option<Currency>,
}

impl PortfolioFilter {
    pub fn is_active(&self) -> bool {
        self.account.is_some() || self.kind.is_some() || self.currency.is_some()
    }
}

/// Registro del portafoglio: righe, totali, scelte disponibili per i filtri e
/// dichiarazioni di stato. I conteggi e le selezioni sono del motore.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortfolioRegister {
    pub as_of: NaiveDate,
    pub base: Currency,
    pub lines: Vec<PortfolioLine>,
    /// Conti che detengono almeno una quota, in ordine di nome.
    pub accounts: Vec<(String, String)>,
    pub kinds: Vec<SecurityKind>,
    pub currencies: Vec<Currency>,
    pub total_value: Money,
    pub total_cost: Money,
    pub unrealized_gain: Money,
    pub realized_gain: Money,
    /// Posizioni che rispettano i filtri, comprese quelle oltre il limite.
    pub matching: usize,
    pub limit: usize,
    pub truncated: bool,
    pub empty: Option<&'static str>,
}

/// Costruisce il registro del portafoglio alla data, con i filtri applicati dal
/// motore. Con un filtro per conto le quote, il valore e il costo sono quelli
/// di quel conto; il realizzato comprende solo gli scarichi dei suoi lotti.
pub fn portfolio_register(
    store: &Store,
    as_of: NaiveDate,
    base: Currency,
    filter: PortfolioFilter,
) -> Result<PortfolioRegister, PortfolioError> {
    let summary = portfolio(store, as_of, base)?;
    let securities = store.securities()?;
    let account_rows = store.accounts()?;
    let disposals = store.disposals()?;
    let splits = store.lot_splits()?;
    let transfers = store.lot_transfers()?;
    let lots = store.lots(None)?;

    let security_of = |id: cifra_domain::SecurityId| securities.iter().find(|item| item.id == id);
    let kind_of = |id: cifra_domain::SecurityId| security_of(id).map(|item| item.kind);
    let currency_of = |id: cifra_domain::SecurityId| security_of(id).map(|item| item.currency);

    // Quote aperte per (strumento, conto): servono ai filtri e alla scheda
    // dei conti che detengono lo strumento.
    let mut shares: BTreeMap<(cifra_domain::SecurityId, cifra_domain::AccountId), Decimal> =
        BTreeMap::new();
    for lot in &lots {
        if lot.acquired_on > as_of {
            continue;
        }
        let transferred_in_on = transfers
            .iter()
            .filter(|transfer| transfer.to_lot_id == lot.id)
            .map(|transfer| transfer.on)
            .min();
        if transferred_in_on.is_some_and(|on| on > as_of) {
            continue;
        }
        let quantity = lot.qty_open_at_with_events(as_of, &disposals, &splits, &transfers);
        if quantity <= Decimal::ZERO {
            continue;
        }
        *shares
            .entry((lot.security_id, lot.account_id))
            .or_insert(Decimal::ZERO) += quantity;
    }

    // Scelte offerte dai filtri: solo ciò che ha una quota aperta.
    let mut accounts: Vec<(String, String)> = Vec::new();
    let mut kinds: Vec<SecurityKind> = Vec::new();
    let mut currencies: Vec<Currency> = Vec::new();
    for (security_id, account_id) in shares.keys() {
        if let Some(account) = account_rows.iter().find(|item| item.id == *account_id) {
            let entry = (account.id.0.to_string(), account.name.clone());
            if !accounts.iter().any(|item| item.0 == entry.0) {
                accounts.push(entry);
            }
        }
        if let Some(kind) = kind_of(*security_id) {
            if !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }
        if let Some(currency) = currency_of(*security_id) {
            if !currencies.contains(&currency) {
                currencies.push(currency);
            }
        }
    }
    accounts.sort_by(|a, b| a.1.cmp(&b.1));
    kinds.sort_by_key(|kind| format!("{kind:?}"));
    currencies.sort_by(|a, b| a.code().cmp(b.code()));

    let mut filtered_shares: BTreeMap<
        cifra_domain::SecurityId,
        Vec<(cifra_domain::AccountId, Decimal)>,
    > = BTreeMap::new();
    for ((security_id, account_id), quantity) in &shares {
        if filter.account.is_some_and(|account| account != *account_id) {
            continue;
        }
        if filter
            .kind
            .is_some_and(|kind| kind_of(*security_id) != Some(kind))
        {
            continue;
        }
        if filter
            .currency
            .is_some_and(|currency| currency_of(*security_id) != Some(currency))
        {
            continue;
        }
        filtered_shares
            .entry(*security_id)
            .or_default()
            .push((*account_id, *quantity));
    }

    // Realizzato per strumento e complessivo: ricavo meno costo del lotto
    // scaricato, al lordo di imposte e commissioni. Comprende le posizioni
    // chiuse, che non hanno una riga ma restano nel totale.
    let mut realized_by_security: BTreeMap<cifra_domain::SecurityId, Money> = BTreeMap::new();
    let mut realized_gain = Money::zero(base);
    for disposal in &disposals {
        if disposal.disposed_on > as_of {
            continue;
        }
        let Some(lot) = lots.iter().find(|item| item.id == disposal.lot_id) else {
            continue;
        };
        if filter
            .account
            .is_some_and(|account| account != lot.account_id)
        {
            continue;
        }
        if filter
            .kind
            .is_some_and(|kind| kind_of(lot.security_id) != Some(kind))
        {
            continue;
        }
        if filter
            .currency
            .is_some_and(|currency| currency_of(lot.security_id) != Some(currency))
        {
            continue;
        }
        let cost = Money::from_major(
            disposal.qty * lot.unit_cost_at(disposal.disposed_on, &splits),
            disposal.proceeds.currency(),
            RoundingPolicy::HalfEven,
        )?;
        let gain = disposal.proceeds.checked_sub(cost)?;
        let gain = to_base(store, gain, base, disposal.disposed_on)?;
        realized_gain = realized_gain.checked_add(gain)?;
        let entry = realized_by_security
            .entry(lot.security_id)
            .or_insert_with(|| Money::zero(base));
        *entry = entry.checked_add(gain)?;
    }

    let mut lines: Vec<PortfolioLine> = Vec::new();
    for position in &summary.positions {
        let Some(pairs) = filtered_shares.get(&position.security_id) else {
            continue;
        };
        let account_quantity: Decimal = pairs.iter().map(|(_, quantity)| *quantity).sum();
        if account_quantity <= Decimal::ZERO {
            continue;
        }
        // Con il filtro per conto la riga è la quota di quel conto: valore e
        // costo vengono ripartiti in proporzione, con lo stesso prezzo e PMC.
        let ratio = if filter.account.is_some() && !position.quantity.is_zero() {
            account_quantity / position.quantity
        } else {
            Decimal::ONE
        };
        let quantity = if filter.account.is_some() {
            account_quantity
        } else {
            position.quantity
        };
        let cost_minor = (Decimal::from(position.cost.minor()) * ratio)
            .round()
            .to_i64()
            .unwrap_or(position.cost.minor());
        let value_minor = (Decimal::from(position.market_value.minor()) * ratio)
            .round()
            .to_i64()
            .unwrap_or(position.market_value.minor());
        let cost = Money::from_minor(cost_minor, position.cost.currency());
        let market_value = Money::from_minor(value_minor, position.market_value.currency());
        let line_accounts = pairs
            .iter()
            .filter_map(|(account_id, quantity)| {
                account_rows
                    .iter()
                    .find(|item| item.id == *account_id)
                    .map(|account| PortfolioLineAccount {
                        id: account.id.0.to_string(),
                        name: account.name.clone(),
                        quantity: *quantity,
                    })
            })
            .collect::<Vec<_>>();
        lines.push(PortfolioLine {
            security_id: position.security_id,
            name: position.name.clone(),
            kind: position.kind,
            currency: position.currency,
            accounts: line_accounts,
            quantity,
            average_cost: position.average_cost,
            price: position.price,
            cost,
            market_value,
            unrealized_gain: market_value.checked_sub(cost)?,
            realized_gain: realized_by_security
                .get(&position.security_id)
                .copied()
                .unwrap_or_else(|| Money::zero(base)),
            weight: Decimal::ZERO,
            priced: position.priced,
            price_on: position.price_on,
        });
    }

    lines.sort_by(|a, b| {
        b.market_value
            .minor()
            .cmp(&a.market_value.minor())
            .then(a.name.cmp(&b.name))
    });
    let mut total_value = Money::zero(base);
    let mut total_cost = Money::zero(base);
    for line in &lines {
        total_value = total_value.checked_add(line.market_value)?;
        total_cost = total_cost.checked_add(line.cost)?;
    }
    for line in &mut lines {
        line.weight = if total_value.minor() == 0 {
            Decimal::ZERO
        } else {
            Decimal::from(line.market_value.minor()) / Decimal::from(total_value.minor())
        };
    }

    let matching = lines.len();
    let truncated = matching > PORTFOLIO_LIMIT;
    lines.truncate(PORTFOLIO_LIMIT);
    let empty = if matching == 0 {
        Some(if filter.is_active() {
            PORTFOLIO_EMPTY_FILTERS
        } else {
            PORTFOLIO_EMPTY_ARCHIVE
        })
    } else {
        None
    };

    Ok(PortfolioRegister {
        as_of,
        base,
        lines,
        accounts,
        kinds,
        currencies,
        total_value,
        total_cost,
        unrealized_gain: total_value.checked_sub(total_cost)?,
        realized_gain,
        matching,
        limit: PORTFOLIO_LIMIT,
        truncated,
        empty,
    })
}

/// Rendimento del periodo con Modified Dietz. **Perimetro: solo titoli.** Il
/// valore iniziale e finale comprende esclusivamente i lotti aperti alla data;
/// la liquidità e gli altri beni restano fuori. I flussi esterni sono gli
/// acquisti (versamenti) e le vendite (prelievi) di titoli, al netto delle
/// commissioni; una posizione chiusa contribuisce con il ricavo della vendita,
/// senza un valore finale inventato. Split e trasferimenti tra conti titoli
/// cambiano quantità e costo dei lotti ma non creano flussi: non sono
/// conferimenti né prelievi. Una permuta non è un flusso esterno: le due gambe
/// contrapposte si compensano e restano fuori dal calcolo; la sua commissione è
/// un costo e riduce il valore finale. I dividendi e le cedole collegati a
/// strumenti sono aggiunti al valore finale come proventi del periodo; le
/// imposte restano fuori perché non esiste ancora una regola fiscale verificata.
/// TWR e MWR usano gli stessi flussi e lo stesso perimetro.
pub fn period_performance(
    store: &Store,
    period: Period,
    base: Currency,
) -> Result<PeriodPerformance, PortfolioError> {
    let start_before = period.start.pred_opt().unwrap_or(period.start);
    let start_summary = portfolio(store, start_before, base)?;
    let end_summary = portfolio(store, period.end, base)?;
    let movements = store.security_movements(Some(period.end))?;
    let period_movements = movements
        .iter()
        .filter(|movement| movement.on >= period.start)
        .collect::<Vec<_>>();
    let swap_entries = swap_entry_ids(&period_movements);
    let mut net_flows = Money::zero(base);
    let mut fees = Money::zero(base);
    let mut swap_fees = Money::zero(base);
    let mut realized = Money::zero(base);
    let mut flows = Vec::new();
    let mut gross_flows = Vec::new();
    let mut flows_by_date: BTreeMap<NaiveDate, Money> = BTreeMap::new();
    let mut fee_entries = BTreeSet::new();
    for movement in period_movements {
        let gross = movement_gross(movement)?;
        let fee = if movement.fees.minor() != 0 && fee_entries.insert(movement.entry_id) {
            movement.fees
        } else {
            Money::zero(movement.fees.currency())
        };
        if fee.minor() != 0 {
            let fee_base = to_base(store, fee, base, movement.on)?;
            fees = fees.checked_add(fee_base)?;
            if swap_entries.contains(&movement.entry_id) {
                swap_fees = swap_fees.checked_add(fee_base)?;
            }
        }
        if movement.amount.minor() < 0 {
            let gain = gross.checked_add(movement.amount)?;
            realized = realized.checked_add(to_base(store, gain, base, movement.on)?)?;
        }
        if swap_entries.contains(&movement.entry_id) {
            // La permuta cede e acquista senza passare dalla liquidità: non è
            // un conferimento né un prelievo dal perimetro titoli.
            continue;
        }
        let flow = if movement.amount.minor() > 0 {
            gross.checked_add(fee)?
        } else {
            gross.checked_sub(fee)?
        };
        let flow = if movement.amount.minor() > 0 {
            to_base(store, flow, base, movement.on)?
        } else {
            to_base(store, flow, base, movement.on)?.checked_neg()?
        };
        net_flows = net_flows.checked_add(flow)?;
        flows.push(crate::returns::CashFlow::new(movement.on, flow));
        let entry = flows_by_date
            .entry(movement.on)
            .or_insert_with(|| Money::zero(base));
        *entry = entry.checked_add(flow)?;
        let gross_flow = if movement.amount.minor() > 0 {
            to_base(store, gross, base, movement.on)?
        } else {
            to_base(store, gross, base, movement.on)?.checked_neg()?
        };
        gross_flows.push(crate::returns::CashFlow::new(movement.on, gross_flow));
    }
    let mut income = Money::zero(base);
    for event in store.income_events(period.start, period.end, None)? {
        if event.security_id.is_none() {
            continue;
        }
        income = income.checked_add(to_base(store, event.gross, base, event.paid_on)?)?;
    }
    let adjusted_end = end_summary
        .total_value
        .checked_add(income)?
        .checked_sub(swap_fees)?;
    let return_rate = crate::returns::modified_dietz(
        start_summary.total_value,
        adjusted_end,
        &flows,
        start_before,
        period.end,
    )
    .ok();
    let gross_end = adjusted_end.checked_add(fees)?;
    let gross_return = crate::returns::modified_dietz(
        start_summary.total_value,
        gross_end,
        &gross_flows,
        start_before,
        period.end,
    )
    .ok();

    let average_balance = average_balance(period, base, start_summary.total_value, &flows_by_date)?;
    let cost_impact = cost_impact(fees, average_balance);

    // TWR: tra due flussi si misura il rendimento del capitale investito. Il
    // valore alla data del flusso è quello *prima* del flusso stesso, così il
    // versamento non viene contato come performance.
    let mut valuations = Vec::new();
    let start_flow = flows_by_date
        .get(&period.start)
        .copied()
        .unwrap_or_else(|| Money::zero(base));
    let start_capital = start_summary.total_value.checked_add(start_flow)?;
    valuations.push(crate::returns::Valuation {
        on: start_before,
        value: start_capital,
        net_flow: Money::zero(base),
    });
    let mut intermediate: Vec<(NaiveDate, Money)> = flows_by_date
        .iter()
        .filter(|(date, _)| **date > period.start && **date < period.end)
        .map(|(date, flow)| (*date, *flow))
        .collect();
    intermediate.sort_by_key(|(date, _)| *date);
    for (date, flow) in intermediate {
        let after = portfolio(store, date, base)?.total_value;
        valuations.push(crate::returns::Valuation {
            on: date,
            value: after.checked_sub(flow)?,
            net_flow: flow.checked_neg()?,
        });
    }
    let end_flow = flows_by_date
        .get(&period.end)
        .copied()
        .unwrap_or_else(|| Money::zero(base));
    valuations.push(crate::returns::Valuation {
        on: period.end,
        value: adjusted_end.checked_sub(end_flow)?,
        net_flow: Money::zero(base),
    });
    let twr = crate::returns::twr(&valuations).ok();
    let twr_annualized = twr.and_then(|rate| annualize(rate, start_before, period.end));

    let mut mwr_gross_flows = Vec::new();
    if start_summary.total_value.minor() > 0 {
        mwr_gross_flows.push(crate::returns::CashFlow::new(
            start_before,
            start_summary.total_value.checked_neg()?,
        ));
    }
    for flow in &gross_flows {
        mwr_gross_flows.push(crate::returns::CashFlow::new(
            flow.on,
            flow.amount.checked_neg()?,
        ));
    }
    mwr_gross_flows.push(crate::returns::CashFlow::new(period.end, gross_end));
    let xirr_gross = crate::returns::xirr(&mwr_gross_flows).ok();
    let mwr_gross_period = xirr_gross
        .and_then(|rate| period_rate(rate, start_before, period.end))
        .or(gross_return);
    let mwr_gross = xirr_gross
        .or_else(|| gross_return.and_then(|rate| annualize(rate, start_before, period.end)));
    let net_return_period = match (mwr_gross_period, cost_impact) {
        (Some(rate), Some(cost)) => Some(rate - cost),
        _ => None,
    };
    let net_return = match (mwr_gross, cost_impact) {
        (Some(rate), Some(cost)) => Some(rate - cost),
        _ => None,
    };

    let mut mwr_flows = Vec::new();
    if start_summary.total_value.minor() > 0 {
        mwr_flows.push(crate::returns::CashFlow::new(
            start_before,
            start_summary.total_value.checked_neg()?,
        ));
    }
    for flow in &flows {
        mwr_flows.push(crate::returns::CashFlow::new(
            flow.on,
            flow.amount.checked_neg()?,
        ));
    }
    mwr_flows.push(crate::returns::CashFlow::new(period.end, adjusted_end));
    // XIRR è il MWR preferito. Su periodi molto brevi l'annualizzazione può
    // uscire dal bracket del solver: in quel caso si usa il Modified Dietz, che
    // è comunque un rendimento ponderato per i flussi e non un valore inventato.
    let xirr = crate::returns::xirr(&mwr_flows).ok();
    let mwr_period = xirr
        .and_then(|rate| period_rate(rate, start_before, period.end))
        .or(return_rate);
    let mwr =
        xirr.or_else(|| return_rate.and_then(|rate| annualize(rate, start_before, period.end)));

    let start_inflation = store.inflation_at(start_before)?;
    let end_inflation = store.inflation_at(period.end)?;
    let inflation = match (start_inflation, end_inflation) {
        (Some(start), Some(end)) if !start.index.is_zero() => {
            Some(end.index / start.index - Decimal::ONE)
        }
        _ => None,
    };
    let real_return = match (return_rate, inflation) {
        (Some(rate), Some(inflation)) => Some(crate::returns::real_return(rate, inflation)),
        _ => None,
    };
    let real_return_net = match (net_return, inflation) {
        (Some(rate), Some(inflation)) => Some(crate::returns::real_return(rate, inflation)),
        _ => None,
    };

    Ok(PeriodPerformance {
        start: period.start,
        end: period.end,
        start_value: start_summary.total_value,
        end_value: end_summary.total_value,
        net_flows,
        income,
        fees,
        realized_gain: realized,
        return_rate,
        gross_return,
        twr,
        twr_annualized,
        mwr,
        mwr_period,
        mwr_gross,
        mwr_gross_period,
        net_return,
        net_return_period,
        average_balance,
        inflation,
        real_return,
        real_return_net,
        cost_impact,
    })
}

fn annualize(rate: Decimal, start: NaiveDate, end: NaiveDate) -> Option<Decimal> {
    let days = (end - start).num_days();
    if days <= 0 || rate <= Decimal::from(-1) {
        return None;
    }
    let base = 1.0 + rate.to_f64()?;
    let annual = base.powf(365.0 / days as f64) - 1.0;
    Decimal::from_f64_retain(annual).map(|value| value.round_dp(6))
}

fn period_rate(rate: Decimal, start: NaiveDate, end: NaiveDate) -> Option<Decimal> {
    let days = (end - start).num_days();
    if days <= 0 || rate <= Decimal::from(-1) {
        return None;
    }
    let base = 1.0 + rate.to_f64()?;
    let period = base.powf(days as f64 / 365.0) - 1.0;
    Decimal::from_f64_retain(period).map(|value| value.round_dp(6))
}

/// Giacenza media ponderata per i flussi: è il denominatore del MWRR e del
/// cost impact. Un euro versato a inizio periodo pesa per l'intero periodo,
/// uno versato alla fine non pesa. La media dei soli saldi di fine mese non
/// sarebbe coerente con queste due percentuali e romperebbe l'additività
/// lordo − costi = netto raccomandata dalla Consob.
fn average_balance(
    period: Period,
    base: Currency,
    start_value: Money,
    flows: &BTreeMap<NaiveDate, Money>,
) -> Result<Money, PortfolioError> {
    let days = (period.end - period.start).num_days();
    if days <= 0 {
        return Ok(start_value);
    }
    let denominator = Decimal::from(days);
    let mut weighted = start_value.to_decimal();
    for (on, flow) in flows {
        let remaining = (period.end - *on).num_days().max(0);
        weighted += flow.to_decimal() * Decimal::from(remaining) / denominator;
    }
    Ok(Money::from_major(weighted, base, RoundingPolicy::HalfEven)?)
}

/// Scritture con una gamba titoli positiva e una negativa: sono permute, non
/// acquisti o vendite verso l'esterno.
fn swap_entry_ids(movements: &[&SecurityMovement]) -> BTreeSet<cifra_domain::EntryId> {
    let mut directions: BTreeMap<cifra_domain::EntryId, (bool, bool)> = BTreeMap::new();
    for movement in movements {
        let entry = directions
            .entry(movement.entry_id)
            .or_insert((false, false));
        if movement.amount.minor() > 0 {
            entry.0 = true;
        } else if movement.amount.minor() < 0 {
            entry.1 = true;
        }
    }
    directions
        .into_iter()
        .filter_map(|(entry_id, (incoming, outgoing))| (incoming && outgoing).then_some(entry_id))
        .collect()
}

fn benchmark_price(
    store: &Store,
    benchmark: &cifra_store::Benchmark,
    on: NaiveDate,
    base: Currency,
) -> Result<Decimal, PortfolioError> {
    let point = store
        .benchmark_point_at(benchmark.id, on)?
        .ok_or(PortfolioError::BenchmarkMissingPoint(on))?;
    let price = Money::from_major(point.value, benchmark.currency, RoundingPolicy::HalfEven)?;
    Ok(to_base(store, price, base, point.on)?.to_decimal())
}

/// Confronta il rendimento del portafoglio con un benchmark importato.
///
/// Il benchmark parte dallo stesso capitale del portafoglio e riceve gli
/// stessi acquisti/vendite alle stesse date; i proventi non sono reinvestiti
/// perché non sono movimenti titoli. Le quotazioni sono convertite nella
/// valuta base alla data del punto usato, con cambio esplicito.
pub fn benchmark_comparison(
    store: &Store,
    benchmark_id: uuid::Uuid,
    period: Period,
    base: Currency,
) -> Result<BenchmarkComparison, PortfolioError> {
    let benchmark = store
        .benchmark(benchmark_id)?
        .ok_or(PortfolioError::BenchmarkNotFound)?;
    let portfolio = period_performance(store, period, base)?;
    let start_before = period.start.pred_opt().unwrap_or(period.start);
    let start_price = benchmark_price(store, &benchmark, start_before, base)?;
    let end_price = benchmark_price(store, &benchmark, period.end, base)?;
    let mut units = if start_price.is_zero() {
        Decimal::ZERO
    } else {
        portfolio.start_value.to_decimal() / start_price
    };
    let mut flows = Vec::new();
    let movements = store.security_movements(Some(period.end))?;
    let period_movements = movements
        .iter()
        .filter(|movement| movement.on >= period.start)
        .collect::<Vec<_>>();
    let swap_entries = swap_entry_ids(&period_movements);
    for movement in period_movements {
        if swap_entries.contains(&movement.entry_id) {
            continue;
        }
        let gross = movement_gross(movement)?;
        let flow = if movement.amount.minor() > 0 {
            gross
        } else {
            gross.checked_neg()?
        };
        let flow = to_base(store, flow, base, movement.on)?;
        let price = benchmark_price(store, &benchmark, movement.on, base)?;
        if !price.is_zero() {
            units += flow.to_decimal() / price;
        }
        flows.push(crate::returns::CashFlow::new(movement.on, flow));
    }
    let benchmark_end_value = Money::from_major(units * end_price, base, RoundingPolicy::HalfEven)?;
    let benchmark_return = crate::returns::modified_dietz(
        portfolio.start_value,
        benchmark_end_value,
        &flows,
        start_before,
        period.end,
    )
    .ok();
    let difference = match (portfolio.return_rate, benchmark_return) {
        (Some(portfolio), Some(benchmark)) => Some(portfolio - benchmark),
        _ => None,
    };
    Ok(BenchmarkComparison {
        benchmark_id,
        name: benchmark.name,
        currency: benchmark.currency,
        benchmark_start_value: portfolio.start_value,
        benchmark_end_value,
        benchmark_return,
        portfolio,
        difference,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cifra_crypto::SecretKey;
    use cifra_domain::{
        Account, AccountKind, CostMethod, EntryId, EntrySource, EntryStatus, JournalEntry, Lot,
        LotDisposal, Posting, Security,
    };
    use std::str::FromStr;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn positions_use_market_price_and_cost() {
        let mut store = Store::in_memory(SecretKey::from_bytes([5_u8; 32])).unwrap();
        let account = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            date(2025, 1, 1),
        );
        store.insert_account(&account).unwrap();
        let security = Security::new("ETF mondo", SecurityKind::Etf, Currency::EUR);
        store.insert_security(&security).unwrap();
        let mut lot = Lot::new(
            security.id,
            account.id,
            Decimal::from(10),
            Decimal::from(100),
            Currency::EUR,
            date(2025, 1, 10),
        );
        lot.fees = Money::zero(Currency::EUR);
        store.insert_lot(&lot).unwrap();
        store
            .upsert_price(&cifra_domain::PricePoint {
                security_id: security.id,
                on: date(2026, 1, 1),
                value: Decimal::from_str("120").unwrap(),
                currency: Currency::EUR,
                source: "manuale".into(),
                fetched_at: None,
            })
            .unwrap();

        let summary = portfolio(&store, date(2026, 1, 1), Currency::EUR).unwrap();
        assert_eq!(summary.positions.len(), 1);
        assert_eq!(summary.total_value.minor(), 120000);
        assert_eq!(summary.total_cost.minor(), 100000);
        assert_eq!(summary.unrealized_gain.minor(), 20000);
        assert!(summary.positions[0].priced);
        assert_eq!(summary.positions[0].weight, Decimal::ONE);
    }

    fn entry(date: NaiveDate, memo: &str, mut postings: Vec<Posting>) -> JournalEntry {
        let id = EntryId::new();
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

    #[test]
    fn realized_gain_uses_sale_proceeds_and_cost_basis() {
        let mut store = Store::in_memory(SecretKey::from_bytes([6_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            date(2026, 1, 1),
        );
        let cash = Account::new(
            AccountKind::Asset,
            "Contanti",
            Currency::EUR,
            date(2026, 1, 1),
        );
        let income = Account::new(
            AccountKind::Income,
            "Entrate",
            Currency::EUR,
            date(2026, 1, 1),
        );
        store.insert_account(&broker).unwrap();
        store.insert_account(&cash).unwrap();
        store.insert_account(&income).unwrap();
        let security = Security::new("ETF", SecurityKind::Etf, Currency::EUR);
        store.insert_security(&security).unwrap();

        let buy = entry(
            date(2026, 1, 10),
            "Acquisto",
            vec![
                Posting::new(
                    EntryId::new(),
                    broker.id,
                    Money::from_minor(100_000, Currency::EUR),
                )
                .with_security(Decimal::from(10), Decimal::from(100), None),
                Posting::new(
                    EntryId::new(),
                    cash.id,
                    Money::from_minor(-100_000, Currency::EUR),
                ),
            ],
        );
        store.insert_entry(&buy).unwrap();

        let sell = entry(
            date(2026, 2, 10),
            "Vendita",
            vec![
                Posting::new(
                    EntryId::new(),
                    broker.id,
                    Money::from_minor(-40_000, Currency::EUR),
                )
                .with_security(Decimal::from(4), Decimal::from(150), None),
                Posting::new(
                    EntryId::new(),
                    cash.id,
                    Money::from_minor(60_000, Currency::EUR),
                ),
                Posting::new(
                    EntryId::new(),
                    income.id,
                    Money::from_minor(-20_000, Currency::EUR),
                ),
            ],
        );
        store.insert_entry(&sell).unwrap();

        let summary = portfolio(&store, date(2026, 12, 31), Currency::EUR).unwrap();
        assert_eq!(summary.realized_gain.minor(), 20_000);
        assert!(summary.positions.is_empty());
    }

    #[test]
    fn period_performance_uses_modified_dietz_with_purchases() {
        let mut store = Store::in_memory(SecretKey::from_bytes([8_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            date(2026, 1, 1),
        );
        let cash = Account::new(
            AccountKind::Asset,
            "Contanti",
            Currency::EUR,
            date(2026, 1, 1),
        );
        store.insert_account(&broker).unwrap();
        store.insert_account(&cash).unwrap();
        let security = Security::new("ETF", SecurityKind::Etf, Currency::EUR);
        store.insert_security(&security).unwrap();

        let mut first = Lot::new(
            security.id,
            broker.id,
            Decimal::from(10),
            Decimal::from(100),
            Currency::EUR,
            date(2026, 1, 1),
        );
        first.fees = Money::zero(Currency::EUR);
        store.insert_lot(&first).unwrap();
        store
            .upsert_price(&cifra_domain::PricePoint {
                security_id: security.id,
                on: date(2026, 11, 30),
                value: Decimal::from(100),
                currency: Currency::EUR,
                source: "test".into(),
                fetched_at: None,
            })
            .unwrap();
        store
            .upsert_price(&cifra_domain::PricePoint {
                security_id: security.id,
                on: date(2026, 12, 31),
                value: Decimal::from(120),
                currency: Currency::EUR,
                source: "test".into(),
                fetched_at: None,
            })
            .unwrap();

        let buy_id = EntryId::new();
        let buy = JournalEntry {
            id: buy_id,
            booked_on: date(2026, 12, 15),
            value_on: date(2026, 12, 15),
            payee_id: None,
            memo: "Acquisto".into(),
            status: EntryStatus::Cleared,
            source: EntrySource::Manual,
            import_batch_id: None,
            postings: vec![
                Posting::new(buy_id, broker.id, Money::from_minor(100_000, Currency::EUR))
                    .with_security(Decimal::from(10), Decimal::from(100), None),
                Posting::new(buy_id, cash.id, Money::from_minor(-100_000, Currency::EUR)),
            ],
        };
        store.insert_entry(&buy).unwrap();
        let mut second = Lot::new(
            security.id,
            broker.id,
            Decimal::from(10),
            Decimal::from(100),
            Currency::EUR,
            date(2026, 12, 15),
        );
        second.fees = Money::zero(Currency::EUR);
        store.insert_lot(&second).unwrap();

        let period = Period::new(date(2026, 12, 1), date(2026, 12, 31)).unwrap();
        let performance = period_performance(&store, period, Currency::EUR).unwrap();
        assert_eq!(performance.start_value.minor(), 100_000);
        assert_eq!(performance.end_value.minor(), 240_000);
        assert_eq!(performance.net_flows.minor(), 100_000);
        assert_eq!(performance.realized_gain.minor(), 0);
        let rate = performance.return_rate.unwrap();
        assert!(rate > Decimal::from_str("0.26").unwrap());
        assert!(rate < Decimal::from_str("0.27").unwrap());
        assert_eq!(performance.gross_return, performance.return_rate);
        let twr = performance.twr.unwrap();
        assert!(
            twr > Decimal::from_str("0.19").unwrap() && twr < Decimal::from_str("0.21").unwrap(),
            "TWR: {twr}"
        );
        assert!(performance.mwr.is_some(), "MWR calcolato da XIRR");
        assert!(performance.average_balance.minor() > 100_000);
        assert!(performance.mwr_period.is_some());
    }

    #[test]
    fn split_and_partial_transfer_do_not_create_external_flows() {
        use cifra_domain::{LotSplit, LotTransfer};
        use uuid::Uuid;

        let mut store = Store::in_memory(SecretKey::from_bytes([42_u8; 32])).unwrap();
        let source = Account::new(
            AccountKind::SecurityHolding,
            "Titoli origine",
            Currency::EUR,
            date(2026, 1, 1),
        );
        let destination = Account::new(
            AccountKind::SecurityHolding,
            "Titoli destinazione",
            Currency::EUR,
            date(2026, 1, 1),
        );
        store.insert_account(&source).unwrap();
        store.insert_account(&destination).unwrap();
        let security = Security::new("ETF", SecurityKind::Etf, Currency::EUR);
        store.insert_security(&security).unwrap();
        let mut lot = Lot::new(
            security.id,
            source.id,
            Decimal::from(10),
            Decimal::from(100),
            Currency::EUR,
            date(2025, 12, 1),
        );
        lot.fees = Money::zero(Currency::EUR);
        store.insert_lot(&lot).unwrap();

        let period = Period::new(date(2026, 1, 1), date(2026, 1, 31)).unwrap();
        let before = period_performance(&store, period, Currency::EUR).unwrap();
        assert_eq!(before.net_flows.minor(), 0);
        assert_eq!(before.start_value.minor(), 100_000);
        assert_eq!(before.end_value.minor(), 100_000);

        store
            .insert_lot_split(&LotSplit {
                id: Uuid::now_v7(),
                lot_id: lot.id,
                entry_id: None,
                ratio: Decimal::from(2),
                on: date(2026, 1, 10),
            })
            .unwrap();
        let mut transferred = Lot::new(
            security.id,
            destination.id,
            Decimal::from(5),
            Decimal::from(50),
            Currency::EUR,
            date(2025, 12, 1),
        );
        transferred.fees = Money::zero(Currency::EUR);
        store.insert_lot(&transferred).unwrap();
        store
            .insert_lot_transfer(&LotTransfer {
                id: Uuid::now_v7(),
                from_lot_id: lot.id,
                to_lot_id: transferred.id,
                qty: Decimal::from(5),
                on: date(2026, 1, 20),
            })
            .unwrap();

        let after = period_performance(&store, period, Currency::EUR).unwrap();
        assert!(store.security_movements(None).unwrap().is_empty());
        assert_eq!(after.start_value, before.start_value);
        assert_eq!(after.end_value, before.end_value);
        let end_summary = portfolio(&store, date(2026, 1, 31), Currency::EUR).unwrap();
        assert_eq!(end_summary.positions[0].quantity, Decimal::from(20));
        assert_eq!(end_summary.total_value.minor(), 100_000);
        assert_eq!(after.net_flows.minor(), 0);
        assert_eq!(after.return_rate, before.return_rate);
        assert_eq!(after.twr, before.twr);
        assert_eq!(after.mwr, before.mwr);
    }

    #[test]
    fn period_performance_includes_a_purchase_on_the_first_day() {
        let mut store = Store::in_memory(SecretKey::from_bytes([15_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            date(2026, 1, 1),
        );
        let cash = Account::new(
            AccountKind::Asset,
            "Contanti",
            Currency::EUR,
            date(2026, 1, 1),
        );
        store.insert_account(&broker).unwrap();
        store.insert_account(&cash).unwrap();
        let security = Security::new("ETF", SecurityKind::Etf, Currency::EUR);
        store.insert_security(&security).unwrap();
        let buy = entry(
            date(2026, 1, 1),
            "Acquisto al bordo iniziale",
            vec![
                Posting::new(
                    EntryId::new(),
                    broker.id,
                    Money::from_minor(100_000, Currency::EUR),
                )
                .with_security(Decimal::from(10), Decimal::from(100), None),
                Posting::new(
                    EntryId::new(),
                    cash.id,
                    Money::from_minor(-100_000, Currency::EUR),
                ),
            ],
        );
        store.insert_entry(&buy).unwrap();
        let mut lot = Lot::new(
            security.id,
            broker.id,
            Decimal::from(10),
            Decimal::from(100),
            Currency::EUR,
            date(2026, 1, 1),
        );
        lot.fees = Money::zero(Currency::EUR);
        store.insert_lot(&lot).unwrap();
        store
            .upsert_price(&cifra_domain::PricePoint {
                security_id: security.id,
                on: date(2026, 1, 31),
                value: Decimal::from(110),
                currency: Currency::EUR,
                source: "test".into(),
                fetched_at: None,
            })
            .unwrap();

        let period = Period::new(date(2026, 1, 1), date(2026, 1, 31)).unwrap();
        let performance = period_performance(&store, period, Currency::EUR).unwrap();
        assert_eq!(performance.start_value.minor(), 0);
        assert_eq!(performance.end_value.minor(), 110_000);
        assert_eq!(performance.net_flows.minor(), 100_000);
        assert_eq!(
            performance.return_rate.unwrap(),
            Decimal::from(31) / Decimal::from(300),
            "il flusso al primo giorno entra nel perimetro con il peso dei giorni rimanenti"
        );
        assert_eq!(performance.twr, Some(Decimal::from_str("0.1").unwrap()));
        assert!(performance.mwr.is_some());
    }

    #[test]
    fn period_performance_uses_sale_net_of_fees_and_excludes_outside_flows() {
        let mut store = Store::in_memory(SecretKey::from_bytes([13_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            date(2025, 1, 1),
        );
        let cash = Account::new(
            AccountKind::Asset,
            "Contanti",
            Currency::EUR,
            date(2025, 1, 1),
        );
        let expense = Account::new(
            AccountKind::Expense,
            "Spese",
            Currency::EUR,
            date(2025, 1, 1),
        );
        let income = Account::new(
            AccountKind::Income,
            "Entrate",
            Currency::EUR,
            date(2025, 1, 1),
        );
        for account in [&broker, &cash, &expense, &income] {
            store.insert_account(account).unwrap();
        }
        let security = Security::new("ETF", SecurityKind::Etf, Currency::EUR);
        store.insert_security(&security).unwrap();

        let mut before = Lot::new(
            security.id,
            broker.id,
            Decimal::from(10),
            Decimal::from(100),
            Currency::EUR,
            date(2025, 12, 1),
        );
        before.fees = Money::zero(Currency::EUR);
        store.insert_lot(&before).unwrap();
        let before_buy = entry(
            date(2025, 12, 31),
            "Acquisto fuori periodo",
            vec![
                Posting::new(
                    EntryId::new(),
                    broker.id,
                    Money::from_minor(50_000, Currency::EUR),
                )
                .with_security(Decimal::from(5), Decimal::from(100), None),
                Posting::new(
                    EntryId::new(),
                    cash.id,
                    Money::from_minor(-50_000, Currency::EUR),
                ),
            ],
        );
        store.insert_entry(&before_buy).unwrap();
        let mut boundary = Lot::new(
            security.id,
            broker.id,
            Decimal::from(5),
            Decimal::from(100),
            Currency::EUR,
            date(2025, 12, 31),
        );
        boundary.fees = Money::zero(Currency::EUR);
        store.insert_lot(&boundary).unwrap();

        let sell = entry(
            date(2026, 1, 31),
            "Vendita con commissione",
            vec![
                Posting::new(
                    EntryId::new(),
                    broker.id,
                    Money::from_minor(-40_000, Currency::EUR),
                )
                .with_security(Decimal::from(4), Decimal::from(120), None),
                Posting::new(
                    EntryId::new(),
                    cash.id,
                    Money::from_minor(47_900, Currency::EUR),
                ),
                Posting::new(
                    EntryId::new(),
                    expense.id,
                    Money::from_minor(1_000, Currency::EUR),
                ),
                Posting::new(
                    EntryId::new(),
                    income.id,
                    Money::from_minor(-8_900, Currency::EUR),
                ),
            ],
        );
        store.insert_entry(&sell).unwrap();
        store
            .insert_disposal(&LotDisposal {
                id: uuid::Uuid::now_v7(),
                lot_id: before.id,
                entry_id: Some(sell.id),
                qty: Decimal::from(4),
                proceeds: Money::from_minor(48_000, Currency::EUR),
                method: CostMethod::Fifo,
                disposed_on: date(2026, 1, 31),
            })
            .unwrap();

        let after_buy = entry(
            date(2026, 2, 1),
            "Acquisto dopo il periodo",
            vec![
                Posting::new(
                    EntryId::new(),
                    broker.id,
                    Money::from_minor(10_000, Currency::EUR),
                )
                .with_security(Decimal::from(1), Decimal::from(100), None),
                Posting::new(
                    EntryId::new(),
                    cash.id,
                    Money::from_minor(-10_000, Currency::EUR),
                ),
            ],
        );
        store.insert_entry(&after_buy).unwrap();
        let mut after = Lot::new(
            security.id,
            broker.id,
            Decimal::from(1),
            Decimal::from(100),
            Currency::EUR,
            date(2026, 2, 1),
        );
        after.fees = Money::zero(Currency::EUR);
        store.insert_lot(&after).unwrap();
        for on in [date(2025, 12, 31), date(2026, 1, 31), date(2026, 2, 28)] {
            store
                .upsert_price(&cifra_domain::PricePoint {
                    security_id: security.id,
                    on,
                    value: Decimal::from(100),
                    currency: Currency::EUR,
                    source: "test".into(),
                    fetched_at: None,
                })
                .unwrap();
        }

        let period = Period::new(date(2026, 1, 1), date(2026, 1, 31)).unwrap();
        let performance = period_performance(&store, period, Currency::EUR).unwrap();
        assert_eq!(performance.start_value.minor(), 150_000);
        assert_eq!(performance.end_value.minor(), 110_000);
        assert_eq!(performance.net_flows.minor(), -47_000);
        assert_eq!(performance.fees.minor(), 1_000);
        assert_eq!(performance.realized_gain.minor(), 8_000);
        assert_eq!(
            performance.return_rate.unwrap(),
            Decimal::from(7) / Decimal::from(150)
        );
    }

    fn benchmark_store() -> (Store, uuid::Uuid) {
        let mut store = Store::in_memory(SecretKey::from_bytes([9_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            date(2025, 1, 1),
        );
        store.insert_account(&broker).unwrap();
        let security = Security::new("ETF", SecurityKind::Etf, Currency::EUR);
        store.insert_security(&security).unwrap();
        let mut lot = Lot::new(
            security.id,
            broker.id,
            Decimal::from(10),
            Decimal::from(100),
            Currency::EUR,
            date(2025, 12, 1),
        );
        lot.fees = Money::zero(Currency::EUR);
        store.insert_lot(&lot).unwrap();
        for (on, value) in [(date(2025, 12, 31), 100), (date(2026, 1, 31), 110)] {
            store
                .upsert_price(&cifra_domain::PricePoint {
                    security_id: security.id,
                    on,
                    value: Decimal::from(value),
                    currency: Currency::EUR,
                    source: "test".into(),
                    fetched_at: None,
                })
                .unwrap();
        }
        let id = uuid::Uuid::now_v7();
        store
            .insert_benchmark(&cifra_store::Benchmark {
                id,
                name: "Indice test".into(),
                currency: Currency::EUR,
            })
            .unwrap();
        store
            .replace_benchmark_points(
                id,
                &[
                    cifra_store::BenchmarkPoint {
                        on: date(2025, 12, 31),
                        value: Decimal::from(200),
                        source: "CSV".into(),
                        fetched_at: None,
                    },
                    cifra_store::BenchmarkPoint {
                        on: date(2026, 1, 31),
                        value: Decimal::from(210),
                        source: "CSV".into(),
                        fetched_at: None,
                    },
                ],
            )
            .unwrap();
        (store, id)
    }

    #[test]
    fn benchmark_replicates_flows_and_compares_returns() {
        let (store, benchmark_id) = benchmark_store();
        let period = Period::new(date(2026, 1, 1), date(2026, 1, 31)).unwrap();
        let comparison = benchmark_comparison(&store, benchmark_id, period, Currency::EUR).unwrap();
        assert_eq!(comparison.portfolio.start_value.minor(), 100_000);
        assert_eq!(comparison.portfolio.end_value.minor(), 110_000);
        assert_eq!(comparison.benchmark_start_value.minor(), 100_000);
        assert_eq!(comparison.benchmark_end_value.minor(), 105_000);
        assert_eq!(
            comparison.portfolio.return_rate.unwrap(),
            Decimal::from_str("0.1").unwrap()
        );
        assert_eq!(
            comparison.benchmark_return.unwrap(),
            Decimal::from_str("0.05").unwrap()
        );
        assert_eq!(
            comparison.difference.unwrap(),
            Decimal::from_str("0.05").unwrap()
        );
    }

    #[test]
    fn benchmark_with_short_history_is_an_explicit_error() {
        let (mut store, benchmark_id) = benchmark_store();
        store
            .replace_benchmark_points(
                benchmark_id,
                &[cifra_store::BenchmarkPoint {
                    on: date(2026, 1, 31),
                    value: Decimal::from(210),
                    source: "CSV".into(),
                    fetched_at: None,
                }],
            )
            .unwrap();
        let period = Period::new(date(2026, 1, 1), date(2026, 1, 31)).unwrap();
        let error = benchmark_comparison(&store, benchmark_id, period, Currency::EUR).unwrap_err();
        assert!(matches!(
            error,
            PortfolioError::BenchmarkMissingPoint(on) if on == date(2025, 12, 31)
        ));
    }

    #[test]
    fn benchmark_converts_a_foreign_currency_at_the_point_date() {
        let (mut store, _) = benchmark_store();
        let benchmark_id = uuid::Uuid::now_v7();
        store
            .insert_benchmark(&cifra_store::Benchmark {
                id: benchmark_id,
                name: "Indice test USD".into(),
                currency: Currency::USD,
            })
            .unwrap();
        store
            .replace_benchmark_points(
                benchmark_id,
                &[
                    cifra_store::BenchmarkPoint {
                        on: date(2025, 12, 31),
                        value: Decimal::from(100),
                        source: "CSV".into(),
                        fetched_at: None,
                    },
                    cifra_store::BenchmarkPoint {
                        on: date(2026, 1, 31),
                        value: Decimal::from(110),
                        source: "CSV".into(),
                        fetched_at: None,
                    },
                ],
            )
            .unwrap();
        for on in [date(2025, 12, 31), date(2026, 1, 31)] {
            store
                .upsert_fx(&cifra_domain::FxPoint {
                    on,
                    base: Currency::USD,
                    quote: Currency::EUR,
                    value: Decimal::from_str("0.9").unwrap(),
                    source: "test".into(),
                })
                .unwrap();
        }
        let period = Period::new(date(2026, 1, 1), date(2026, 1, 31)).unwrap();
        let comparison = benchmark_comparison(&store, benchmark_id, period, Currency::EUR).unwrap();
        assert_eq!(comparison.benchmark_start_value.minor(), 100_000);
        assert_eq!(comparison.benchmark_end_value.minor(), 110_000);
    }

    #[test]
    fn benchmark_replicates_the_portfolio_flows_at_their_dates() {
        let mut store = Store::in_memory(SecretKey::from_bytes([11_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            date(2025, 1, 1),
        );
        let cash = Account::new(
            AccountKind::Asset,
            "Contanti",
            Currency::EUR,
            date(2025, 1, 1),
        );
        store.insert_account(&broker).unwrap();
        store.insert_account(&cash).unwrap();
        let security = Security::new("ETF", SecurityKind::Etf, Currency::EUR);
        store.insert_security(&security).unwrap();
        let mut first = Lot::new(
            security.id,
            broker.id,
            Decimal::from(10),
            Decimal::from(100),
            Currency::EUR,
            date(2025, 12, 1),
        );
        first.fees = Money::zero(Currency::EUR);
        store.insert_lot(&first).unwrap();
        for (on, value) in [
            (date(2025, 12, 31), 100),
            (date(2026, 1, 15), 100),
            (date(2026, 1, 31), 120),
        ] {
            store
                .upsert_price(&cifra_domain::PricePoint {
                    security_id: security.id,
                    on,
                    value: Decimal::from(value),
                    currency: Currency::EUR,
                    source: "test".into(),
                    fetched_at: None,
                })
                .unwrap();
        }
        let buy = entry(
            date(2026, 1, 15),
            "Acquisto",
            vec![
                Posting::new(
                    EntryId::new(),
                    broker.id,
                    Money::from_minor(100_000, Currency::EUR),
                )
                .with_security(Decimal::from(10), Decimal::from(100), None),
                Posting::new(
                    EntryId::new(),
                    cash.id,
                    Money::from_minor(-100_000, Currency::EUR),
                ),
            ],
        );
        store.insert_entry(&buy).unwrap();
        let mut second = Lot::new(
            security.id,
            broker.id,
            Decimal::from(10),
            Decimal::from(100),
            Currency::EUR,
            date(2026, 1, 15),
        );
        second.fees = Money::zero(Currency::EUR);
        store.insert_lot(&second).unwrap();

        let id = uuid::Uuid::now_v7();
        store
            .insert_benchmark(&cifra_store::Benchmark {
                id,
                name: "Indice flussi".into(),
                currency: Currency::EUR,
            })
            .unwrap();
        store
            .replace_benchmark_points(
                id,
                &[
                    cifra_store::BenchmarkPoint {
                        on: date(2025, 12, 31),
                        value: Decimal::from(200),
                        source: "CSV".into(),
                        fetched_at: None,
                    },
                    cifra_store::BenchmarkPoint {
                        on: date(2026, 1, 15),
                        value: Decimal::from(200),
                        source: "CSV".into(),
                        fetched_at: None,
                    },
                    cifra_store::BenchmarkPoint {
                        on: date(2026, 1, 31),
                        value: Decimal::from(250),
                        source: "CSV".into(),
                        fetched_at: None,
                    },
                ],
            )
            .unwrap();
        let period = Period::new(date(2026, 1, 1), date(2026, 1, 31)).unwrap();
        let comparison = benchmark_comparison(&store, id, period, Currency::EUR).unwrap();
        assert_eq!(comparison.portfolio.net_flows.minor(), 100_000);
        assert_eq!(comparison.portfolio.end_value.minor(), 240_000);
        assert_eq!(comparison.benchmark_end_value.minor(), 250_000);
        assert!(comparison.benchmark_return.unwrap() > comparison.portfolio.return_rate.unwrap());
        assert!(comparison.difference.unwrap() < Decimal::ZERO);
    }

    #[test]
    fn benchmark_on_an_empty_portfolio_has_no_invented_return() {
        let mut store = Store::in_memory(SecretKey::from_bytes([10_u8; 32])).unwrap();
        let id = uuid::Uuid::now_v7();
        store
            .insert_benchmark(&cifra_store::Benchmark {
                id,
                name: "Indice vuoto".into(),
                currency: Currency::EUR,
            })
            .unwrap();
        store
            .replace_benchmark_points(
                id,
                &[
                    cifra_store::BenchmarkPoint {
                        on: date(2025, 12, 31),
                        value: Decimal::from(100),
                        source: "CSV".into(),
                        fetched_at: None,
                    },
                    cifra_store::BenchmarkPoint {
                        on: date(2026, 1, 31),
                        value: Decimal::from(110),
                        source: "CSV".into(),
                        fetched_at: None,
                    },
                ],
            )
            .unwrap();
        let period = Period::new(date(2026, 1, 1), date(2026, 1, 31)).unwrap();
        let comparison = benchmark_comparison(&store, id, period, Currency::EUR).unwrap();
        assert_eq!(comparison.benchmark_start_value.minor(), 0);
        assert_eq!(comparison.benchmark_end_value.minor(), 0);
        assert_eq!(comparison.benchmark_return, None);
        assert_eq!(comparison.difference, None);
    }

    /// I due rendiconti Fineco (estratti locali, non versionati) dichiarano
    /// costi espliciti 25,00 € su 9.674,16 € (2024) e 25,80 € su 13.274,82 €
    /// (2025), cioè 0,26% e 0,19% della giacenza media. Il rapporto è calcolato
    /// dal motore, non copiato dal documento.
    #[test]
    fn cost_impact_matches_the_explicit_cost_ratios_of_the_mifid_reports() {
        let first = cost_impact(
            Money::from_minor(2_500, Currency::EUR),
            Money::from_minor(967_416, Currency::EUR),
        )
        .unwrap();
        let second = cost_impact(
            Money::from_minor(2_580, Currency::EUR),
            Money::from_minor(1_327_482, Currency::EUR),
        )
        .unwrap();
        assert_eq!(first.round_dp(4), Decimal::from_str("0.0026").unwrap());
        assert_eq!(second.round_dp(4), Decimal::from_str("0.0019").unwrap());
    }

    fn register_store() -> (Store, cifra_domain::AccountId, cifra_domain::AccountId) {
        let mut store = Store::in_memory(SecretKey::from_bytes([11_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            date(2026, 1, 1),
        );
        let second = Account::new(
            AccountKind::SecurityHolding,
            "Titoli due",
            Currency::EUR,
            date(2026, 1, 1),
        );
        store.insert_account(&broker).unwrap();
        store.insert_account(&second).unwrap();
        let security = Security::new("ETF mondo", SecurityKind::Etf, Currency::EUR);
        store.insert_security(&security).unwrap();
        let first = Lot::new(
            security.id,
            broker.id,
            Decimal::from(10),
            Decimal::from(100),
            Currency::EUR,
            date(2026, 1, 1),
        );
        let other = Lot::new(
            security.id,
            second.id,
            Decimal::from(5),
            Decimal::from(100),
            Currency::EUR,
            date(2026, 1, 2),
        );
        store.insert_lot(&first).unwrap();
        store.insert_lot(&other).unwrap();
        store
            .insert_disposal(&LotDisposal {
                id: uuid::Uuid::now_v7(),
                lot_id: first.id,
                entry_id: None,
                qty: Decimal::from(4),
                proceeds: Money::from_minor(48_000, Currency::EUR),
                method: CostMethod::Fifo,
                disposed_on: date(2026, 2, 1),
            })
            .unwrap();
        (store, broker.id, second.id)
    }

    /// Il registro ripartisce quote, valore e costo per conto, legge il
    /// realizzato dai lotti scaricati e dichiara i filtri senza righe.
    #[test]
    fn register_filters_by_account_and_reads_realized_from_disposals() {
        let (store, broker, second) = register_store();
        let as_of = date(2026, 2, 15);

        let all =
            portfolio_register(&store, as_of, Currency::EUR, PortfolioFilter::default()).unwrap();
        assert_eq!(all.lines.len(), 1);
        assert_eq!(all.lines[0].quantity, Decimal::from(11));
        assert_eq!(all.lines[0].accounts.len(), 2);
        assert_eq!(all.total_value.minor(), 110_000);
        assert_eq!(all.total_cost.minor(), 110_000);
        // Vendita di 4 lotti a 100 con ricavo di 480: realizzato 80,00 €.
        assert_eq!(all.realized_gain.minor(), 8_000);
        assert_eq!(all.lines[0].realized_gain.minor(), 8_000);

        // La definizione è quella per lotto, dichiarata nella regola. Il
        // riepilogo del portafoglio usa invece i movimenti dei titoli, che
        // qui non ci sono: i due valori divergono di proposito e il registro
        // non li confonde.
        let summary = portfolio(&store, as_of, Currency::EUR).unwrap();
        assert_eq!(summary.realized_gain.minor(), 0);
        assert!(PORTFOLIO_RULE.contains("per lotto"));
        assert!(PORTFOLIO_RULE.contains("realizzato dei movimenti"));
        assert_eq!(all.lines[0].weight, Decimal::ONE);
        assert_eq!(all.empty, None);

        let one = portfolio_register(
            &store,
            as_of,
            Currency::EUR,
            PortfolioFilter {
                account: Some(broker),
                ..PortfolioFilter::default()
            },
        )
        .unwrap();
        assert_eq!(one.lines[0].quantity, Decimal::from(6));
        assert_eq!(one.lines[0].accounts.len(), 1);
        assert_eq!(one.total_value.minor(), 60_000);
        assert_eq!(one.total_cost.minor(), 60_000);
        assert_eq!(one.realized_gain.minor(), 8_000);

        let untouched = portfolio_register(
            &store,
            as_of,
            Currency::EUR,
            PortfolioFilter {
                account: Some(second),
                ..PortfolioFilter::default()
            },
        )
        .unwrap();
        assert_eq!(untouched.lines[0].quantity, Decimal::from(5));
        assert_eq!(untouched.realized_gain.minor(), 0);

        let none = portfolio_register(
            &store,
            as_of,
            Currency::EUR,
            PortfolioFilter {
                kind: Some(SecurityKind::Bond),
                ..PortfolioFilter::default()
            },
        )
        .unwrap();
        assert!(none.lines.is_empty());
        assert_eq!(none.matching, 0);
        assert_eq!(none.empty, Some(PORTFOLIO_EMPTY_FILTERS));
    }

    /// Un archivio senza titoli e un registro oltre il limite si dichiarano
    /// senza inventare righe.
    #[test]
    fn register_declares_empty_archive_and_the_row_limit() {
        let empty = Store::in_memory(SecretKey::from_bytes([12_u8; 32])).unwrap();
        let register = portfolio_register(
            &empty,
            date(2026, 2, 15),
            Currency::EUR,
            PortfolioFilter::default(),
        )
        .unwrap();
        assert!(register.lines.is_empty());
        assert_eq!(register.empty, Some(PORTFOLIO_EMPTY_ARCHIVE));
        assert_eq!(register.total_value.minor(), 0);

        let mut store = Store::in_memory(SecretKey::from_bytes([13_u8; 32])).unwrap();
        let broker = Account::new(
            AccountKind::SecurityHolding,
            "Titoli",
            Currency::EUR,
            date(2026, 1, 1),
        );
        store.insert_account(&broker).unwrap();
        for index in 0..101 {
            let security = Security::new(
                format!("Strumento {index}"),
                SecurityKind::Etf,
                Currency::EUR,
            );
            store.insert_security(&security).unwrap();
            store
                .insert_lot(&Lot::new(
                    security.id,
                    broker.id,
                    Decimal::ONE,
                    Decimal::from(100),
                    Currency::EUR,
                    date(2026, 1, 1),
                ))
                .unwrap();
        }
        let register = portfolio_register(
            &store,
            date(2026, 2, 15),
            Currency::EUR,
            PortfolioFilter::default(),
        )
        .unwrap();
        assert_eq!(register.matching, 101);
        assert_eq!(register.lines.len(), PORTFOLIO_LIMIT);
        assert!(register.truncated);
        assert_eq!(register.empty, None);
    }
}
