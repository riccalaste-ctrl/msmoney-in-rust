//! Dati dimostrativi: un nucleo familiare italiano con 24 mesi di storia.
//!
//! Sono numeri inventati ma coerenti: ogni scrittura è bilanciata e i saldi
//! raccontano la stessa storia dei rendiconti. Servono alla modalità demo e
//! all'anteprima web (`demo.json`).

use super::{first_of_month, ApiError};
use chrono::{Datelike, Months, NaiveDate};
use cifra_domain::{
    Account, AccountKind, Budget, Cadence, Category, CategoryId, CategoryKind, CategoryRule,
    ExposureDimension, IncomeEvent, IncomeEventKind, InflationPoint, Invoice, JournalEntry, Loan,
    LoanKind, RuleKind, Security, SecurityExposure, SecurityKind, ValuationKind,
};
use cifra_money::{Currency, Money};
use cifra_store::Store;
use rust_decimal::Decimal;

pub fn seed_demo(store: &mut Store) -> Result<(), ApiError> {
    let today =
        NaiveDate::from_ymd_opt(2026, 11, 30).ok_or_else(|| ApiError::Invalid("data".into()))?;
    let opening = first_of_month(today)?
        .checked_sub_months(Months::new(23))
        .ok_or_else(|| ApiError::Invalid("data".into()))?;

    let mut checking = Account::new(AccountKind::Asset, "Conto corrente", Currency::EUR, opening);
    checking.in_overview = true;
    let mut savings = Account::new(AccountKind::Asset, "Risparmio", Currency::EUR, opening);
    savings.in_overview = false;
    let cash = Account::new(AccountKind::Asset, "Contanti", Currency::EUR, opening);
    let broker = Account::new(
        AccountKind::SecurityHolding,
        "Conto titoli",
        Currency::EUR,
        opening,
    );
    // Un conto titoli in dollari: la posizione estera ha il suo conto, con la
    // sua valuta, come vuole la regola delle operazioni.
    let broker_usa = Account::new(
        AccountKind::SecurityHolding,
        "Conto titoli USA",
        Currency::USD,
        opening,
    );
    let mortgage = Account::new(AccountKind::Liability, "Mutuo casa", Currency::EUR, opening);
    let equity = Account::new(
        AccountKind::Equity,
        "Patrimonio iniziale",
        Currency::EUR,
        opening,
    );
    let expenses = Account::new(AccountKind::Expense, "Spese", Currency::EUR, opening);
    let income = Account::new(AccountKind::Income, "Entrate", Currency::EUR, opening);
    for account in [
        &checking,
        &savings,
        &cash,
        &broker,
        &broker_usa,
        &mortgage,
        &equity,
        &expenses,
        &income,
    ] {
        store.insert_account(account)?;
    }

    let mut categories: Vec<Category> = Vec::new();
    for (kind, name, essential) in [
        (CategoryKind::Expense, "Casa", true),
        (CategoryKind::Expense, "Spesa alimentare", true),
        (CategoryKind::Expense, "Trasporti", true),
        (CategoryKind::Expense, "Bollette", true),
        (CategoryKind::Expense, "Ristoranti", false),
        (CategoryKind::Expense, "Salute", true),
        (CategoryKind::Expense, "Viaggi", false),
        (CategoryKind::Expense, "Svago", false),
        (CategoryKind::Income, "Stipendio", false),
        (CategoryKind::Income, "Dividendi", false),
        (CategoryKind::Income, "Fatturato", false),
    ] {
        let mut category = Category::new(kind, name);
        category.essential = essential;
        store.insert_category(&category)?;
        categories.push(category);
    }
    let find = |name: &str| -> Result<CategoryId, ApiError> {
        categories
            .iter()
            .find(|category| category.name == name)
            .map(|category| category.id)
            .ok_or_else(|| ApiError::NotFound(name.into()))
    };
    let housing = find("Casa")?;
    let groceries = find("Spesa alimentare")?;
    let transport = find("Trasporti")?;
    let utilities = find("Bollette")?;
    let restaurants = find("Ristoranti")?;
    let health = find("Salute")?;
    let travel = find("Viaggi")?;
    let leisure = find("Svago")?;
    let salary_category = find("Stipendio")?;
    let dividends_category = find("Dividendi")?;
    let invoiced = find("Fatturato")?;

    // Regole dimostrative: deterministiche, con priorità esplicita e un
    // motivo leggibile nell'anteprima dell'import.
    for (priority, kind, pattern, category, min_minor, max_minor) in [
        (10, RuleKind::Contains, "spesa", groceries, None, Some(0)),
        (
            20,
            RuleKind::Contains,
            "panificio",
            groceries,
            None,
            Some(0),
        ),
        (
            30,
            RuleKind::Contains,
            "ristorante",
            restaurants,
            None,
            Some(0),
        ),
        (
            40,
            RuleKind::Contains,
            "stipendio",
            salary_category,
            Some(1),
            None,
        ),
        (50, RuleKind::Contains, "edicola", leisure, None, Some(0)),
    ] {
        store.insert_rule(&CategoryRule {
            id: uuid::Uuid::now_v7(),
            priority,
            kind,
            pattern: pattern.into(),
            category_id: category,
            min_minor,
            max_minor,
            enabled: true,
        })?;
    }

    // Saldi iniziali, tutti bilanciati sul conto patrimonio.
    for (memo, account, minor) in [
        ("Saldo iniziale conto corrente", &checking, 1200000_i64),
        ("Saldo iniziale risparmio", &savings, 1500000),
        ("Saldo iniziale contanti", &cash, 30000),
    ] {
        let entry = JournalEntry::transfer(
            opening,
            account.id,
            equity.id,
            Money::from_minor(minor, Currency::EUR),
            memo,
        )?;
        store.insert_entry(&entry)?;
    }
    let mortgage_entry = JournalEntry::transfer(
        opening,
        mortgage.id,
        equity.id,
        Money::from_minor(-18000000, Currency::EUR),
        "Mutuo casa — debito iniziale",
    )?;
    store.insert_entry(&mortgage_entry)?;

    let loan = Loan::new(
        "Mutuo casa",
        LoanKind::Mortgage,
        Money::from_minor(18000000, Currency::EUR),
        Decimal::new(32, 3),
        240,
        opening,
    );
    let plan = cifra_plan::amortize(loan.principal, loan.annual_rate, loan.months, loan.start_on)?;

    for month in 0..24_u32 {
        let start = first_of_month(today)?
            .checked_sub_months(Months::new(23 - month))
            .ok_or_else(|| ApiError::Invalid("data".into()))?;
        let day = |offset: u32| -> NaiveDate {
            start
                .checked_add_days(chrono::Days::new(u64::from(offset)))
                .unwrap_or(start)
        };

        let mut salary_entry = JournalEntry::transfer(
            day(26),
            checking.id,
            income.id,
            Money::from_minor(260000 + i64::from(month % 3) * 1000, Currency::EUR),
            "Stipendio mensile",
        )?;
        salary_entry.payee_id = Some(store.ensure_payee("Studio Rossi")?);
        for posting in &mut salary_entry.postings {
            posting.category_id = Some(salary_category);
        }
        store.insert_entry(&salary_entry)?;

        if month % 3 == 2 {
            let mut dividend = JournalEntry::transfer(
                day(15),
                checking.id,
                income.id,
                Money::from_minor(4500, Currency::EUR),
                "Dividendi trimestrali",
            )?;
            dividend.payee_id = Some(store.ensure_payee("Depositaria Titoli")?);
            for posting in &mut dividend.postings {
                posting.category_id = Some(dividends_category);
            }
            store.insert_entry(&dividend)?;
        }

        let mut rent = JournalEntry::transfer(
            day(1),
            expenses.id,
            checking.id,
            Money::from_minor(95000, Currency::EUR),
            "Affitto",
        )?;
        rent.payee_id = Some(store.ensure_payee("Immobiliare Verdi")?);
        for posting in &mut rent.postings {
            posting.category_id = Some(housing);
        }
        store.insert_entry(&rent)?;

        for week in 0..4_u32 {
            let mut entry = JournalEntry::transfer(
                day(2 + week * 7),
                expenses.id,
                checking.id,
                Money::from_minor(7500 + i64::from((month + week) % 5) * 640, Currency::EUR),
                "Spesa settimanale",
            )?;
            entry.payee_id = Some(store.ensure_payee(if week.is_multiple_of(2) {
                "Esselunga"
            } else {
                "Mercato"
            })?);
            for posting in &mut entry.postings {
                posting.category_id = Some(groceries);
            }
            store.insert_entry(&entry)?;
        }

        for (offset, amount, memo, category, payee) in [
            (3, 12000_i64, "Bolletta luce", utilities, "Energia S.p.A."),
            (4, 6500, "Bolletta gas", utilities, "Energia S.p.A."),
            (7, 3500, "Abbonamento mezzi", transport, "Trasporto Urbano"),
            (12, 4800, "Ristorante", restaurants, "Trattoria da Nino"),
            (18, 2500, "Farmacia", health, "Farmacia Comunale"),
            (20, 3900, "Cinema e libri", leisure, "Libreria Centrale"),
            (22, 1500, "Caffè", restaurants, "Bar Centrale"),
        ] {
            let mut entry = JournalEntry::transfer(
                day(offset),
                expenses.id,
                checking.id,
                Money::from_minor(amount, Currency::EUR),
                memo,
            )?;
            entry.payee_id = Some(store.ensure_payee(payee)?);
            for posting in &mut entry.postings {
                posting.category_id = Some(category);
            }
            store.insert_entry(&entry)?;
        }

        if month % 6 == 5 {
            let mut holiday = JournalEntry::transfer(
                day(14),
                expenses.id,
                checking.id,
                Money::from_minor(42000, Currency::EUR),
                "Viaggio",
            )?;
            holiday.payee_id = Some(store.ensure_payee("Agenzia Viaggi")?);
            for posting in &mut holiday.postings {
                posting.category_id = Some(travel);
            }
            store.insert_entry(&holiday)?;
        }

        if let Some(installment) = plan.rows.get(month as usize) {
            let entry_id = cifra_domain::EntryId::new();
            let total = installment.principal.checked_add(installment.interest)?;
            let entry = JournalEntry {
                id: entry_id,
                booked_on: installment.due_on,
                value_on: installment.due_on,
                payee_id: Some(store.ensure_payee("Banca Mutuo")?),
                memo: "Rata mutuo".into(),
                status: cifra_domain::EntryStatus::Cleared,
                source: cifra_domain::EntrySource::System,
                import_batch_id: None,
                postings: vec![
                    cifra_domain::Posting::new(entry_id, mortgage.id, installment.principal),
                    cifra_domain::Posting::new(entry_id, checking.id, total.checked_neg()?),
                    cifra_domain::Posting::new(entry_id, expenses.id, installment.interest)
                        .with_category(housing),
                ],
            };
            entry.validate()?;
            store.insert_entry(&entry)?;
        }
    }

    // Investimenti: ETF e obbligazioni con lotti e prezzi mensili.
    let mut etf = Security::new("ETF globale azionario", SecurityKind::Etf, Currency::EUR);
    etf.isin = Some("IE00B4L5Y983".into());
    etf.ticker = Some("WORLD".into());
    etf.ter = Some(Decimal::new(20, 4));
    etf.asset_class = Some("Azioni".into());
    etf.region = Some("Globale".into());
    etf.issuer = Some("iShares".into());
    let mut bond = Security::new(
        "Obbligazione governativa",
        SecurityKind::Bond,
        Currency::EUR,
    );
    bond.isin = Some("IT0001234567".into());
    bond.asset_class = Some("Obbligazioni".into());
    bond.region = Some("Italia".into());
    bond.sector = Some("Governativo".into());
    bond.issuer = Some("Repubblica Italiana".into());
    // Una posizione in dollari, comprata prima dell'anno del tasso: serve a
    // mostrare l'effetto cambio vero e una copertura calcolata, non zeri.
    let mut usa = Security::new("ETF globale USA", SecurityKind::Etf, Currency::USD);
    usa.ticker = Some("USDEMO".into());
    usa.asset_class = Some("Azioni".into());
    usa.region = Some("Nord America".into());
    usa.issuer = Some("Società USA dimostrativa".into());
    usa.ter = Some(Decimal::new(7, 4));
    store.insert_security(&etf)?;
    store.insert_security(&bond)?;
    store.insert_security(&usa)?;
    store.replace_security_exposures(
        usa.id,
        &[
            (
                ExposureDimension::Region,
                "Nord America",
                Decimal::new(100, 2),
            ),
            (
                ExposureDimension::Sector,
                "Tecnologia",
                Decimal::new(100, 2),
            ),
        ]
        .into_iter()
        .map(|(dimension, label, weight)| SecurityExposure {
            security_id: usa.id,
            dimension,
            label: label.into(),
            weight,
        })
        .collect::<Vec<_>>(),
    )?;
    store.replace_security_exposures(
        etf.id,
        &[
            (
                ExposureDimension::Region,
                "Nord America",
                Decimal::new(60, 2),
            ),
            (ExposureDimension::Region, "Europa", Decimal::new(25, 2)),
            (ExposureDimension::Region, "Asia", Decimal::new(15, 2)),
            (ExposureDimension::Sector, "Tecnologia", Decimal::new(25, 2)),
            (ExposureDimension::Sector, "Finanza", Decimal::new(18, 2)),
            (ExposureDimension::Sector, "Salute", Decimal::new(15, 2)),
            (
                ExposureDimension::Sector,
                "Altri settori",
                Decimal::new(42, 2),
            ),
        ]
        .into_iter()
        .map(|(dimension, label, weight)| SecurityExposure {
            security_id: etf.id,
            dimension,
            label: label.into(),
            weight,
        })
        .collect::<Vec<_>>(),
    )?;

    let mut first_lot = cifra_domain::Lot::new(
        etf.id,
        broker.id,
        Decimal::from(120),
        Decimal::new(7850, 2),
        Currency::EUR,
        opening
            .checked_add_months(Months::new(2))
            .unwrap_or(opening),
    );
    first_lot.fees = Money::from_minor(190, Currency::EUR);
    store.insert_lot(&first_lot)?;
    store.insert_lot(&cifra_domain::Lot::new(
        usa.id,
        broker_usa.id,
        Decimal::from(40),
        Decimal::new(9250, 2),
        Currency::USD,
        opening,
    ))?;
    store.insert_lot(&cifra_domain::Lot::new(
        etf.id,
        broker.id,
        Decimal::from(60),
        Decimal::new(9120, 2),
        Currency::EUR,
        opening
            .checked_add_months(Months::new(14))
            .unwrap_or(opening),
    ))?;
    store.insert_lot(&cifra_domain::Lot::new(
        bond.id,
        broker.id,
        Decimal::from(100),
        Decimal::new(9810, 2),
        Currency::EUR,
        opening
            .checked_add_months(Months::new(5))
            .unwrap_or(opening),
    ))?;

    // Un lotto interamente scaricato: serve alla pagina dei lotti per mostrare
    // un lotto chiuso con il metodo registrato e il realizzato, senza toccare
    // le posizioni aperte né il registro delle operazioni degli ultimi 12 mesi.
    let mut sold = Security::new("Azione europea", SecurityKind::Stock, Currency::EUR);
    sold.ticker = Some("EUDEMO".into());
    sold.asset_class = Some("Azioni".into());
    sold.issuer = Some("Società europea".into());
    sold.region = Some("Europa".into());
    store.insert_security(&sold)?;
    let sold_lot = cifra_domain::Lot::new(
        sold.id,
        broker.id,
        Decimal::from(10),
        Decimal::from(50),
        Currency::EUR,
        opening
            .checked_add_months(Months::new(1))
            .unwrap_or(opening),
    );
    store.insert_lot(&sold_lot)?;
    store.insert_disposal(&cifra_domain::LotDisposal {
        id: uuid::Uuid::now_v7(),
        lot_id: sold_lot.id,
        entry_id: None,
        qty: Decimal::from(10),
        proceeds: Money::from_minor(60_000, Currency::EUR),
        method: cifra_domain::CostMethod::Fifo,
        disposed_on: opening
            .checked_add_months(Months::new(8))
            .unwrap_or(opening),
    })?;

    for month in 0..24_u32 {
        let on = first_of_month(today)?
            .checked_sub_months(Months::new(23 - month))
            .ok_or_else(|| ApiError::Invalid("data".into()))?;
        store.upsert_price(&cifra_domain::PricePoint {
            security_id: etf.id,
            on,
            value: Decimal::new(7850 + i64::from(month) * 65, 2),
            currency: Currency::EUR,
            source: "demo".into(),
            fetched_at: None,
        })?;
        store.upsert_price(&cifra_domain::PricePoint {
            security_id: bond.id,
            on,
            value: Decimal::new(9810 + i64::from(month % 4) * 15, 2),
            currency: Currency::EUR,
            source: "demo".into(),
            fetched_at: None,
        })?;
        store.upsert_price(&cifra_domain::PricePoint {
            security_id: usa.id,
            on,
            value: Decimal::new(9450 + i64::from(month) * 40, 2),
            currency: Currency::USD,
            source: "demo".into(),
            fetched_at: None,
        })?;
    }

    // Proventi datati: il calendario usa dati inseriti, non stime di tassi.
    for (security, kind, month, day, minor, memo) in [
        (
            &etf,
            IncomeEventKind::Dividend,
            11,
            15,
            42_000,
            "Dividendo ETF",
        ),
        (
            &etf,
            IncomeEventKind::Dividend,
            8,
            16,
            45_000,
            "Dividendo ETF",
        ),
        (
            &etf,
            IncomeEventKind::Dividend,
            5,
            15,
            47_000,
            "Dividendo ETF",
        ),
        (
            &etf,
            IncomeEventKind::Dividend,
            2,
            15,
            48_000,
            "Dividendo ETF",
        ),
        (
            &bond,
            IncomeEventKind::Coupon,
            10,
            15,
            60_000,
            "Cedola obbligazione",
        ),
        (
            &bond,
            IncomeEventKind::Coupon,
            4,
            15,
            60_000,
            "Cedola obbligazione",
        ),
    ] {
        let paid_on = first_of_month(today)?
            .checked_sub_months(Months::new(month))
            .and_then(|date| date.with_day(day))
            .ok_or_else(|| ApiError::Invalid("data provento".into()))?;
        let entry_id = if paid_on <= today {
            let mut entry = JournalEntry::transfer(
                paid_on,
                checking.id,
                income.id,
                Money::from_minor(minor, Currency::EUR),
                memo,
            )?;
            entry.payee_id = Some(store.ensure_payee("Depositaria Titoli")?);
            for posting in &mut entry.postings {
                posting.category_id = Some(dividends_category);
            }
            store.insert_entry(&entry)?;
            Some(entry.id)
        } else {
            None
        };
        store.insert_income_event(&IncomeEvent {
            id: uuid::Uuid::now_v7(),
            security_id: Some(security.id),
            account_id: checking.id,
            entry_id,
            kind,
            paid_on,
            gross: Money::from_minor(minor, Currency::EUR),
            memo: memo.into(),
        })?;
    }
    for (months_ahead, minor, memo) in [
        (0_i64, 35_000, "Affitto garage"),
        (1, 35_000, "Affitto garage"),
        (2, 35_000, "Affitto garage"),
    ] {
        let paid_on = first_of_month(today)?
            .checked_add_months(Months::new(months_ahead as u32 + 1))
            .ok_or_else(|| ApiError::Invalid("data affitto".into()))?;
        store.insert_income_event(&IncomeEvent {
            id: uuid::Uuid::now_v7(),
            security_id: None,
            account_id: checking.id,
            entry_id: None,
            kind: IncomeEventKind::Rent,
            paid_on,
            gross: Money::from_minor(minor, Currency::EUR),
            memo: memo.into(),
        })?;
    }
    for (month, minor, memo) in [
        (12_u32, 50_000, "Dividendo ETF previsto"),
        (7, 60_000, "Cedola obbligazione prevista"),
    ] {
        let paid_on = first_of_month(today)?
            .checked_add_months(Months::new(month))
            .and_then(|date| date.with_day(15))
            .ok_or_else(|| ApiError::Invalid("data provento futuro".into()))?;
        store.insert_income_event(&IncomeEvent {
            id: uuid::Uuid::now_v7(),
            security_id: Some(if month == 12 { etf.id } else { bond.id }),
            account_id: checking.id,
            entry_id: None,
            kind: if month == 12 {
                IncomeEventKind::Dividend
            } else {
                IncomeEventKind::Coupon
            },
            paid_on,
            gross: Money::from_minor(minor, Currency::EUR),
            memo: memo.into(),
        })?;
    }

    let one_year_ago = today
        .checked_sub_months(Months::new(12))
        .ok_or_else(|| ApiError::Invalid("data".into()))?;
    for (kind, label, opening_value, last_year_value, current_value) in [
        (
            ValuationKind::Property,
            "Casa di proprietà",
            25_000_000,
            26_500_000,
            28_500_000,
        ),
        (
            ValuationKind::Vehicle,
            "Auto familiare",
            1_950_000,
            1_780_000,
            1_450_000,
        ),
        (
            ValuationKind::Tfr,
            "TFR maturato",
            1_200_000,
            1_520_000,
            1_800_000,
        ),
    ] {
        for (on, value) in [
            (opening, opening_value),
            (one_year_ago, last_year_value),
            (today, current_value),
        ] {
            store.insert_valuation(&cifra_domain::AssetValuation::new(
                kind,
                label,
                on,
                Money::from_minor(value, Currency::EUR),
            ))?;
        }
    }

    // Serie dimostrativa mensile (base 100), non un dato ufficiale: serve a
    // mostrare la macchina del tempo reale e viene dichiarata con source demo.
    let first_inflation = first_of_month(today)?;
    for months_ago in (0..=23_u32).rev() {
        let on_date = first_inflation
            .checked_sub_months(Months::new(months_ago))
            .ok_or_else(|| ApiError::Invalid("data".into()))?;
        let position = 23 - months_ago;
        let mut point = InflationPoint::new(
            "IT",
            on_date,
            Decimal::new(1000 + i64::from(position) * 2, 1),
        );
        point.source = "demo".into();
        store.insert_inflation_point(&point)?;
    }

    store.insert_loan(&loan)?;
    let mut emergency = cifra_domain::Goal::new(
        "Fondo di emergenza",
        Money::from_minor(900000, Currency::EUR),
        today.checked_add_months(Months::new(18)).unwrap_or(today),
    );
    emergency.allocated = Money::from_minor(510000, Currency::EUR);
    emergency.monthly = Money::from_minor(25000, Currency::EUR);
    store.insert_goal(&emergency)?;
    let mut japan = cifra_domain::Goal::new(
        "Viaggio in Giappone",
        Money::from_minor(450000, Currency::EUR),
        today.checked_add_months(Months::new(14)).unwrap_or(today),
    );
    japan.allocated = Money::from_minor(120000, Currency::EUR);
    japan.monthly = Money::from_minor(20000, Currency::EUR);
    store.insert_goal(&japan)?;

    // PIA-8 — due eventi di esempio della linea della vita (solo dati
    // dimostrativi fittizi): l'acquisto casa e la nascita di un figlio
    // del golden A §3.1, senza pensionamento (il demo non ha `fire_config`).
    let mut home = cifra_domain::LifeEvent::new(
        "Acquisto casa",
        cifra_domain::LifeEventKind::HomePurchase,
        cifra_domain::LifeEventEffect::Capital,
        cifra_domain::LifeEventRecurrence::Once,
        Money::from_minor(-6_000_000, Currency::EUR),
        NaiveDate::from_ymd_opt(2029, 1, 1).unwrap_or(today),
    );
    home.note = "Esempio: prezzo pattuito oggi per il 2029, in euro nominali.".to_string();
    store.upsert_life_event(&home)?;
    let mut child = cifra_domain::LifeEvent::new(
        "Nascita figlio",
        cifra_domain::LifeEventKind::Child,
        cifra_domain::LifeEventEffect::Spending,
        cifra_domain::LifeEventRecurrence::Recurring,
        Money::from_minor(600_000, Currency::EUR),
        NaiveDate::from_ymd_opt(2028, 1, 1).unwrap_or(today),
    );
    child.note = "Esempio: spesa annua in più, in euro di oggi.".to_string();
    store.upsert_life_event(&child)?;

    // PIA-9 — due scenari di esempio (solo dati dimostrativi fittizi,
    // coerenti con i golden B/C §3.2–3.3): il crollo dei mercati e la
    // perdita del lavoro. Il golden A §3.1 resta coperto da test unitario
    // e storia piena con fixture, non live.
    let mut crash = cifra_domain::Scenario::new("Crollo dei mercati");
    let mut shock = cifra_domain::Shock::new(cifra_domain::ShockKind::MarketCrash, 5);
    shock.pct = Some(Decimal::new(30, 2));
    shock.recovery_pct = Some(Decimal::new(40, 2));
    shock.recovery_year = Some(7);
    crash.shocks.push(shock);
    crash.note =
        "Esempio: crollo del 30 % nell'anno 5 con recupero del 40 % del crollo nell'anno 7."
            .to_string();
    store.upsert_scenario(&crash)?;
    let mut job_loss = cifra_domain::Scenario::new("Perdita del lavoro");
    let mut loss = cifra_domain::Shock::new(cifra_domain::ShockKind::IncomeLoss, 4);
    loss.amount = Some(Money::from_minor(1_200_000, Currency::EUR));
    loss.duration_years = Some(3);
    job_loss.shocks.push(loss);
    job_loss.note =
        "Esempio: reddito in meno di 12.000 €/anno per 3 anni, dall'anno 4.".to_string();
    store.upsert_scenario(&job_loss)?;

    let this_month = first_of_month(today)?;
    let last_month = this_month
        .checked_sub_months(Months::new(1))
        .unwrap_or(this_month);
    for (category, amount) in [
        (groceries, 22000_i64),
        (restaurants, 12000),
        (transport, 6000),
        (leisure, 9000),
    ] {
        for period_start in [last_month, this_month] {
            let mut budget = Budget::new(
                category,
                period_start,
                1,
                Money::from_minor(amount, Currency::EUR),
            );
            // Il riporto rende visibile il residuo del mese precedente.
            budget.carry_over = true;
            store.upsert_budget(&budget)?;
        }
    }

    // Fatturazione gestionale: una partita scaduta e due aperte, con clienti
    // che restano anagrafiche riutilizzabili.
    let days_ago = |days: u64| {
        today
            .checked_sub_days(chrono::Days::new(days))
            .unwrap_or(today)
    };
    let days_ahead = |days: u64| {
        today
            .checked_add_days(chrono::Days::new(days))
            .unwrap_or(today)
    };
    for (customer, number, description, issued_on, due_on, amount) in [
        (
            "Rossi Costruzioni",
            "2026-0014",
            "Ristrutturazione bagno",
            days_ago(40),
            days_ago(5),
            185000_i64,
        ),
        (
            "Studio Bianchi",
            "2026-0015",
            "Consulenza ottobre",
            days_ago(10),
            days_ahead(6),
            72000,
        ),
        (
            "Verdi Impianti",
            "2026-0016",
            "Impianto elettrico",
            days_ago(2),
            days_ahead(20),
            124000,
        ),
    ] {
        let customer_id = store.ensure_customer(customer)?;
        store.insert_invoice(&Invoice::new(
            customer_id,
            number,
            description,
            issued_on,
            due_on,
            Money::from_minor(amount, Currency::EUR),
            invoiced,
        ))?;
    }

    // Anagrafica clienti: un cliente senza documenti (ATT-3, golden A) —
    // è in griglia ma non cambia nessun totale di ATT-1/ATT-2.
    store.ensure_customer("Studio Neri")?;

    let mut rent_due = cifra_domain::ScheduledItem::new(
        "Affitto",
        Money::from_minor(-95000, Currency::EUR),
        first_of_month(today)?
            .checked_add_months(Months::new(1))
            .unwrap_or(today),
        Cadence::Monthly,
        checking.id,
    );
    rent_due.category_id = Some(housing);
    rent_due.automatic = true;
    store.insert_scheduled(&rent_due)?;
    let mut energy_due = cifra_domain::ScheduledItem::new(
        "Bolletta luce",
        Money::from_minor(-12000, Currency::EUR),
        today
            .checked_add_days(chrono::Days::new(9))
            .unwrap_or(today),
        Cadence::Monthly,
        checking.id,
    );
    energy_due.category_id = Some(utilities);
    store.insert_scheduled(&energy_due)?;

    store.upsert_fx(&cifra_domain::FxPoint {
        on: today,
        base: Currency::EUR,
        quote: Currency::USD,
        value: Decimal::new(10850, 4),
        source: "demo".into(),
    })?;
    // Un punto storico copre i periodi che iniziano prima del tasso corrente:
    // senza storico il cambio della valuta base non potrebbe convertire i report.
    for on in [
        opening,
        NaiveDate::from_ymd_opt(2025, 11, 1).ok_or_else(|| ApiError::Invalid("data".into()))?,
        NaiveDate::from_ymd_opt(2025, 12, 1).ok_or_else(|| ApiError::Invalid("data".into()))?,
    ] {
        store.upsert_fx(&cifra_domain::FxPoint {
            on,
            base: Currency::EUR,
            quote: Currency::USD,
            value: Decimal::new(10850, 4),
            source: "demo".into(),
        })?;
    }

    // Registro delle chiamate: storia dimostrativa, marcata «Dimostrativa» in
    // pagina. Nessuna richiesta parte da qui: sono righe scritte nello store.
    for (at, provider, purpose, symbols, outcome, detail) in [
        (
            "2026-11-28T07:40:00+00:00",
            "Yahoo Finance",
            "fx",
            "EURUSD=X",
            "denied",
            "consenso di rete assente: nessuna richiesta effettuata",
        ),
        (
            "2026-11-27T18:05:00+00:00",
            "Yahoo Finance",
            "quotes",
            "WORLD, USDEMO",
            "cached",
            "prezzi dimostrativi già in archivio, nessuna chiamata nuova",
        ),
        (
            "2026-11-20T09:12:00+00:00",
            "Yahoo Finance",
            "benchmark",
            "S&P 500",
            "ok",
            "serie giornaliera di 10 anni, 2.518 barre",
        ),
        (
            "2026-11-18T16:30:00+00:00",
            "MEF, Yahoo Finance, Borsa Italiana",
            "ladder",
            "BTP",
            "error",
            "provider non raggiungibile: nessun prezzo importato",
        ),
    ] {
        store.insert_network_call(&cifra_store::NetworkCallRow {
            id: uuid::Uuid::now_v7().to_string(),
            at: at.into(),
            provider: provider.into(),
            purpose: purpose.into(),
            symbols: symbols.into(),
            outcome: outcome.into(),
            detail: detail.into(),
            origin: "demo".into(),
        })?;
    }

    store.save()?;
    Ok(())
}
