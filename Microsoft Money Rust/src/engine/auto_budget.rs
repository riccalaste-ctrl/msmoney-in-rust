//! auto_budget.rs — «Budget automatico» (`mnyob99` 12115).
//!
//! Dalla spesa realmente registrata in un intervallo di date si ricava la
//! quota mensile di ogni categoria e la si propone come budget. Il motore è
//! puro: prende i totali già calcolati dal database e restituisce l'elenco
//! delle categorie con l'importo da scrivere, così la finestra può mostrare
//! un'anteprima senza toccare l'archivio.

use crate::arith::{div_round, round_to_step, Rounding as RoundMode};
use crate::model::{CategoryKind, CategoryTotal};
use crate::money::Money;

/// Arrotondamento scelto nell'omonimo riquadro della finestra originale:
/// le quattro voci del template sono «Non arrotondare», «Cento lire»,
/// «Mille lire» e «Diecimila lire».
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rounding {
    None,
    Hundred,
    Thousand,
    TenThousand,
}

impl Rounding {
    /// Le voci nell'ordine del template, dalla più fine alla più grossolana.
    pub const ALL: [(&'static str, Rounding); 4] = [
        ("Non arrotondare", Rounding::None),
        ("Cento lire", Rounding::Hundred),
        ("Mille lire", Rounding::Thousand),
        ("Diecimila lire", Rounding::TenThousand),
    ];

    /// Passo dell'arrotondamento in centesimi (0 = nessuno).
    pub fn step_cents(self) -> i64 {
        match self {
            Rounding::None => 0,
            // Le lire non hanno decimali: «cento lire» sono 100 unità.
            Rounding::Hundred => 100 * 100,
            Rounding::Thousand => 1_000 * 100,
            Rounding::TenThousand => 10_000 * 100,
        }
    }

    /// Arrotonda al multiplo più vicino, senza perdere il segno.
    ///
    /// La regola vive in `arith::round_to_step`: mezzo verso l'esterno, così
    /// 104.700 resta 104.700 col passo di cento lire e −2.400 diventa −2.000
    /// col passo di mille.
    pub fn apply(self, amount: Money) -> Money {
        let step = self.step_cents();
        if step <= 0 {
            return amount;
        }
        Money::from_cents(round_to_step(amount.cents(), step))
    }
}

/// Cosa scrivere: solo le categorie ancora senza budget, tutte, oppure quelle
/// spuntate a mano (la terza voce del template apre l'elenco delle categorie).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    OnlyWithoutBudget,
    All,
    Selected,
}

