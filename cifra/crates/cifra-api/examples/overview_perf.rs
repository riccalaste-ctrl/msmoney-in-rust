//! Misura la query della Panoramica su un archivio sintetico.
//!
//! Uso: `cargo run --release -p cifra-api --example overview_perf -- 500000`
//!
//! Non è un test della suite: il tempo dipende dalla macchina. Il criterio di
//! ARCHITECTURE §6bis è < 150 ms per la query Panoramica con 500k posting.

use chrono::NaiveDate;
use cifra_api::Api;
use cifra_crypto::SecretKey;
use cifra_domain::{
    Account, AccountKind, Category, CategoryKind, EntryId, EntrySource, EntryStatus, JournalEntry,
    Posting,
};
use cifra_engine as engine;
use cifra_money::{Currency, Money};
use cifra_store::Store;
use std::env;
use std::time::{Duration, Instant};

fn date_for(index: usize) -> NaiveDate {
    let day = (index % 365) as u32 + 1;
    NaiveDate::from_yo_opt(2026, day).expect("data sintetica valida")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let postings: usize = env::args()
        .nth(1)
        .and_then(|value| value.parse().ok())
        .unwrap_or(500_000);
    if postings < 2 {
        return Err("servono almeno 2 posting".into());
    }
    let entries = postings / 2;

    let mut store = Store::in_memory(SecretKey::from_bytes([42_u8; 32]))?;
    let opened = NaiveDate::from_ymd_opt(2026, 1, 1).expect("data valida");
    let asset = Account::new(AccountKind::Asset, "Conto sintetico", Currency::EUR, opened);
    let expense = Account::new(
        AccountKind::Expense,
        "Spese sintetiche",
        Currency::EUR,
        opened,
    );
    let source = Account::new(
        AccountKind::Income,
        "Entrate sintetiche",
        Currency::EUR,
        opened,
    );
    store.insert_account(&asset)?;
    store.insert_account(&expense)?;
    store.insert_account(&source)?;
    let category = Category::new(CategoryKind::Expense, "Categoria sintetica");
    store.insert_category(&category)?;

    let started = Instant::now();
    let mut inserted = 0_usize;
    while inserted < entries {
        let batch_len = (entries - inserted).min(5_000);
        let batch: Vec<JournalEntry> = (0..batch_len)
            .map(|offset| {
                let index = inserted + offset;
                let id = EntryId::new();
                let amount = Money::from_minor(100, Currency::EUR);
                JournalEntry {
                    id,
                    booked_on: date_for(index),
                    value_on: date_for(index),
                    payee_id: None,
                    memo: format!("movimento sintetico {index}"),
                    status: EntryStatus::Cleared,
                    source: EntrySource::Import,
                    import_batch_id: None,
                    postings: vec![
                        Posting::new(id, asset.id, amount.checked_neg().expect("importo valido"))
                            .with_category(category.id),
                        Posting::new(id, expense.id, amount).with_category(category.id),
                    ],
                }
            })
            .collect();
        store.insert_entries(&batch)?;
        inserted += batch_len;
    }
    let seed_elapsed = started.elapsed();

    let api = Api::new(store, Currency::EUR);
    let period = cifra_domain::Period::year(2026)?;
    let store = api.store();
    let begin = Instant::now();
    let facts = store.overview_facts(
        NaiveDate::from_ymd_opt(2026, 1, 1).expect("inizio"),
        period.end,
    )?;
    let facts_elapsed = begin.elapsed();
    let begin = Instant::now();
    let balances = store.balances_for_overview(period.end)?;
    let balances_elapsed = begin.elapsed();
    println!(
        "aggregati: facts={:.1}ms rows={} balances={:.1}ms rows={}",
        milliseconds(facts_elapsed),
        facts.len(),
        milliseconds(balances_elapsed),
        balances.len()
    );
    let mut components = Vec::new();
    let mut timed =
        |name: &str, task: &mut dyn FnMut() -> Result<(), Box<dyn std::error::Error>>| {
            let begin = Instant::now();
            task()?;
            components.push((name.to_string(), begin.elapsed()));
            Ok::<(), Box<dyn std::error::Error>>(())
        };
    timed("net_worth", &mut || {
        std::hint::black_box(engine::net_worth(store, period.end, Currency::EUR)?);
        Ok(())
    })?;
    timed("statement", &mut || {
        std::hint::black_box(engine::income_statement(store, period, Currency::EUR)?);
        Ok(())
    })?;
    timed("sankey", &mut || {
        std::hint::black_box(engine::sankey(store, period, Currency::EUR)?);
        Ok(())
    })?;
    timed("budgets", &mut || {
        std::hint::black_box(engine::budget_progress(store, period, Currency::EUR)?);
        Ok(())
    })?;
    timed("insights", &mut || {
        std::hint::black_box(engine::insights(store, period, Currency::EUR)?);
        Ok(())
    })?;
    timed("upcoming", &mut || {
        std::hint::black_box(engine::upcoming(store, period.end, 30)?);
        Ok(())
    })?;
    timed("monthly", &mut || {
        std::hint::black_box(engine::monthly_flows(store, period.end, 12, Currency::EUR)?);
        Ok(())
    })?;
    timed("passive", &mut || {
        std::hint::black_box(engine::passive_income(store, period, Currency::EUR)?);
        Ok(())
    })?;
    println!(
        "componenti: {}",
        components
            .iter()
            .map(|(name, elapsed)| format!("{name}={:.1}ms", milliseconds(*elapsed)))
            .collect::<Vec<_>>()
            .join(" ")
    );
    let _ = api.overview(period)?;
    let mut samples = Vec::with_capacity(7);
    for _ in 0..7 {
        let begin = Instant::now();
        let overview = api.overview(period)?;
        let elapsed = begin.elapsed();
        std::hint::black_box(&overview);
        samples.push(elapsed);
    }
    samples.sort_unstable();
    let median = samples[samples.len() / 2];
    let p95 = samples[(samples.len() * 95 / 100).min(samples.len() - 1)];
    let max = *samples.last().expect("almeno un campione");
    println!(
        "posting={postings} entries={entries} seed={:.3}s overview median={:.1}ms p95={:.1}ms max={:.1}ms",
        seed_elapsed.as_secs_f64(),
        milliseconds(median),
        milliseconds(p95),
        milliseconds(max)
    );
    if median >= Duration::from_millis(150) {
        return Err(format!(
            "query Panoramica oltre soglia: {:.1}ms >= 150ms",
            milliseconds(median)
        )
        .into());
    }
    Ok(())
}

fn milliseconds(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
}
