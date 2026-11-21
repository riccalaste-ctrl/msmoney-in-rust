//! engine/investments.rs — contabilità dei conti titoli.
//!
//! Le posizioni sono tenute a lotti: ogni acquisto (o reinvestimento) crea un
//! lotto con data, quote e costo di carico; ogni vendita consuma i lotti in
//! ordine FIFO e genera una riga di plusvalenza/minusvalenza. I frazionamenti
//! moltiplicano le quote lasciando invariato il costo complessivo, come fa
//! Microsoft Money quando si registra un frazionamento azionario.
//!
//! Tutti gli importi sono `Money` (centesimi interi): il costo consumato viene
//! ripartito in proporzione alle quote e arrotondato al centesimo, così la
//! somma dei lotti residui coincide sempre con il costo della posizione.

use std::collections::HashMap;

use chrono::NaiveDate;

use crate::arith::{div_round, Rounding};
use crate::model::{Holding, InvestKind, InvestmentTx, Security};
use crate::money::{shares_x4, Money, Price};

/// Lotto di acquisto di una posizione.
#[derive(Clone, Debug, PartialEq)]
pub struct Lot {
    pub date: NaiveDate,
    pub shares: f64,
    pub cost: Money,
}

/// Posizione calcolata di un titolo in un conto.
#[derive(Clone, Debug, Default)]
pub struct Position {
    pub account_id: i64,
    pub security_id: i64,
    pub shares: f64,
    pub cost_basis: Money,
    /// Plusvalenze/minusvalenze realizzate dall'apertura della posizione.
    pub realized: Money,
    pub lots: Vec<Lot>,
}

impl Position {
    /// Costo medio unitario (zero se non ci sono quote).
    pub fn average_cost(&self) -> Money {
        let shares = shares_x4(self.shares);
        if shares == 0 {
            Money::ZERO
        } else {
            // Costo per quota in centesimi: costo × 10.000 / quote a 1/10000.
            Money(div_round(
                self.cost_basis.cents() as i128 * 10_000,
                shares as i128,
                Rounding::HalfUp,
            ) as i64)
        }
    }

    /// Ricalcola quote e costo dai lotti.
    pub fn recompute(&mut self) {
        self.shares = self.lots.iter().map(|l| l.shares).sum();
        self.cost_basis = self.lots.iter().map(|l| l.cost).sum();
    }

    /// Valore di mercato e guadagno (valore meno costo di carico) al prezzo
    /// dato: è la coppia che il portafoglio e la Home mostrano.
    pub fn market(&self, price: Price) -> (Money, Money) {
        let value = price.value(self.shares);
        (value, value - self.cost_basis)
    }

    /// Valore della posizione al 1° gennaio dell'anno indicato: le quote
    /// possedute allora al prezzo di allora, quelle comprate nell'anno al
    /// loro costo di carico (una posizione nuova non ha un prezzo di ieri).
    pub fn year_base(&self, price: Price, year: i32) -> Money {
        let Some(first) = NaiveDate::from_ymd_opt(year, 1, 1) else {
            return Money::ZERO;
        };
        self.lots
            .iter()
            .map(|lot| {
                if lot.date < first {
                    price.value(lot.shares)
                } else {
                    lot.cost
                }
            })
            .sum()
    }
}

/// Riga di plusvalenza/minusvalenza realizzata.
#[derive(Clone, Debug)]
pub struct GainRow {
    pub date: NaiveDate,
    pub account_id: i64,
    pub security_id: i64,
    pub shares: f64,
    pub proceeds: Money,
    pub cost: Money,
}

impl GainRow {
    pub fn gain(&self) -> Money {
        self.proceeds - self.cost
    }
}

/// Libro completo di un archivio: posizioni e plusvalenze realizzate.
#[derive(Clone, Debug, Default)]
pub struct InvestBook {
    pub positions: Vec<Position>,
    pub gains: Vec<GainRow>,
}

impl InvestBook {
    pub fn position(&self, account_id: i64, security_id: i64) -> Option<&Position> {
        self.positions
            .iter()
            .find(|p| p.account_id == account_id && p.security_id == security_id)
    }

    pub fn realized_total(&self) -> Money {
        self.gains.iter().map(|g| g.gain()).sum()
    }

    /// Valore di mercato dato il prezzo per titolo.
    pub fn market_value(&self, prices: &HashMap<i64, Price>) -> Money {
        self.positions
            .iter()
            .map(|p| {
                prices
                    .get(&p.security_id)
                    .copied()
                    .unwrap_or_default()
                    .value(p.shares)
            })
            .sum()
    }