impl Scope {
    pub const ALL: [(&'static str, Scope); 3] = [
        ("Solo categorie senza budget", Scope::OnlyWithoutBudget),
        ("Tutte le categorie", Scope::All),
        ("Seleziona categorie...", Scope::Selected),
    ];
}

/// Mesi di calendario toccati dall'intervallo: serve a dividere il totale per
/// ottenere una quota mensile. Un intervallo dentro un solo mese vale 1.
pub fn months_span(from: chrono::NaiveDate, to: chrono::NaiveDate) -> u32 {
    use chrono::Datelike;
    if to < from {
        return 0;
    }
    let months = (to.year() - from.year()) * 12 + to.month() as i32 - from.month() as i32;
    (months + 1).max(1) as u32
}

/// Quota mensile di una categoria: spesa del periodo divisa per i mesi, poi
/// arrotondata come chiesto. Le uscite arrivano negative e tornano positive,
/// perché un budget si esprime come importo da spendere.
pub fn monthly_share(spent: Money, months: u32, rounding: Rounding) -> Money {
    if months == 0 {
        return Money::ZERO;
    }
    let cents = spent.cents().abs();
    // Divisione arrotondata al centesimo (half-up) dalla regola unica di
    // `arith`: la formula precedente, `(cents + mesi/2) / mesi`, dava lo stesso
    // risultato ma la regola era implicita e diversa da quella del resto del
    // programma. Ora è una sola.
    let share = div_round(cents as i128, months as i128, RoundMode::HalfUp) as i64;
    rounding.apply(Money::from_cents(share))
}

/// Elenco delle categorie con la quota mensile proposta, nell'ordine in cui
/// compaiono nella pagina Budget (le più pesanti per prime).
///
/// Restano fuori le entrate (non si «spende» un budget di entrata, e il
/// template parla di spese) e i trasferimenti, che non sono né l'una né
/// l'altra cosa. Le quote a zero non producono righe: scrivere uno zero è
/// come non scrivere nulla, ma confonderebbe l'anteprima.
pub fn plan(
    rows: &[CategoryTotal],
    months: u32,
    rounding: Rounding,
    keep: impl Fn(i64) -> bool,
) -> Vec<(i64, Money)> {
    let mut out: Vec<(i64, Money)> = rows
        .iter()
        .filter(|r| r.kind == CategoryKind::Expense)
        .filter(|r| keep(r.category_id))
        .map(|r| (r.category_id, monthly_share(r.actual, months, rounding)))
        .filter(|(_, amount)| !amount.is_zero())
        .collect();
    out.sort_by(|a, b| b.1.cents().cmp(&a.1.cents()).then(a.0.cmp(&b.0)));
    out
}

/// Totale mensile delle quote proposte, per l'anteprima nella finestra.
pub fn plan_total(plan: &[(i64, Money)]) -> Money {
    plan.iter().map(|(_, amount)| *amount).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn row(id: i64, kind: CategoryKind, actual: Money) -> CategoryTotal {
        CategoryTotal {
            category_id: id,
            name: format!("Categoria {id}"),
            kind,
            budget: Money::ZERO,
            actual,
            count: 1,
        }
    }

    #[test]
    fn mesi_di_calendario_toccati() {
        assert_eq!(months_span(date(2026, 1, 1), date(2026, 1, 31)), 1);
        assert_eq!(months_span(date(2026, 1, 15), date(2026, 3, 2)), 3);
        assert_eq!(months_span(date(2025, 11, 1), date(2026, 1, 1)), 3);
        assert_eq!(months_span(date(2026, 5, 1), date(2026, 4, 1)), 0);
    }

    /// Tre mesi da 900.000 lire di spesa fanno 300.000 al mese.
    #[test]
    fn quota_mensile_divida_per_i_mesi() {
        let share = monthly_share(Money::from_units(-900_000), 3, Rounding::None);
        assert_eq!(share, Money::from_units(300_000));
    }

    /// L'arrotondamento è quello del riquadro, e non perde il segno.
    #[test]
    fn arrotondamenti_delle_quattro_voci() {
        let amount = Money::from_units(104_730);
        assert_eq!(Rounding::None.apply(amount), amount);
        assert_eq!(Rounding::Hundred.apply(amount), Money::from_units(104_700));
        assert_eq!(Rounding::Thousand.apply(amount), Money::from_units(105_000));
        assert_eq!(Rounding::TenThousand.apply(amount), Money::from_units(100_000));
        assert_eq!(
            Rounding::Thousand.apply(Money::from_units(-2_400)),
            Money::from_units(-2_000),
            "il segno resta quello dell'importo"
        );
        assert_eq!(Rounding::Thousand.apply(Money::ZERO), Money::ZERO);
    }

    /// Solo uscite, e solo le categorie ammesse dalla scelta.
    #[test]
    fn piano_esclude_entrate_trasferimenti_e_zero() {
        let rows = vec![
            row(1, CategoryKind::Expense, Money::from_units(-300_000)),
            row(2, CategoryKind::Income, Money::from_units(1_500_000)),
            row(3, CategoryKind::Transfer, Money::from_units(-50_000)),
            row(4, CategoryKind::Expense, Money::ZERO),
            row(5, CategoryKind::Expense, Money::from_units(-150_000)),
        ];
        let proposed = plan(&rows, 3, Rounding::None, |_| true);
        assert_eq!(
            proposed,
            vec![(1, Money::from_units(100_000)), (5, Money::from_units(50_000))]
        );

        let only_one = plan(&rows, 3, Rounding::None, |id| id == 5);
        assert_eq!(only_one, vec![(5, Money::from_units(50_000))]);

        assert_eq!(plan_total(&proposed), Money::from_units(150_000));
    }

    /// Una categoria con poche lire di media sparisce quando si arrotonda a
    /// diecimila: meglio nessuna riga che un budget fasullo.
    #[test]
    fn arrotondamento_grossolano_scarta_le_quote_minime() {
        let rows = vec![row(1, CategoryKind::Expense, Money::from_units(-3_000))];
        assert_eq!(plan(&rows, 6, Rounding::None, |_| true).len(), 1);
        assert!(plan(&rows, 6, Rounding::TenThousand, |_| true).is_empty());
    }
}
