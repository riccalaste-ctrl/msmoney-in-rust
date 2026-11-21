//! engine/loans.rs — ammortamento prestiti e mutui.
//!
//! Tre metodi, come in Microsoft Money 2000 ITA:
//! - **Francese**: rata costante, quota interessi decrescente.
//! - **Italiano**: quota capitale costante, rata decrescente.
//! - **Scalare**: interessi calcolati sul capitale residuo con rate variabili
//!   (qui rate costanti di capitale + interessi, senza quote frazionarie).
//!
//! Tutta la contabilità è in centesimi interi: la somma delle quote capitale
//! coincide esattamente con il capitale finanziato e il residuo finale è zero.
//!
//! Gli interessi si calcolano sul residuo a 1/10000 (`Cy`) e si arrotondano una
//! volta per rata: moltiplicare direttamente i centesimi per il tasso mensile
//! sposta la quota interessi di un centesimo, e con 60 rate la differenza
//! arriva sul saldo finale.

use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};

use crate::arith::{div_round, scale_decimal, Rounding};
use crate::money::{Cy, Money};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LoanMethod {
    French,
    Italian,
    Scalar,
}

impl LoanMethod {
    pub const ALL: [LoanMethod; 3] = [LoanMethod::French, LoanMethod::Italian, LoanMethod::Scalar];

    pub fn label(self) -> &'static str {
        match self {
            LoanMethod::French => "Francese (rata costante)",
            LoanMethod::Italian => "Italiano (quota capitale costante)",
            LoanMethod::Scalar => "Scalare (interessi sul residuo)",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            LoanMethod::French => "francese",
            LoanMethod::Italian => "italiano",
            LoanMethod::Scalar => "scalare",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "italiano" | "italian" => LoanMethod::Italian,
            "scalare" | "scalar" => LoanMethod::Scalar,
            _ => LoanMethod::French,
        }
    }
}

#[derive(Clone, Debug)]
pub struct LoanParams {
    pub principal: Money,
    /// Tasso annuo nominale in percentuale (es. 5.25).
    pub annual_rate: f64,
    pub months: u32,
    pub method: LoanMethod,
    pub start: NaiveDate,
    /// Rata extra mensile (solo francese/italiano), applicata al capitale.
    pub extra_payment: Money,
    /// Spese accessorie mensili (assicurazioni, imposte) aggiunte al
    /// pagamento: non riducono il capitale e non cambiano gli interessi.
    pub other_expenses: Money,
}

impl LoanParams {
    pub fn new(principal: Money, annual_rate: f64, months: u32) -> Self {
        LoanParams {
            principal,
            annual_rate,
            months: months.max(1),
            method: LoanMethod::French,
            start: crate::model::today(),
            extra_payment: Money::ZERO,
            other_expenses: Money::ZERO,
        }
    }

