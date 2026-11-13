//! engine/reconcile.rs — proposta automatica di riconciliazione.
//!
//! Dato il saldo dell'estratto conto e la data dell'estratto, sceglie le
//! operazioni non ancora riconciliate (con data fino all'estratto) la cui
//! somma porta esattamente il saldo del conto al saldo dichiarato dalla banca.
//! Il risultato è un elenco di id da spuntare; nessuna scrittura sul database.

use std::collections::HashMap;

use chrono::NaiveDate;

use crate::model::TxFilter;
use crate::money::Money;
use crate::storage::Db;

/// Massimo numero di operazioni considerate nella ricerca esatta. Oltre questa
/// soglia si usa la scelta golosa (dalla più recente) per non bloccare l'UI.
const MAX_DP_ITEMS: usize = 40;
/// Limite di stati intermedi della programmazione dinamica.
const MAX_DP_STATES: usize = 200_000;

/// Propone le operazioni da riconciliare per un conto.
///
/// Restituisce gli id delle operazioni **non ancora riconciliate** con data
/// minore o uguale a `statement_date` la cui somma, aggiunta al saldo già
/// riconciliato, uguaglia `statement_balance`. Se non esiste una combinazione
/// esatta restituisce un vettore vuoto: meglio nessuna proposta di una
/// proposta sbagliata.
/// Saldo riconciliato di un conto alla data dell'estratto: saldo di apertura
/// più le sole operazioni spuntate fino a quella data. È il numero con cui si
/// confronta il saldo della banca, non il saldo corrente del conto (che
/// comprende anche operazioni future non ancora riconciliate).
pub fn cleared_balance(db: &Db, account_id: i64, statement_date: NaiveDate) -> Money {
    let opening = db
        .accounts()
        .ok()
        .and_then(|list| list.into_iter().find(|a| a.id == account_id))
        .map(|a| a.opening_balance)
        .unwrap_or(Money::ZERO);
    let cleared: Money = db
        .transactions(&TxFilter {
            account_id: Some(account_id),
            ..TxFilter::default()
        })
        .unwrap_or_default()
        .iter()
        .filter(|v| v.tx.cleared && v.tx.date <= statement_date)
        .map(|v| v.tx.amount)
        .sum();
    opening + cleared
}

pub fn propose(
    db: &Db,
    account_id: i64,
    statement_balance: Money,
    statement_date: NaiveDate,
) -> Vec<i64> {
    let filter = TxFilter {
        account_id: Some(account_id),
        ..TxFilter::default()
    };
    let views = match db.transactions(&filter) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };

    // Saldo già riconciliato: apertura + operazioni spuntate.
    let opening = db
        .accounts()
        .ok()
        .and_then(|list| list.into_iter().find(|a| a.id == account_id))
        .map(|a| a.opening_balance)
        .unwrap_or(Money::ZERO);
    // Solo le operazioni riconciliate fino alla data dell'estratto: una
    // operazione spuntata dopo non può entrare nel saldo di quel periodo.
    let cleared: Money = views
        .iter()
        .filter(|v| v.tx.cleared && v.tx.date <= statement_date)
        .map(|v| v.tx.amount)
        .sum();
    let target = statement_balance.cents() as i128 - opening.cents() as i128 - cleared.cents() as i128;
    if target == 0 {
        return Vec::new();
    }

    // Candidate: non riconciliate, data <= estratto, dalla più recente.
    let mut candidates: Vec<(i64, i64)> = views
        .iter()
        .filter(|v| !v.tx.cleared && v.tx.date <= statement_date)
        .map(|v| (v.tx.id, v.tx.amount.cents()))
        .collect();
    candidates.sort_by_key(|(_, cents)| std::cmp::Reverse(cents.unsigned_abs()));

    exact_subset(&candidates, target).unwrap_or_else(|| greedy(&candidates, target))
}

/// Sottoinsieme esatto con programmazione dinamica limitata.
fn exact_subset(items: &[(i64, i64)], target: i128) -> Option<Vec<i64>> {
    if items.is_empty() || items.len() > MAX_DP_ITEMS {
        return None;
    }
    // sum -> (somma precedente, indice dell'elemento aggiunto)
    let mut parent: HashMap<i128, (i128, usize)> = HashMap::new();
    let mut reachable: Vec<i128> = vec![0];
    for (index, (_, value)) in items.iter().enumerate() {
        let mut added = Vec::new();
        for sum in &reachable {
            let next = sum + i128::from(*value);
            if next == target {
                // Ricostruisce il percorso e aggiunge l'elemento corrente.
                let mut out = vec![items[index].0];
                let mut cur = *sum;
                while cur != 0 {
                    let (prev, i) = parent[&cur];
                    out.push(items[i].0);
                    cur = prev;
                }
                return Some(out);
            }
            if !parent.contains_key(&next) && next.abs() <= target.abs().max(1) * 4 {
                parent.insert(next, (*sum, index));
                added.push(next);
            }
        }
        reachable.extend(added);
        if reachable.len() > MAX_DP_STATES {
            return None;
        }
    }
    None
}

