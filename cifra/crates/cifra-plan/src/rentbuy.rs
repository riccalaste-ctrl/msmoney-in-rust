//! Comprare casa o affittare: confronto su un orizzonte scelto.
//!
//! Decisioni:
//! - E1: il mutuo è un'annualità costante a tasso fisso, con la rata
//!   calcolata sull'importo finanziato (prezzo meno anticipo).
//! - E2: chi compra paga anticipo, spese d'acquisto e manutenzione annua sul
//!   valore dell'immobile; a fine orizzonte possiede il valore meno il debito.
//! - E3: chi affitta investe anticipo e spese d'acquisto il primo giorno e
//!   ogni mese investe la differenza fra la rata del compratore (rata più
//!   manutenzione) e l'affitto; se la differenza è negativa disinveste.
//! - E4: l'affitto cresce ogni anno, l'immobile si rivaluta ogni mese, il
//!   portafoglio rende ogni mese. Nessuna tassa, nessun costo di transazione
//!   in uscita, nessuna detrazione.
//! - E5: il punto di pareggio è il primo anno in cui il patrimonio di chi
//!   compra raggiunge quello di chi affitta; assente se non succede.

pub const RENTBUY_RULE: &str = "Il confronto mette a confronto il patrimonio di chi compra e di chi affitta allo stesso mese. Chi compra paga anticipo, spese d'acquisto e manutenzione, e a fine periodo possiede l'immobile meno il mutuo residuo. Chi affitta investe anticipo e spese e ogni mese la differenza fra costo del compratore e affitto. Il punto di pareggio è il primo anno in cui il compratore raggiunge l'affittuario. Non considera tasse, detrazioni, costi di vendita e spese condominiali.";

pub const RENTBUY_MAX_YEARS: u32 = 40;

/// Parametri del confronto.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RentBuyParams {
    pub price_minor: i64,
    pub down_payment_minor: i64,
    pub mortgage_rate_pct: f64,
    pub mortgage_years: u32,
    pub purchase_costs_pct: f64,
    pub maintenance_pct: f64,
    pub property_growth_pct: f64,
    pub rent_monthly_minor: i64,
    pub rent_growth_pct: f64,
    pub invest_return_pct: f64,
    pub horizon_years: u32,
}

/// Una riga per anno.
#[derive(Debug, Clone, PartialEq)]
pub struct RentBuyYear {
    pub year: u32,
    pub buyer_equity_minor: i64,
    pub renter_portfolio_minor: i64,
    pub difference_minor: i64,
}

/// Esito del confronto.
#[derive(Debug, Clone, PartialEq)]
pub struct RentBuyReport {
    pub loan_minor: i64,
    pub payment_minor: i64,
    pub buyer_monthly_minor: i64,
    pub rows: Vec<RentBuyYear>,
    pub buyer_final_minor: i64,
    pub renter_final_minor: i64,
    pub difference_minor: i64,
    pub break_even_year: Option<u32>,
    /// `buy`, `rent` oppure `tie`.
    pub winner: String,
    pub rule: String,
    pub missing: Vec<String>,
}

fn finite(value: f64) -> f64 {
    if value.is_finite() {
        value
    } else {
        0.0
    }
}

fn to_minor(euro: f64) -> i64 {
    if !euro.is_finite() {
        return 0;
    }
    (euro * 100.0).round() as i64
}

/// Rata costante di un mutuo a tasso fisso; zero se non c'è debito.
pub fn annuity_payment(principal: f64, annual_rate_pct: f64, months: u32) -> f64 {
    if principal <= 0.0 || months == 0 {
        return 0.0;
    }
    let rate = finite(annual_rate_pct) / 100.0 / 12.0;
    if rate <= 0.0 {
        return principal / months as f64;
    }
    let factor = (1.0 + rate).powi(months as i32);
    principal * rate * factor / (factor - 1.0)
}