    fn monthly_rate(&self) -> f64 {
        self.annual_rate / 100.0 / 12.0
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AmortRow {
    pub number: u32,
    pub date: NaiveDate,
    /// Capitale più interessi della rata (senza le altre spese).
    pub payment: Money,
    /// Spese accessorie incluse nel pagamento di questa rata.
    pub expenses: Money,
    pub interest: Money,
    pub principal: Money,
    pub balance: Money,
}

impl AmortRow {
    pub fn is_last(&self) -> bool {
        self.balance.is_zero()
    }
}

/// Rata francese teorica (in centesimi, arrotondata half-up).
///
/// La formula resta `P · r · (1+r)^n / ((1+r)^n − 1)`, quella dell'originale.
/// L'unico passaggio in virgola mobile è il fattore `(1+r)^n`, che nessun
/// intero può rappresentare; il fattore viene fissato a 1e-12 e il prodotto sul
/// capitale è intero, così l'arrotondamento ai centesimi avviene una volta sola.
/// La rata del conto prestito della fixture originale (10.000.000 di lire, 5%,
/// 60 rate → `amtPI` 188.712,34) esce da qui.
pub fn french_payment(principal: Money, annual_rate: f64, months: u32) -> Money {
    french_payment_with(principal, annual_rate, months, Rounding::HalfUp)
}

/// La stessa rata con la regola di arrotondamento scelta.
///
/// Esiste per la prova: la rata memorizzata dall'originale (`amtPI` della
/// fixture) si riproduce con **una sola** delle quattro regole, e la prova
/// registra quale. Se più di una la riproducesse, la regola non sarebbe
/// dimostrata e la voce resterebbe `non_dimostrata`.
pub fn french_payment_with(
    principal: Money,
    annual_rate: f64,
    months: u32,
    mode: Rounding,
) -> Money {
    let n = months.max(1) as f64;
    let r = annual_rate / 100.0 / 12.0;
    let factor = if r.abs() < 1e-12 {
        1.0 / n
    } else {
        let growth = (1.0 + r).powf(n);
        r * growth / (growth - 1.0)
    };
    let factor = scale_decimal(factor, 12);
    let payment_x4 = div_round(
        Cy::from_money(principal).x4() as i128 * factor,
        1_000_000_000_000,
        mode,
    ) as i64;
    Cy::from_x4(payment_x4).money()
}

/// Interesse di una rata sul capitale residuo.
///
/// Il tasso mensile viene fissato a 1e-12 e moltiplicato per il residuo a
/// 1/10000: una sola divisione intera per rata, con la regola degli importi.
/// Usato sia dal piano sia dai ricalcoli dopo una rettifica, così i due
/// percorsi non possono divergere di un centesimo.
fn interest_on(balance: Money, monthly_rate: f64) -> Money {
    // Un solo arrotondamento, direttamente ai centesimi. Passando per `Cy`
    // (1/10000) l'interesse veniva arrotondato due volte e la nona rata della
    // fixture originale usciva 3.669.307 invece di 3.669.306: il valore esatto
    // è 3.669.306,4958 centesimi, che a 1/10000 diventa 366.930.649,58 → 650 e
    // poi 3.669.306,50 → 3.669.307. L'originale scrive 3.669.306.
    Money::from_cents(div_round(
        balance.cents() as i128 * scale_decimal(monthly_rate, 12),
        1_000_000_000_000,
        Rounding::HalfUp,
    ) as i64)
}

/// Piano di ammortamento completo. L'ultima riga azzera sempre il residuo.
pub fn schedule(params: &LoanParams) -> Vec<AmortRow> {
    let mut rows = Vec::new();
    let n = params.months.max(1);
    let r = params.monthly_rate();
    let mut balance = params.principal;
    if balance.cents() <= 0 {
        return rows;
    }

    let base_payment = match params.method {
        LoanMethod::French => french_payment(balance, params.annual_rate, n),
        LoanMethod::Italian | LoanMethod::Scalar => Money::ZERO,
    };
    // Quota capitale costante per il metodo italiano (l'ultima assorbe il resto):
    // `div_round(Up)` è la stessa regola di prima, ma passa dall'unico modulo
    // di aritmetica invece di rifare la divisione a mano.
    let fixed_principal = Money::from_cents(div_round(
        balance.cents() as i128,
        n as i128,
        Rounding::Up,
    ) as i64);

    for m in 0..n {
        if balance.is_zero() {
            break;
        }
        let interest = interest_on(balance, r);
        let (principal, payment) = match params.method {
            LoanMethod::French => {
                let mut p = base_payment - interest;
                if params.extra_payment.cents() > 0 {
                    p += params.extra_payment;
                }
                if m + 1 == n {
                    // L'ultima rata chiude sempre il residuo (arrotondamenti inclusi).
                    (balance, balance + interest)
                } else if p.cents() <= 0 {
                    // Tasso troppo alto rispetto alla rata: si paga solo interesse.
                    (Money::ZERO, interest)
                } else {
                    let p = p.min(balance);
                    (p, p + interest)
                }
            }
            LoanMethod::Italian | LoanMethod::Scalar => {
                let p = if m + 1 == n { balance } else { fixed_principal.min(balance) };
                (p, p + interest)
            }
        };
        let principal = principal.min(balance);
        let balance_after = balance - principal;
        rows.push(AmortRow {
            number: m + 1,
            date: add_months(params.start, m as i32),
            payment,
            expenses: params.other_expenses,
            interest,
            principal,
            balance: balance_after,
        });
        balance = balance_after;
        if rows.len() > 1200 {
            break;
        }
    }
    rows
}

fn add_months(date: NaiveDate, months: i32) -> NaiveDate {
    let mut y = date.year();
    let mut m = date.month() as i32 + months;
    while m > 12 {
        m -= 12;
        y += 1;
    }
    while m < 1 {
        m += 12;
        y -= 1;
    }
    let day = date.day().min(days_in_month(y, m as u32));
    NaiveDate::from_ymd_opt(y, m as u32, day).unwrap_or(date)
}

fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 {
                29
            } else {
                28
            }
        }
    }
}