    /// Rendita dall'inizio dell'anno: variazione percentuale del valore del
    /// portafoglio dal 1° gennaio a oggi, base `year_base` per posizione.
    /// `None` quando non c'è una base su cui misurare.
    pub fn year_to_date(&self, securities: &[Security], year: i32) -> Option<f64> {
        let mut base = Money::ZERO;
        let mut now = Money::ZERO;
        for p in &self.positions {
            if p.shares.abs() < 1e-9 {
                continue;
            }
            let Some(sec) = securities.iter().find(|s| s.id == p.security_id) else {
                continue;
            };
            now += sec.price.value(p.shares);
            base += p.year_base(sec.prev_year_close, year);
        }
        if base.is_zero() {
            None
        } else {
            Some((now - base).units() / base.units() * 100.0)
        }
    }
}

/// Consuma `shares` quote dai lotti FIFO e restituisce il costo consumato.
fn consume_fifo(lots: &mut Vec<Lot>, shares: f64) -> (f64, Money) {
    let mut remaining = if shares.is_finite() && shares > 0.0 {
        shares
    } else {
        0.0
    };
    let mut sold = 0.0;
    let mut cost = Money::ZERO;
    while remaining > 1e-9 && !lots.is_empty() {
        let lot = &mut lots[0];
        if lot.shares <= 1e-9 {
            lots.remove(0);
            continue;
        }
        let take = remaining.min(lot.shares);
        let consumed = if take >= lot.shares - 1e-9 {
            // Lotto esaurito: si consuma l'intero costo per non lasciare residui.
            lot.cost
        } else {
            // Costo del lotto ripartito in proporzione alle quote prese, con
            // entrambe le quantità a 1/10000: il centesimo non si perde.
            Money(div_round(
                lot.cost.cents() as i128 * shares_x4(take) as i128,
                shares_x4(lot.shares).max(1) as i128,
                Rounding::HalfUp,
            ) as i64)
        };
        cost += consumed;
        lot.cost -= consumed;
        lot.shares -= take;
        sold += take;
        remaining -= take;
        if lot.shares <= 1e-9 {
            lots.remove(0);
        }
    }
    (sold, cost)
}

/// Costo di un acquisto: importo assoluto se presente, altrimenti quote × prezzo.
fn purchase_cost(tx: &InvestmentTx) -> Money {
    if !tx.amount.is_zero() {
        tx.amount.abs()
    } else {
        tx.price.value(tx.shares) + tx.fee.abs()
    }
}

/// Ripartisce una variazione di costo sui lotti esistenti, in proporzione al
/// costo di ciascuno. L'ultimo lotto assorbe l'arrotondamento, così la somma
/// dei lotti coincide sempre con il costo della posizione.
fn adjust_cost(lots: &mut [Lot], delta: Money) {
    if delta.is_zero() || lots.is_empty() {
        return;
    }
    let total: i64 = lots.iter().map(|l| l.cost.cents()).sum();
    if total <= 0 {
        return;
    }
    let mut assigned = Money::ZERO;
    let last = lots.len() - 1;
    for (i, lot) in lots.iter_mut().enumerate() {
        let part = if i == last {
            delta - assigned
        } else {
            Money::from_cents((delta.cents() as i128 * lot.cost.cents() as i128 / total as i128) as i64)
        };
        lot.cost = (lot.cost + part).max(Money::ZERO);
        assigned += part;
    }
}