/// Costruisce il confronto mese per mese e restituisce una riga per anno.
pub fn rentbuy_report(params: &RentBuyParams) -> RentBuyReport {
    let price = (params.price_minor.max(0) as f64) / 100.0;
    let down = (params.down_payment_minor.max(0) as f64) / 100.0;
    let down = down.min(price);
    let loan = (price - down).max(0.0);
    let rate = finite(params.mortgage_rate_pct).clamp(0.0, 100.0);
    let mortgage_months = params.mortgage_years.clamp(1, 50) * 12;
    let costs_pct = finite(params.purchase_costs_pct).clamp(0.0, 100.0);
    let maintenance_pct = finite(params.maintenance_pct).clamp(0.0, 100.0);
    let growth = finite(params.property_growth_pct).clamp(-50.0, 50.0) / 100.0;
    let rent_growth = finite(params.rent_growth_pct).clamp(-50.0, 50.0) / 100.0;
    let invest = finite(params.invest_return_pct).clamp(-50.0, 100.0) / 100.0;
    let horizon = params.horizon_years.clamp(1, RENTBUY_MAX_YEARS);

    let payment = annuity_payment(loan, rate, mortgage_months);
    let monthly_rate = rate / 100.0 / 12.0;
    let maintenance_monthly = price * maintenance_pct / 100.0 / 12.0;
    let buyer_monthly = payment + maintenance_monthly;

    let mut balance = loan;
    let mut property = price;
    let mut portfolio = down + price * costs_pct / 100.0;
    let mut rent = (params.rent_monthly_minor.max(0) as f64) / 100.0;
    let mut rows = Vec::with_capacity(horizon as usize);
    let mut break_even = None;

    for month in 1..=horizon * 12 {
        if balance > 0.0 {
            let interest = balance * monthly_rate;
            let principal = (payment - interest).max(0.0);
            balance = (balance - principal).max(0.0);
            if balance < 0.005 {
                balance = 0.0;
            }
        }
        property *= 1.0 + growth / 12.0;
        portfolio *= 1.0 + invest / 12.0;
        portfolio += buyer_monthly - rent;
        rent *= 1.0 + rent_growth / 12.0;

        if month % 12 == 0 {
            let year = month / 12;
            let equity = property - balance;
            if break_even.is_none() && equity >= portfolio {
                break_even = Some(year);
            }
            rows.push(RentBuyYear {
                year,
                buyer_equity_minor: to_minor(equity),
                renter_portfolio_minor: to_minor(portfolio),
                difference_minor: to_minor(equity - portfolio),
            });
        }
    }

    let last = rows.last().expect("almeno un anno");
    let winner = if last.difference_minor > 0 {
        "buy"
    } else if last.difference_minor < 0 {
        "rent"
    } else {
        "tie"
    };

    RentBuyReport {
        loan_minor: to_minor(loan),
        payment_minor: to_minor(payment),
        buyer_monthly_minor: to_minor(buyer_monthly),
        buyer_final_minor: last.buyer_equity_minor,
        renter_final_minor: last.renter_portfolio_minor,
        difference_minor: last.difference_minor,
        break_even_year: break_even,
        winner: winner.to_string(),
        rows,
        rule: RENTBUY_RULE.to_string(),
        missing: vec![
            "Tasse, detrazioni sugli interessi e costi di vendita non sono calcolati.".to_string(),
            "Spese condominiali, assicurazioni e lavori straordinari non sono nel confronto.".to_string(),
            "Il rendimento dell'investimento e la crescita dell'immobile sono ipotesi costanti.".to_string(),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> RentBuyParams {
        RentBuyParams {
            price_minor: 25_000_000,
            down_payment_minor: 5_000_000,
            mortgage_rate_pct: 3.0,
            mortgage_years: 25,
            purchase_costs_pct: 9.0,
            maintenance_pct: 1.0,
            property_growth_pct: 2.0,
            rent_monthly_minor: 90_000,
            rent_growth_pct: 2.0,
            invest_return_pct: 5.0,
            horizon_years: 20,
        }
    }

    #[test]
    fn golden_rata_del_mutuo() {
        let report = rentbuy_report(&base());
        assert_eq!(report.loan_minor, 20_000_000);
        assert_eq!(report.payment_minor, 94_842);
        // Rata più manutenzione: 250.000 × 1% / 12 = 208,33.
        assert_eq!(report.buyer_monthly_minor, 115_676);
    }

    #[test]
    fn golden_venti_anni_comprare_vince() {
        let report = rentbuy_report(&base());
        assert_eq!(report.rows.len(), 20);
        assert_eq!(report.buyer_final_minor, 32_005_006);
        assert_eq!(report.renter_final_minor, 23_245_966);
        assert_eq!(report.difference_minor, 8_759_039);
        assert_eq!(report.break_even_year, Some(6));
        assert_eq!(report.winner, "buy");
    }

    #[test]
    fn golden_orizzonte_corto_l_affitto_vince() {
        let report = rentbuy_report(&RentBuyParams {
            horizon_years: 2,
            ..base()
        });
        assert_eq!(report.winner, "rent");
        assert_eq!(report.break_even_year, None);
        assert!(report.difference_minor < 0);
    }

    #[test]
    fn golden_senza_mutuo_il_compratore_parte_dal_valore() {
        let report = rentbuy_report(&RentBuyParams {
            down_payment_minor: 25_000_000,
            ..base()
        });
        assert_eq!(report.loan_minor, 0);
        assert_eq!(report.payment_minor, 0);
        assert!(report.buyer_final_minor > 0 && report.renter_final_minor > 0);
    }

    #[test]
    fn input_degeneri_restano_finiti() {
        let report = rentbuy_report(&RentBuyParams {
            price_minor: 0,
            down_payment_minor: -100,
            mortgage_rate_pct: f64::NAN,
            mortgage_years: 0,
            purchase_costs_pct: f64::INFINITY,
            maintenance_pct: -1.0,
            property_growth_pct: f64::NAN,
            rent_monthly_minor: -5,
            rent_growth_pct: f64::NAN,
            invest_return_pct: f64::NAN,
            horizon_years: 0,
        });
        assert_eq!(report.rows.len(), 1);
        assert_eq!(report.loan_minor, 0);
        assert!(report.buyer_final_minor >= 0);
        assert!(report.renter_final_minor >= 0);
    }

    #[test]
    fn la_regola_dichiara_i_limiti() {
        let report = rentbuy_report(&base());
        assert!(report.rule.contains("Non considera tasse"));
        assert_eq!(report.missing.len(), 3);
    }
}