/// Registra automaticamente le rate già scadute di tutti i prestiti che hanno
/// condizioni e piano salvati. Usa il contatore `paid` come segnalibro, quindi
/// è idempotente: una rata già pagata non viene mai duplicata. Il limite di
/// 240 rate per esecuzione evita cicli lunghi su piani molto arretrati.
pub fn post_due_installments(db: &mut crate::storage::Db, today: NaiveDate) -> usize {
    let Ok(accounts) = db.accounts() else {
        return 0;
    };
    let mut posted = 0usize;
    for account in accounts {
        if account.kind != crate::model::AccountKind::Loan {
            continue;
        }
        let Ok(Some(mut terms)) = db.loan_terms(account.id) else {
            continue;
        };
        let Ok(plan) = db.loan_plan(account.id) else {
            continue;
        };
        let mut guard = 240usize;
        while guard > 0 {
            let Some(row) = plan.get(terms.paid as usize).cloned() else {
                break;
            };
            if row.date > today {
                break;
            }
            let mut tx = crate::model::Transaction::new(account.id, row.date, row.payment);
            tx.payee = "Rata prestito".into();
            tx.memo = format!("Rata {}/{}", row.number, terms.months);
            if db.save_transaction(&mut tx).is_err() {
                break;
            }
            terms.paid += 1;
            if db.save_loan_terms(&terms).is_err() {
                break;
            }
            posted += 1;
            guard -= 1;
        }
    }
    posted
}

/// Ricalcola soltanto le rate future dopo un cambio del tasso. Le rate già
/// pagate restano identiche, così i movimenti di registro e il contatore
/// `paid` non vengono riscritti; il residuo della rata pagata apre il nuovo
/// piano e l'ultima rata chiude sempre a zero.
pub fn reprice_plan(
    rows: &[AmortRow],
    terms: &crate::model::LoanTerms,
    new_rate: f64,
) -> Vec<AmortRow> {
    reprice_plan_with(rows, terms, new_rate, terms.extra_payment)
}

/// Ricalcola le rate future con un tasso e una rata straordinaria nuovi.
/// Le rate già pagate restano identiche; il residuo della rata pagata apre il
/// nuovo piano e l'ultima rata chiude sempre a zero.
pub fn reprice_plan_with(
    rows: &[AmortRow],
    terms: &crate::model::LoanTerms,
    new_rate: f64,
    extra_payment: Money,
) -> Vec<AmortRow> {
    let paid = (terms.paid as usize).min(rows.len());
    if paid >= rows.len() {
        return rows.to_vec();
    }
    let principal = if paid == 0 {
        terms.principal
    } else {
        rows[paid - 1].balance
    };
    let months = (rows.len() - paid) as u32;
    let mut params = LoanParams::new(principal, new_rate, months);
    params.method = LoanMethod::parse(&terms.method);
    params.start = rows[paid].date;
    params.extra_payment = extra_payment;
    params.other_expenses = terms.other_expenses;
    let future = schedule(&params);
    let mut result = rows[..paid].to_vec();
    for (index, mut row) in future.into_iter().enumerate() {
        row.number = paid as u32 + index as u32 + 1;
        result.push(row);
    }
    result
}

/// Tasso annuo che produce la rata francese `target` sul capitale e sulla
/// durata indicati. Il dialogo 12347 parte dal nuovo importo di capitale più
/// interessi e deve ricavarne il tasso: la ricerca è monotona, quindi la
/// bisezione arriva al centesimo di punto percentuale senza formule chiuse.
pub fn rate_for_payment(principal: Money, target: Money, months: u32) -> Option<f64> {
    if principal.cents() <= 0 || target.cents() <= 0 || months == 0 {
        return None;
    }
    let minimum = principal.cents() as f64 / months as f64;
    if (target.cents() as f64) < minimum - 0.5 {
        return None;
    }
    if french_payment(principal, 100.0, months) < target {
        return None;
    }
    let mut low = 0.0f64;
    let mut high = 100.0f64;
    for _ in 0..200 {
        let mid = (low + high) / 2.0;
        if french_payment(principal, mid, months) < target {
            low = mid;
        } else {
            high = mid;
        }
    }
    Some((((low + high) / 2.0) * 100.0).round() / 100.0)
}