/// Applica un movimento alla posizione, consumando i lotti FIFO.
pub fn apply_tx(pos: &mut Position, tx: &InvestmentTx, gains: &mut Vec<GainRow>) {
    if tx.account_id != pos.account_id || tx.security_id != pos.security_id {
        return;
    }
    if !tx.shares.is_finite() {
        return;
    }
    match tx.kind {
        InvestKind::Buy | InvestKind::Reinvest | InvestKind::AddShares => {
            if tx.shares <= 0.0 {
                return;
            }
            pos.lots.push(Lot {
                date: tx.date,
                shares: tx.shares,
                cost: purchase_cost(tx),
            });
            pos.lots.sort_by_key(|l| l.date);
        }
        InvestKind::Sell | InvestKind::RemoveShares => {
            if tx.shares <= 0.0 {
                return;
            }
            let requested = tx.shares;
            let (sold, cost) = consume_fifo(&mut pos.lots, requested);
            if sold <= 0.0 {
                pos.recompute();
                return;
            }
            let gross = if !tx.amount.is_zero() {
                if (sold - requested).abs() < 1e-9 {
                    tx.amount.abs()
                } else {
                    // Incasso parziale in proporzione alle quote vendute.
                    Money(div_round(
                        tx.amount.abs().cents() as i128 * shares_x4(sold) as i128,
                        shares_x4(requested).max(1) as i128,
                        Rounding::HalfUp,
                    ) as i64)
                }
            } else {
                tx.price.value(sold) - tx.fee.abs()
            };
            let gain = gross - cost;
            pos.realized += gain;
            gains.push(GainRow {
                date: tx.date,
                account_id: tx.account_id,
                security_id: tx.security_id,
                shares: sold,
                proceeds: gross,
                cost,
            });
        }
        InvestKind::Split => {
            let ratio = tx.shares;
            if ratio <= 0.0 || !ratio.is_finite() {
                return;
            }
            // Il rapporto di frazionamento arriva come numero (2, 1,5, 0,5): si
            // fissa a 1e-6 e le quote si moltiplicano a 1/10000 con un solo
            // arrotondamento. Con il `f64` diretto 1,5×10 quote diventavano
            // 15,000000000000002 e il costo per quota usciva sfasato.
            let ratio_e6 = crate::arith::scale_decimal(ratio, 6);
            for lot in pos.lots.iter_mut() {
                let quote_x4 = crate::arith::div_round(
                    crate::money::shares_x4(lot.shares) as i128 * ratio_e6,
                    1_000_000,
                    crate::arith::Rounding::HalfUp,
                ) as i64;
                lot.shares = quote_x4 as f64 / 10_000.0;
            }
        }
        InvestKind::Adjust => {
            // `shares` è la variazione delle quote, `amount` la variazione del
            // costo di carico. Nessuno dei due muove denaro dal conto.
            let delta = tx.shares;
            if !delta.is_finite() {
                return;
            }
            if delta > 1e-9 {
                let cost = if !tx.amount.is_zero() {
                    tx.amount
                } else {
                    tx.price.value(delta)
                };
                if cost.cents() >= 0 {
                    pos.lots.push(Lot {
                        date: tx.date,
                        // Anche una rettifica entra a 1/10000: le quote del
                        // lotto devono stare sulla stessa scala del FIFO.
                        shares: crate::money::shares_x4(delta) as f64 / 10_000.0,
                        cost,
                    });
                    pos.lots.sort_by_key(|l| l.date);
                } else {
                    pos.lots.push(Lot {
                        date: tx.date,
                        shares: crate::money::shares_x4(delta) as f64 / 10_000.0,
                        cost: Money::ZERO,
                    });
                    pos.lots.sort_by_key(|l| l.date);
                    adjust_cost(&mut pos.lots, cost);
                }
            } else if delta < -1e-9 {
                // Le quote tolte consumano i lotti senza plusvalenza: una
                // rettifica non è una vendita.
                consume_fifo(&mut pos.lots, -delta);
                adjust_cost(&mut pos.lots, tx.amount);
            } else {
                adjust_cost(&mut pos.lots, tx.amount);
            }
        }
    }
    pos.recompute();
}

