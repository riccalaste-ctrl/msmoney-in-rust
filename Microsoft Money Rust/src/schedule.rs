//! schedule.rs — la politica delle scadenze periodiche.
//!
//! Un solo posto sa come si conta una rata: unità, intervallo e giorno
//! d'ancoraggio. Il lettore `.mny` lo usa per importare, l'archivio per
//! conservare l'ancoraggio, la pagina Pagamenti per elencare le occorrenze e
//! le azioni («Reg. pagamento», «Ignora operazione», pagamento automatico) per
//! passare alla successiva. Prima di questo modulo la stessa aritmetica era
//! rifatta in tre punti e due di essi perdevano il giorno d'ancoraggio.

use chrono::{Datelike, Days, Months, NaiveDate};

/// Unità di ripetizione di una serie. `Once` = una sola volta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Once,
    Weekly,
    Monthly,
    Quarterly,
    Yearly,
}

impl Unit {
    /// Le unità nell'ordine in cui le elencano i moduli.
    pub const ALL: [Unit; 5] = [
        Unit::Once,
        Unit::Weekly,
        Unit::Monthly,
        Unit::Quarterly,
        Unit::Yearly,
    ];

    /// Chiave salvata nella colonna `recurrence`.
    pub fn key(self) -> &'static str {
        match self {
            Unit::Once => "none",
            Unit::Weekly => "weekly",
            Unit::Monthly => "monthly",
            Unit::Quarterly => "quarterly",
            Unit::Yearly => "yearly",
        }
    }

    /// Dalla chiave salvata: vuoto, sconosciuto o «none» = una sola volta.
    pub fn from_key(key: &str) -> Unit {
        match key {
            "weekly" => Unit::Weekly,
            "monthly" => Unit::Monthly,
            "quarterly" => Unit::Quarterly,
            "yearly" => Unit::Yearly,
            _ => Unit::Once,
        }
    }

    /// Posizione in `ALL`, per i moduli a scelta singola.
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|u| *u == self).unwrap_or(0)
    }

    /// Nome dell'unità per la lista delle scadenze.
    pub fn label(self) -> &'static str {
        match self {
            Unit::Once => "Una sola volta",
            Unit::Weekly => "Settimanale",
            Unit::Monthly => "Mensile",
            Unit::Quarterly => "Trimestrale",
            Unit::Yearly => "Annuale",
        }
    }
}

/// Una serie periodica: unità, intervallo e giorno d'ancoraggio.
///
/// `anchor_day` è il giorno del mese della prima rata (1..=31): è quello che
/// riporta il 31 al 31 anche dopo un mese corto. Senza, una serie nata il 31
/// gennaio avanzava a 29 febbraio e poi restava sul 29, slittando per sempre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Schedule {
    unit: Unit,
    every: u32,
    anchor_day: u32,
}

impl Schedule {
    pub fn new(unit: Unit, every: u32, anchor_day: u32) -> Schedule {
        Schedule {
            unit,
            every: every.max(1),
            anchor_day: anchor_day.clamp(1, 31),
        }
    }

    pub fn unit(&self) -> Unit {
        self.unit
    }

    pub fn every(&self) -> u32 {
        self.every
    }

    pub fn anchor_day(&self) -> u32 {
        self.anchor_day
    }

    /// Data della `index`-esima rata a partire da `from` (`0` = `from` stesso).
    ///
    /// Il giorno torna quello d'ancoraggio quando il mese lo consente e
    /// altrimenti resta l'ultimo del mese: 31/01 → 29/02 → 31/03 → 30/04.
    pub fn occurrence(&self, from: NaiveDate, index: u32) -> Option<NaiveDate> {
        let step = self.every.saturating_mul(index);
        if step == 0 {
            return Some(from);
        }
        match self.unit {
            Unit::Once => None,
            Unit::Weekly => from.checked_add_days(Days::new(7 * step as u64)),
            Unit::Monthly => add_months(from, step, self.anchor_day),
            Unit::Quarterly => add_months(from, step.saturating_mul(3), self.anchor_day),
            Unit::Yearly => add_months(from, step.saturating_mul(12), self.anchor_day),
        }
    }

    /// Data della rata successiva a `from`.
    pub fn next(&self, from: NaiveDate) -> Option<NaiveDate> {
        self.occurrence(from, 1)
    }
}

fn add_months(from: NaiveDate, months: u32, anchor_day: u32) -> Option<NaiveDate> {
    let moved = from.checked_add_months(Months::new(months))?;
    moved.with_day(anchor_day.min(last_day_of_month(moved)))
}

fn last_day_of_month(date: NaiveDate) -> u32 {
    let first = date.with_day(1).unwrap_or(date);
    first
        .checked_add_months(Months::new(1))
        .and_then(|next| next.pred_opt())
        .map(|last| last.day())
        .unwrap_or(date.day())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn il_giorno_di_ancoraggio_torna_dopo_i_mesi_corti() {
        let s = Schedule::new(Unit::Monthly, 1, 31);
        let start = date(2000, 1, 31);
        let dates: Vec<String> = (0..8)
            .map(|n| s.occurrence(start, n).unwrap().to_string())
            .collect();
        assert_eq!(
            dates,
            vec![
                "2000-01-31",
                "2000-02-29",
                "2000-03-31",
                "2000-04-30",
                "2000-05-31",
                "2000-06-30",
                "2000-07-31",
                "2000-08-31",
            ]
        );
        // Anche partendo dalla rata già scivolata a fine febbraio.
        assert_eq!(s.next(date(2000, 2, 29)).unwrap(), date(2000, 3, 31));
    }

    #[test]
    fn intervallo_e_unita() {
        let bimonthly = Schedule::new(Unit::Monthly, 2, 1);
        assert_eq!(bimonthly.next(date(2000, 3, 1)).unwrap(), date(2000, 5, 1));
        assert_eq!(
            bimonthly.occurrence(date(2000, 3, 1), 3).unwrap(),
            date(2000, 9, 1)
        );
        let fortnightly = Schedule::new(Unit::Weekly, 2, 1);
        assert_eq!(fortnightly.next(date(2000, 3, 1)).unwrap(), date(2000, 3, 15));
        assert_eq!(
            Schedule::new(Unit::Quarterly, 2, 15)
                .next(date(2000, 1, 15))
                .unwrap(),
            date(2000, 7, 15)
        );
        assert_eq!(
            Schedule::new(Unit::Yearly, 1, 31)
                .next(date(2000, 1, 31))
                .unwrap(),
            date(2001, 1, 31)
        );
    }

    #[test]
    fn una_sola_volta_non_avanza() {
        let once = Schedule::new(Unit::Once, 1, 15);
        assert_eq!(once.occurrence(date(2000, 1, 15), 0), Some(date(2000, 1, 15)));
        assert!(once.next(date(2000, 1, 15)).is_none());
    }

    #[test]
    fn chiavi_e_nomi_delle_unita() {
        for unit in Unit::ALL {
            assert_eq!(Unit::from_key(unit.key()), unit);
            assert_eq!(Unit::ALL[unit.index()], unit);
        }
        // «biweekly» era una chiave che nessuno sapeva avanzare: ora vale
        // l'unità settimanale ripetuta.
        assert_eq!(Unit::from_key(""), Unit::Once);
        assert_eq!(Unit::from_key("sconosciuta"), Unit::Once);
        assert_eq!(Unit::Monthly.label(), "Mensile");
    }
}