/// TAEG: tasso annuo nominale che annulla il valore attuale delle rate al
/// netto delle spese di apertura.
///
/// La rata è quella del contratto (`french_payment_with`, arrotondata una
/// volta sola), quindi il TAEG non può contraddire il piano: cambia solo il
/// tasso con cui si attualizza. L'attualizzazione lavora a 1/10000 con
/// `div_round`, la ricerca è una bisezione su 0…200% e restituisce il tasso
/// (un tasso, non un importo: qui il `f64` è la risposta, non un passaggio).
/// `None` se il prestito non ha senso (capitale nullo, spese che azzerano il
/// netto, rata che non ripaga il capitale).
///
/// Non ha ancora un consumatore nel prodotto (il riepilogo mostra il tasso del
/// contratto, non il TAEG): la voce resta `non_dimostrata` nel ledger finché
/// una pagina non lo mostra.
pub fn apr(principal: Money, annual_rate: f64, months: u32, fees: Money) -> Option<f64> {
    if principal.cents() <= 0 || months == 0 {
        return None;
    }
    let net = principal - fees;
    if net.cents() <= 0 {
        return None;
    }
    let pay = french_payment_with(principal, annual_rate, months, Rounding::HalfUp);
    if pay.cents() <= 0 {
        return None;
    }
    let pay_x4 = Cy::from_money(pay).x4() as i128;
    let net_x4 = Cy::from_money(net).x4() as i128;
    // Valore attuale delle rate a 1/10000: è l'esatto inverso del fattore con
    // cui `french_payment_with` calcola la rata — `(g−1)/(i·g)` invece di
    // `i·g/(g−1)`. Così, al tasso del contratto e senza spese, il valore
    // attuale torna il capitale a meno dell'arrotondamento della rata; una
    // ricorsione di sconti successivi accumulerebbe invece un errore suo.
    let pv = |rate: f64| -> i128 {
        let i = rate / 100.0 / 12.0;
        let factor = if i.abs() < 1e-12 {
            months as f64
        } else {
            let growth = (1.0 + i).powf(months as f64);
            (growth - 1.0) / (i * growth)
        };
        div_round(
            pay_x4 * scale_decimal(factor, 12),
            1_000_000_000_000,
            Rounding::HalfUp,
        )
    };
    if pv(0.0) < net_x4 {
        return None;
    }
    let (mut lo, mut hi) = (0.0f64, 200.0f64);
    if pv(hi) > net_x4 {
        return Some(hi);
    }
    for _ in 0..200 {
        let mid = (lo + hi) / 2.0;
        if pv(mid) > net_x4 {
            lo = mid;
        } else {
            hi = mid;
        }
        if hi - lo < 1e-12 {
            break;
        }
    }
    Some((lo + hi) / 2.0)
}

pub fn total_interest(rows: &[AmortRow]) -> Money {
    rows.iter().map(|r| r.interest).sum()
}

pub fn total_paid(rows: &[AmortRow]) -> Money {
    rows.iter().map(|r| r.payment).sum()
}

/// Simulazione di estinzione anticipata: quanto si risparmia versando `extra`
/// ogni mese fino a `max_months`.
pub fn payoff_simulation(params: &LoanParams, extra: Money, max_months: u32) -> (u32, Money) {
    let mut p = params.clone();
    p.extra_payment = extra;
    p.months = max_months;
    let rows = schedule(&p);
    let paid_interest: Money = rows.iter().map(|r| r.interest).sum();
    let base = schedule(&LoanParams { months: params.months, extra_payment: Money::ZERO, ..params.clone() });
    let base_interest: Money = base.iter().map(|r| r.interest).sum();
    (rows.iter().filter(|r| !r.principal.is_zero()).count() as u32, base_interest - paid_interest)
}

/// Esito di un'estinzione parziale anticipata.
#[derive(Clone, Debug)]
pub struct Prepayment {
    pub rows: Vec<AmortRow>,
    pub saved_interest: Money,
    pub new_payment: Money,
}