/// Costruisce il libro completo dell'archivio.
///
/// Le righe di `holdings` sono i lotti di apertura; i movimenti vengono
/// applicati in ordine cronologico, a parità di data secondo l'identificativo.
pub fn book(holdings: &[Holding], txs: &[InvestmentTx]) -> InvestBook {
    let mut book = InvestBook::default();
    let mut index: HashMap<(i64, i64), usize> = HashMap::new();

    let mut openings: Vec<&Holding> = holdings.iter().collect();
    openings.sort_by_key(|h| (h.account_id, h.security_id, h.date, h.id));
    for h in openings {
        let key = (h.account_id, h.security_id);
        let i = *index.entry(key).or_insert_with(|| {
            book.positions.push(Position {
                account_id: h.account_id,
                security_id: h.security_id,
                ..Default::default()
            });
            book.positions.len() - 1
        });
        if h.shares > 0.0 {
            book.positions[i].lots.push(Lot {
                date: h.date,
                shares: h.shares,
                cost: h.cost_basis,
            });
            book.positions[i].recompute();
        }
    }

    let mut ordered: Vec<&InvestmentTx> = txs.iter().collect();
    ordered.sort_by_key(|t| (t.date, t.id));
    for t in ordered {
        let key = (t.account_id, t.security_id);
        let i = *index.entry(key).or_insert_with(|| {
            book.positions.push(Position {
                account_id: t.account_id,
                security_id: t.security_id,
                ..Default::default()
            });
            book.positions.len() - 1
        });
        apply_tx(&mut book.positions[i], t, &mut book.gains);
    }
    book
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2000, 1, d).unwrap()
    }

    fn buy(id: i64, date: NaiveDate, shares: f64, amount: i64) -> InvestmentTx {
        let mut tx = InvestmentTx::new(1, 10, date, InvestKind::Buy);
        tx.id = id;
        tx.shares = shares;
        tx.amount = Money::from_units(amount);
        tx
    }

    fn sell(id: i64, date: NaiveDate, shares: f64, amount: i64) -> InvestmentTx {
        let mut tx = InvestmentTx::new(1, 10, date, InvestKind::Sell);
        tx.id = id;
        tx.shares = shares;
        tx.amount = Money::from_units(amount);
        tx
    }

    fn empty_position() -> Position {
        Position {
            account_id: 1,
            security_id: 10,
            ..Default::default()
        }
    }

    #[test]
    fn prezzi_movimenti_calcolano_costi_e_incassi_dopo_le_quote() {
        let mut pos = empty_position();
        let mut gains = Vec::new();
        let mut acquisto = InvestmentTx::new(1, 10, day(1), InvestKind::Buy);
        acquisto.shares = 72.0;
        acquisto.price = Price::from_milli(13_878);
        acquisto.fee = Money::from_cents(10);
        apply_tx(&mut pos, &acquisto, &mut gains);
        assert_eq!(pos.cost_basis, Money::from_cents(99_932));
        let mut vendita = InvestmentTx::new(1, 10, day(2), InvestKind::Sell);
        vendita.shares = 20.0;
        vendita.price = Price::from_milli(14_123);
        vendita.fee = Money::from_cents(10);
        apply_tx(&mut pos, &vendita, &mut gains);
        assert_eq!(gains[0].proceeds, Money::from_cents(28_236));
        assert_eq!(gains[0].cost, Money::from_cents(27_759));
    }

    #[test]
    fn fifo_su_due_lotti_con_vendita_parziale() {
        let mut pos = empty_position();
        let mut gains = Vec::new();
        apply_tx(&mut pos, &buy(1, day(1), 100.0, 1_000), &mut gains);
        apply_tx(&mut pos, &buy(2, day(2), 100.0, 2_000), &mut gains);
        assert_eq!(pos.shares, 200.0);
        assert_eq!(pos.cost_basis, Money::from_units(3_000));

        apply_tx(&mut pos, &sell(3, day(3), 150.0, 3_000), &mut gains);
        assert_eq!(pos.shares, 50.0);
        assert_eq!(gains[0].cost, Money::from_units(2_000));
        assert_eq!(gains[0].proceeds, Money::from_units(3_000));
        assert_eq!(gains[0].gain(), Money::from_units(1_000));
        assert_eq!(pos.cost_basis, Money::from_units(1_000));
        assert_eq!(pos.realized, Money::from_units(1_000));
    }

    #[test]
    fn frazionamento_seguito_da_vendita() {
        let mut pos = empty_position();
        let mut gains = Vec::new();
        apply_tx(&mut pos, &buy(1, day(1), 10.0, 1_000), &mut gains);

        let mut split = InvestmentTx::new(1, 10, day(2), InvestKind::Split);
        split.id = 2;
        split.shares = 2.0;
        apply_tx(&mut pos, &split, &mut gains);
        assert_eq!(pos.shares, 20.0);
        assert_eq!(pos.cost_basis, Money::from_units(1_000));

        apply_tx(&mut pos, &sell(3, day(3), 20.0, 3_000), &mut gains);
        assert_eq!(pos.shares, 0.0);
        assert_eq!(pos.cost_basis, Money::ZERO);
        assert_eq!(gains[0].cost, Money::from_units(1_000));
        assert_eq!(gains[0].gain(), Money::from_units(2_000));
    }

    #[test]
    fn contatore_plusvalenze_realizzate() {
        let mut pos = empty_position();
        let mut gains = Vec::new();
        apply_tx(&mut pos, &buy(1, day(1), 100.0, 1_000), &mut gains);
        apply_tx(&mut pos, &sell(2, day(2), 50.0, 600), &mut gains);
        apply_tx(&mut pos, &sell(3, day(3), 50.0, 450), &mut gains);
        let total: Money = gains.iter().map(|g| g.gain()).sum();
        assert_eq!(total, Money::from_units(50));
        assert_eq!(pos.realized, Money::from_units(50));
        assert_eq!(pos.shares, 0.0);
        assert_eq!(pos.cost_basis, Money::ZERO);
    }

    #[test]
    fn libro_raggruppa_titoli_e_conti() {
        let holdings = vec![Holding {
            id: 1,
            account_id: 1,
            security_id: 10,
            shares: 5.0,
            cost_basis: Money::from_units(500),
            date: day(1),
        }];
        let mut other = InvestmentTx::new(2, 11, day(2), InvestKind::Buy);
        other.id = 2;
        other.shares = 3.0;
        other.amount = Money::from_units(-300);
        let mut same = buy(3, day(3), 5.0, 600);
        same.id = 3;

        let book = book(&holdings, &[other, same]);
        assert_eq!(book.positions.len(), 2);
        let first = book.position(1, 10).unwrap();
        assert_eq!(first.shares, 10.0);
        assert_eq!(first.cost_basis, Money::from_units(1_100));
        let second = book.position(2, 11).unwrap();
        assert_eq!(second.shares, 3.0);
        assert_eq!(second.cost_basis, Money::from_units(300));

        let mut prices = HashMap::new();
        prices.insert(10, Price::from_float(150.0));
        prices.insert(11, Price::from_float(200.0));
        assert_eq!(book.market_value(&prices), Money::from_units(2_100));
    }

    #[test]
    fn vendita_oltre_le_quote_viene_limitata() {
        let mut pos = empty_position();
        let mut gains = Vec::new();
        apply_tx(&mut pos, &buy(1, day(1), 10.0, 1_000), &mut gains);
        apply_tx(&mut pos, &sell(2, day(2), 50.0, 5_000), &mut gains);
        assert_eq!(pos.shares, 0.0);
        assert_eq!(pos.cost_basis, Money::ZERO);
        assert_eq!(gains.len(), 1);
        assert_eq!(gains[0].proceeds, Money::from_units(1_000));
        assert_eq!(gains[0].gain(), Money::ZERO);
        assert!(pos.lots.is_empty());
    }

    #[test]
    fn rettifica_aggiunge_quote_e_costo() {
        let mut pos = empty_position();
        let mut gains = Vec::new();
        apply_tx(&mut pos, &buy(1, day(1), 10.0, 1_000), &mut gains);

        let mut adjust = InvestmentTx::new(1, 10, day(2), InvestKind::Adjust);
        adjust.id = 2;
        adjust.shares = 5.0;
        adjust.amount = Money::from_units(600);
        apply_tx(&mut pos, &adjust, &mut gains);
        assert_eq!(pos.shares, 15.0);
        assert_eq!(pos.cost_basis, Money::from_units(1_600));
        assert!(gains.is_empty());

        // Rettifica in diminuzione: escono 5 quote al costo medio, senza
        // plusvalenza, e il costo scende di 100.
        let mut down = InvestmentTx::new(1, 10, day(3), InvestKind::Adjust);
        down.id = 3;
        down.shares = -5.0;
        down.amount = Money::from_units(-100);
        apply_tx(&mut pos, &down, &mut gains);
        assert_eq!(pos.shares, 10.0);
        assert!(gains.is_empty());
        // Le 5 quote escono dal primo lotto (500), poi 100 di rettifica:
        // 1.600 - 500 - 100 = 1.000.
        assert_eq!(pos.cost_basis, Money::from_units(1_000));
    }

    #[test]
    fn rettifica_di_solo_costo() {
        let mut pos = empty_position();
        let mut gains = Vec::new();
        apply_tx(&mut pos, &buy(1, day(1), 10.0, 1_000), &mut gains);
        let mut adjust = InvestmentTx::new(1, 10, day(2), InvestKind::Adjust);
        adjust.id = 2;
        adjust.shares = 0.0;
        adjust.amount = Money::from_units(-250);
        apply_tx(&mut pos, &adjust, &mut gains);
        assert_eq!(pos.shares, 10.0);
        assert_eq!(pos.cost_basis, Money::from_units(750));
        assert!(gains.is_empty());
    }

    #[test]
    fn movimenti_non_validi_ignorati() {
        let mut pos = empty_position();
        let mut gains = Vec::new();
        let mut zero = buy(1, day(1), 0.0, 100);
        zero.shares = 0.0;
        apply_tx(&mut pos, &zero, &mut gains);
        let mut split = InvestmentTx::new(1, 10, day(2), InvestKind::Split);
        split.shares = -2.0;
        apply_tx(&mut pos, &split, &mut gains);
        assert_eq!(pos.shares, 0.0);
        assert!(gains.is_empty());
        assert_eq!(pos.average_cost(), Money::ZERO);
    }
}