/// Ripiego goloso: prende le operazioni dalla più recente senza superare il
/// totale, poi tenta di correggere la differenza con una singola operazione.
fn greedy(items: &[(i64, i64)], target: i128) -> Vec<i64> {
    let sign = if target >= 0 { 1 } else { -1 };
    let mut remaining = target;
    let mut chosen = Vec::new();
    for (id, amount) in items {
        let value = i128::from(*amount);
        if value == 0 {
            continue;
        }
        if sign > 0 && value > 0 && value <= remaining {
            chosen.push(*id);
            remaining -= value;
        } else if sign < 0 && value < 0 && value >= remaining {
            chosen.push(*id);
            remaining -= value;
        }
        if remaining == 0 {
            return chosen;
        }
    }
    if remaining != 0 {
        if let Some((id, _)) = items.iter().find(|(id, v)| i128::from(*v) == remaining && !chosen.contains(id)) {
            chosen.push(*id);
            return chosen;
        }
        return Vec::new();
    }
    chosen
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Account, AccountKind, Transaction};

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    /// DB vuoto con un solo conto corrente: le operazioni hanno una chiave
    /// esterna verso `accounts`, quindi il conto deve esistere.
    fn conto() -> (Db, i64) {
        let db = Db::memory(false).unwrap();
        let mut account = Account::new("Conto", AccountKind::Bank);
        let id = db.save_account(&mut account).unwrap();
        (db, id)
    }

    fn add(db: &Db, account_id: i64, amount: i64, date: NaiveDate, cleared: bool) -> i64 {
        let mut tx = Transaction::new(account_id, date, Money::from_cents(amount));
        tx.cleared = cleared;
        db.save_transaction(&mut tx).unwrap()
    }

    #[test]
    fn ripiego_non_riutilizza_la_stessa_operazione() {
        let mut items = vec![(1, 5), (2, -1), (3, -2)];
        items.extend((4..=41).map(|id| (id, 0)));
        assert!(exact_subset(&items, 10).is_none());
        assert!(greedy(&items, 10).is_empty());
        let (db, account) = conto();
        for (_, amount) in items {
            add(&db, account, amount, day(2026, 1, 1), false);
        }
        assert!(propose(&db, account, Money::from_cents(10), day(2026, 1, 31)).is_empty());
    }

    #[test]
    fn importi_estremi_non_producono_overflow_nella_ricerca() {
        assert_eq!(exact_subset(&[(1, i64::MIN)], i64::MIN as i128), Some(vec![1]));
        assert_eq!(greedy(&[(1, i64::MAX), (2, i64::MAX)], i64::MAX as i128 * 2), vec![1, 2]);
        assert_eq!(exact_subset(&[(1, i64::MAX), (2, i64::MAX)], i64::MAX as i128 * 2), Some(vec![2, 1]));
    }

    #[test]
    fn proposta_esatta_con_piu_operazioni() {
        let (db, account) = conto();
        let a = add(&db, account, -1_000, day(2026, 1, 3), false);
        let b = add(&db, account, -2_500, day(2026, 1, 4), false);
        let _future = add(&db, account, -9_000, day(2026, 2, 1), false);
        let proposal = propose(&db, account, Money::from_cents(-3_500), day(2026, 1, 31));
        let mut sorted = proposal.clone();
        sorted.sort();
        assert_eq!(sorted, vec![a, b]);
    }

    #[test]
    fn nessuna_proposta_se_non_quadra() {
        let (db, account) = conto();
        add(&db, account, -1_000, day(2026, 1, 3), false);
        add(&db, account, -2_500, day(2026, 1, 4), false);
        assert!(propose(&db, account, Money::from_cents(-99), day(2026, 1, 31)).is_empty());
    }

    #[test]
    fn saldo_riconciliato_esclude_le_future() {
        let (db, account) = conto();
        add(&db, account, 5_000, day(2026, 1, 2), true);
        add(&db, account, -1_000, day(2026, 1, 10), true);
        // Spuntata ma di febbraio: non appartiene all'estratto di gennaio.
        add(&db, account, -700, day(2026, 2, 3), true);
        // Non spuntata: non entra nel saldo riconciliato.
        add(&db, account, -300, day(2026, 1, 20), false);
        let balance = cleared_balance(&db, account, day(2026, 1, 31));
        assert_eq!(balance, Money::from_cents(4_000));
    }

    #[test]
    fn proposta_su_saldo_negativo() {
        let (db, account) = conto();
        let a = add(&db, account, -2_000, day(2026, 3, 2), false);
        let b = add(&db, account, -1_500, day(2026, 3, 5), false);
        let proposal = propose(&db, account, Money::from_cents(-3_500), day(2026, 3, 31));
        let mut sorted = proposal.clone();
        sorted.sort();
        assert_eq!(sorted, vec![a, b]);
    }

    #[test]
    fn esclude_riconciliate_e_future() {
        let (db, account) = conto();
        add(&db, account, -1_000, day(2026, 1, 3), true);
        add(&db, account, -2_500, day(2026, 2, 10), false);
        // Il saldo già riconciliato è -1.000: per arrivare a -1.000 non serve
        // nessuna operazione nuova e la proposta resta vuota.
        assert!(propose(&db, account, Money::from_cents(-1_000), day(2026, 1, 31)).is_empty());
        // La sola operazione futura non può essere proposta a gennaio.
        assert!(propose(&db, account, Money::from_cents(-3_500), day(2026, 1, 31)).is_empty());
    }
}