/// Estinzione parziale anticipata versata prima della prima rata.
///
/// Con `reduce_payment` la durata resta quella prevista e scende la rata;
/// altrimenti la rata resta quella originale e si accorcia il prestito.
pub fn prepayment(params: &LoanParams, lump: Money, reduce_payment: bool) -> Prepayment {
    let base = schedule(params);
    let base_interest = total_interest(&base);
    let base_payment = base.first().map(|r| r.payment).unwrap_or_default();
    let reduced = (params.principal - lump).max(Money::ZERO);
    let mut p = params.clone();
    p.principal = reduced;
    p.extra_payment = Money::ZERO;
    if !reduce_payment {
        // Rata invariata: la differenza rispetto alla rata francese diventa
        // una quota capitale aggiuntiva versata ogni mese.
        let standard = french_payment(reduced, params.annual_rate, params.months);
        p.extra_payment = (base_payment - standard).max(Money::ZERO);
    }
    let rows = schedule(&p);
    let new_interest = total_interest(&rows);
    Prepayment {
        saved_interest: (base_interest - new_interest).max(Money::ZERO),
        new_payment: rows.first().map(|r| r.payment).unwrap_or_default(),
        rows,
    }
}

/// Rettifica manuale della quota capitale di una rata: ridistribuisce la
/// differenza sulla rata successiva mantenendo la coerenza del piano.
pub fn adjust_payment(rows: &mut [AmortRow], index: usize, new_principal: Money) {
    if index >= rows.len() {
        return;
    }
    let old = rows[index].principal;
    let diff = new_principal - old;
    rows[index].principal = new_principal;
    rows[index].payment = new_principal + rows[index].interest;
    if index + 1 < rows.len() {
        let next = &mut rows[index + 1];
        next.principal -= diff;
        next.payment = next.principal + next.interest;
    }
}

/// Rettifica la quota capitale e ricalcola tutte le rate successive con il
/// saldo residuo aggiornato (mantiene continuità e residuo finale zero).
pub fn adjust_payment_reflow(
    rows: &mut [AmortRow],
    index: usize,
    new_principal: Money,
    annual_rate: f64,
) {
    if index >= rows.len() {
        return;
    }
    let old_principal = rows[index].principal;
    let opening = rows[index].balance + old_principal;
    let new_principal = new_principal.max(Money::ZERO).min(opening);
    rows[index].principal = new_principal;
    rows[index].payment = new_principal + rows[index].interest;
    rows[index].balance = opening - new_principal;
    reflow(rows, index, annual_rate);
}

/// Rettifica gli interessi di una rata lasciando invariata la quota capitale:
/// cambia la rata ma non il saldo residuo.
pub fn adjust_interest(rows: &mut [AmortRow], index: usize, new_interest: Money) {
    if index >= rows.len() {
        return;
    }
    rows[index].interest = new_interest.max(Money::ZERO);
    rows[index].payment = rows[index].principal + rows[index].interest;
}

/// Rettifica il saldo residuo dopo una rata e ridistribuisce il debito sulle
/// rate rimanenti con quote capitale costanti.
pub fn adjust_balance(
    rows: &mut [AmortRow],
    index: usize,
    new_balance: Money,
    annual_rate: f64,
) {
    if index >= rows.len() {
        return;
    }
    let new_balance = new_balance.max(Money::ZERO);
    if index > 0 {
        let opening = rows[index - 1].balance;
        let principal = (opening - new_balance).max(Money::ZERO);
        rows[index].principal = principal;
        rows[index].payment = principal + rows[index].interest;
    }
    rows[index].balance = new_balance;
    reflow(rows, index, annual_rate);
}

fn reflow(rows: &mut [AmortRow], index: usize, annual_rate: f64) {
    let remaining = rows.len().saturating_sub(index + 1);
    if remaining == 0 {
        return;
    }
    let r = annual_rate / 100.0 / 12.0;
    let mut balance = rows[index].balance;
    let fixed = Money::from_cents(div_round(
        balance.cents() as i128,
        remaining as i128,
        Rounding::Up,
    ) as i64);
    for j in (index + 1)..rows.len() {
        if balance.is_zero() {
            rows[j].interest = Money::ZERO;
            rows[j].principal = Money::ZERO;
            rows[j].payment = Money::ZERO;
            rows[j].expenses = Money::ZERO;
            rows[j].balance = Money::ZERO;
            continue;
        }
        let interest = interest_on(balance, r);
        let principal = if j + 1 == rows.len() {
            balance
        } else {
            fixed.min(balance)
        };
        balance -= principal;
        rows[j].interest = interest;
        rows[j].principal = principal;
        rows[j].payment = principal + interest;
        rows[j].balance = balance;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn params(method: LoanMethod) -> LoanParams {
        let mut p = LoanParams::new(Money::from_units(12_000_000), 6.5, 120);
        p.method = method;
        p.start = NaiveDate::from_ymd_opt(2000, 1, 1).unwrap();
        p
    }

    #[test]
    fn rata_francese() {
        let pay = french_payment(Money::from_units(10_000_000), 5.0, 120);
        assert!(pay.units() > 100_000.0 && pay.units() < 120_000.0, "rata {}", pay.units());
    }

    /// La rata del conto prestito della fixture originale: 10.000.000 di lire
    /// al 5% per 60 rate. L'originale ha scritto `amtPI` 188.712,34
    /// (VALUTAZIONE_GAP_X.md §3.10): il piano deve riprodurre quel centesimo,
    /// chiudere a zero e restituire esattamente il capitale finanziato.
    #[test]
    fn la_rata_della_fixture_originale_e_esatta() {
        let params = LoanParams::new(Money::from_units(10_000_000), 5.0, 60);
        assert_eq!(
            french_payment(params.principal, params.annual_rate, params.months),
            Money::from_cents(18_871_234),
            "rata dell'originale: 188.712,34"
        );
        let rows = schedule(&params);
        assert_eq!(rows.len(), 60);
        assert!(rows.last().unwrap().balance.is_zero(), "il piano chiude a zero");
        let capitale: Money = rows.iter().map(|r| r.principal).sum();
        assert_eq!(capitale, params.principal, "quote capitale = capitale finanziato");
    }

    /// Metodo italiano: quota capitale costante, ultima rata che assorbe il
    /// resto, capitale restituito esattamente e zero interessi sull'ultima.
    #[test]
    fn italiano_quote_costanti_e_capitale_esatto() {
        let p = params(LoanMethod::Italian);
        let rows = schedule(&p);
        assert_eq!(rows.len(), 120);
        let capitale: Money = rows.iter().map(|r| r.principal).sum();
        assert_eq!(capitale, p.principal);
        assert!(rows.last().unwrap().balance.is_zero());
        let testa = rows[0].principal;
        for r in &rows[..rows.len() - 1] {
            assert_eq!(r.principal, testa, "quota capitale costante");
        }
        // Gli interessi calano insieme al residuo.
        assert!(rows[0].interest > rows[rows.len() - 2].interest);
    }

    /// Frazionamento con TAEG: con spese il TAEG supera il tasso del contratto,
    /// senza spese lo uguaglia.
    #[test]
    fn taeg_coerente_con_la_rata() {
        // Senza spese il TAEG torna il tasso del contratto a meno
        // dell'arrotondamento ai centesimi della rata (pochi millesimi).
        let senza_spese = apr(Money::from_units(10_000), 5.0, 60, Money::ZERO).unwrap();
        assert!(
            (senza_spese - 5.0).abs() < 0.05,
            "TAEG senza spese ≈ tasso: {senza_spese}"
        );
        let con_spese = apr(Money::from_units(10_000), 5.0, 60, Money::from_units(200)).unwrap();
        assert!(con_spese > senza_spese, "le spese alzano il TAEG: {con_spese}");
        // Con spese del 2% su 60 mesi il TAEG resta sotto il doppio del tasso.
        assert!(con_spese < 10.0, "TAEG plausibile: {con_spese}");
        assert!(apr(Money::ZERO, 5.0, 60, Money::ZERO).is_none());
    }

    /// Estinzione anticipata: il piano si chiude prima e gli interessi calano.
    #[test]
    fn estinzione_anticipata_chiude_prima() {
        let p = params(LoanMethod::French);
        // L'orizzonte resta quello del prestito (120 rate): `max_months` è il
        // tetto entro cui l'estinzione può avvenire, non un nuovo piano.
        let (mesi, risparmio) = payoff_simulation(&p, Money::from_units(2_000), 120);
        assert!(mesi < 120, "si chiude prima di 120 rate: {mesi}");
        assert!(risparmio.cents() > 0, "interessi risparmiati");
        // Con un versamento extra il debito residuo è minore a ogni rata.
        let base = schedule(&p);
        let anticipato = schedule(&LoanParams {
            extra_payment: Money::from_units(2_000),
            ..p.clone()
        });
        assert!(anticipato[10].balance < base[10].balance);
    }

    #[test]
    fn piano_coerente_per_ogni_metodo() {
        for method in LoanMethod::ALL {
            let p = params(method);
            let rows = schedule(&p);
            assert_eq!(rows.len(), 120, "{:?}", method);
            let principal: Money = rows.iter().map(|r| r.principal).sum();
            assert_eq!(principal, p.principal, "capitale {:?}", method);
            assert_eq!(rows.last().unwrap().balance, Money::ZERO, "residuo {:?}", method);
            for w in rows.windows(2) {
                assert_eq!(w[0].balance, w[1].balance + w[1].principal, "continuità {:?}", method);
            }
        }
    }

    #[test]
    fn ultima_rata_assorbe_arrotondamento() {
        let p = LoanParams::new(Money::from_cents(1_000_003), 7.3, 36);
        let rows = schedule(&p);
        assert_eq!(rows.last().unwrap().balance, Money::ZERO);
        assert_eq!(rows.iter().map(|r| r.principal).sum::<Money>(), p.principal);
    }

    #[test]
    fn rettifica_interessi_cambia_la_rata() {
        let p = params(LoanMethod::French);
        let mut rows = schedule(&p);
        let before = rows[4].payment;
        let new_interest = rows[4].interest - Money::from_units(10_000);
        adjust_interest(&mut rows, 4, new_interest);
        assert_eq!(rows[4].payment, before - Money::from_units(10_000));
        assert!(rows[4].principal.cents() > 0);
        assert_eq!(rows.last().unwrap().balance, Money::ZERO);
    }

    #[test]
    fn rettifica_saldo_ricalcola_le_rate() {
        let p = params(LoanMethod::French);
        let mut rows = schedule(&p);
        let new_balance = Money::from_units(5_000_000);
        adjust_balance(&mut rows, 10, new_balance, p.annual_rate);
        assert_eq!(rows[10].balance, new_balance);
        assert_eq!(rows.last().unwrap().balance, Money::ZERO);
        for w in rows.windows(2) {
            assert_eq!(w[0].balance, w[1].balance + w[1].principal);
        }
    }

    #[test]
    fn rettifica_rata_ricalcola_il_piano() {
        let p = params(LoanMethod::French);
        let mut rows = schedule(&p);
        adjust_payment_reflow(&mut rows, 6, Money::from_units(150_000), p.annual_rate);
        assert_eq!(rows[6].principal, Money::from_units(150_000));
        assert_eq!(rows.last().unwrap().balance, Money::ZERO);
        let capital: Money = rows.iter().map(|r| r.principal).sum();
        assert_eq!(capital, p.principal);
    }

    #[test]
    fn estinzione_parziale_riduce_rata_o_durata() {
        let p = params(LoanMethod::French);
        let lump = Money::from_units(2_000_000);
        let rata = prepayment(&p, lump, true);
        assert_eq!(rata.rows.len(), 120);
        assert!(rata.new_payment < p.principal.min(Money::from_units(200_000)));
        assert!(rata.saved_interest.cents() > 0);
        let durata = prepayment(&p, lump, false);
        assert!(durata.rows.len() < 120);
        assert!(durata.saved_interest.cents() > 0);
        assert_eq!(durata.rows.last().unwrap().balance, Money::ZERO);
        let capitale: Money = durata.rows.iter().map(|r| r.principal).sum();
        assert_eq!(capitale, p.principal - lump);
    }

    #[test]
    fn estinzione_anticipata_risparmia() {
        let p = params(LoanMethod::French);
        let (months, saved) = payoff_simulation(&p, Money::from_units(50_000), 240);
        assert!(months < 120);
        assert!(saved.cents() > 0);
    }

    fn db_prestito(nome: &str) -> (crate::storage::Db, i64) {
        use crate::model::{Account, AccountKind, LoanTerms};
        let path = std::env::temp_dir().join(format!(
            "money_loan_autopay_{}_{}.db",
            std::process::id(),
            nome
        ));
        let _ = std::fs::remove_file(&path);
        let db = crate::storage::Db::open(&path).unwrap();
        let mut account = Account::new("Prestito autopay", AccountKind::Loan);
        account.opening_balance = -Money::from_units(1_000);
        let id = db.save_account(&mut account).unwrap();
        let start = NaiveDate::from_ymd_opt(2024, 1, 10).unwrap();
        let terms = LoanTerms {
            account_id: id,
            principal: Money::from_units(1_000),
            annual_rate: 0.0,
            months: 4,
            method: "francese".into(),
            start,
            extra_payment: Money::ZERO,
            other_expenses: Money::ZERO,
            paid: 0,
        };
        db.save_loan_terms(&terms).unwrap();
        let plan = schedule(&LoanParams {
            principal: Money::from_units(1_000),
            annual_rate: 0.0,
            months: 4,
            method: LoanMethod::French,
            start,
            extra_payment: Money::ZERO,
            other_expenses: Money::ZERO,
        });
        db.save_loan_plan(id, &plan).unwrap();
        (db, id)
    }

    #[test]
    fn paga_le_rate_scadute_ed_e_idempotente() {
        let (mut db, id) = db_prestito("scadute");
        let today = NaiveDate::from_ymd_opt(2024, 2, 15).unwrap();
        assert_eq!(post_due_installments(&mut db, today), 2);
        assert_eq!(db.loan_terms(id).unwrap().unwrap().paid, 2);
        // Seconda esecuzione: nessuna nuova rata.
        assert_eq!(post_due_installments(&mut db, today), 0);
        let count: i64 = db
            .conn
            .query_row(
                "SELECT COUNT(*) FROM transactions WHERE account_id=?1",
                [id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(count, 2);
        let payee: String = db
            .conn
            .query_row(
                "SELECT payee FROM transactions WHERE account_id=?1 ORDER BY id LIMIT 1",
                [id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(payee, "Rata prestito");
    }

    #[test]
    fn non_paga_rate_future() {
        let (mut db, id) = db_prestito("future");
        let today = NaiveDate::from_ymd_opt(2024, 1, 9).unwrap();
        assert_eq!(post_due_installments(&mut db, today), 0);
        assert_eq!(db.loan_terms(id).unwrap().unwrap().paid, 0);
    }

    #[test]
    fn il_tasso_si_ricava_dalla_rata_e_le_spese_non_lo_cambiano() {
        let principal = Money::from_units(10_000);
        let target = french_payment(principal, 7.25, 12);
        let rate = rate_for_payment(principal, target, 12).expect("tasso dalla rata");
        assert!((rate - 7.25).abs() <= 0.01, "tasso {rate}");
        let plan = schedule(&LoanParams {
            principal,
            annual_rate: rate,
            months: 12,
            method: LoanMethod::French,
            start: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            extra_payment: Money::ZERO,
            other_expenses: Money::from_units(25),
        });
        assert_eq!(plan[0].expenses, Money::from_units(25));
        assert!((plan[0].payment - target).cents().abs() <= 2);
        assert!(rate_for_payment(principal, Money::from_units(100), 12).is_none());
    }

    #[test]
    fn spese_accessorie_e_fonetico_si_riascoltano() {
        use crate::model::{Account, AccountKind, LoanTerms};
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "money_loan_extra_{}_{}.db",
            std::process::id(),
            unique
        ));
        let _ = std::fs::remove_file(&path);
        let db = crate::storage::Db::open(&path).unwrap();
        let mut account = Account::new("Prestito con spese", AccountKind::Loan);
        account.phonetic = "Presitoh con spese".into();
        let id = db.save_account(&mut account).unwrap();
        let start = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        let terms = LoanTerms {
            account_id: id,
            principal: Money::from_units(1_000),
            annual_rate: 6.0,
            months: 12,
            method: "francese".into(),
            start,
            extra_payment: Money::ZERO,
            other_expenses: Money::from_units(25),
            paid: 0,
        };
        db.save_loan_terms(&terms).unwrap();
        let mut params = LoanParams::new(Money::from_units(1_000), 6.0, 12);
        params.start = start;
        params.other_expenses = Money::from_units(25);
        let plan = schedule(&params);
        db.save_loan_plan(id, &plan).unwrap();
        assert_eq!(
            db.account(id).unwrap().unwrap().phonetic,
            "Presitoh con spese"
        );
        assert_eq!(
            db.loan_terms(id).unwrap().unwrap().other_expenses,
            Money::from_units(25)
        );
        let loaded = db.loan_plan(id).unwrap();
        assert_eq!(loaded, plan);
        assert_eq!(loaded[0].expenses, Money::from_units(25));
        drop(db);
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(path.with_extension("db-wal"));
        let _ = std::fs::remove_file(path.with_extension("db-shm"));
    }
}
