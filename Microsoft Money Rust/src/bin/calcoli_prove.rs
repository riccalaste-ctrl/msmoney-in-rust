//! calcoli_prove — genera `proofs/calcoli/*.json`.
//!
//! Ogni file è una prova nel senso del piano: **input**, **valore atteso
//! dell'originale** (con la fonte da cui è stato letto), **valore della
//! replica** e `equal`. Il ledger `tools/calculation_ledger.py` legge questi
//! file e non accetta come «provata» una voce senza prova, o con `equal` falso.
//!
//! Le fonti sono sempre tracciabili a un file del repository:
//!
//! - `hacct.amtPI` della fixture prestito (rata calcolata dall'originale e
//!   memorizzata nell'archivio);
//! - `screenshots/orig/*.json` — le catture dell'originale in esecuzione, con i
//!   totali dei rendiconti letti riga per riga;
//! - `assets/sample.mny` — le fatture e i pagamenti che l'originale ha scritto;
//! - `fixtures/valuta_estera.mny` — il conto in euro con il cambio dell'archivio.
//!
//! Se un archivio non è presente la prova non viene inventata: il file non
//! esiste, e il ledger classifica la voce `non_dimostrata`.
//!
//! Uso:
//!   cargo run --bin calcoli_prove
//!   python tools/calculation_ledger.py          # riepilogo
//!   python tools/calculation_ledger.py --check  # cancello severo

use std::fs;
use std::path::{Path, PathBuf};

use chrono::NaiveDate;
use serde_json::{json, Value};

use microsoft_money_rust::arith::{div_round, scale_decimal, Rounding};
use microsoft_money_rust::engine::{currency, invoices, loans, reports};
use microsoft_money_rust::mny;
use microsoft_money_rust::money::{Money, Price};
use microsoft_money_rust::storage::Db;

/// Radice del progetto: le prove vivono accanto al codice che le produce.
fn radice() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Importa un archivio in memoria; `None` se il file non c'è o non si legge.
///
/// Nessuna prova viene scritta da un archivio mancante: meglio una voce
/// `non_dimostrata` che un numero inventato.
fn importa_in_memoria(path: &Path) -> Option<Db> {
    if !path.is_file() {
        return None;
    }
    let mut db = Db::memory(false).ok()?;
    mny::import_mny(&mut db, path).ok()?;
    Some(db)
}

/// Scrive una prova e restituisce `true` se i due valori coincidono.
#[allow(clippy::too_many_arguments)]
fn scrivi(
    out: &Path,
    id: &str,
    area: &str,
    kind: &str,
    fonte: &str,
    input: Value,
    atteso: i64,
    ottenuto: i64,
    extra: Value,
) -> bool {
    let equal = atteso == ottenuto;
    let body = json!({
        "id": id,
        "area": area,
        "kind": kind,
        "fonte": fonte,
        "input": input,
        "atteso": atteso,
        "ottenuto": ottenuto,
        "equal": equal,
        "extra": extra,
        "generato_da": "src/bin/calcoli_prove.rs",
    });
    let text = serde_json::to_string_pretty(&body).expect("serializzazione della prova");
    fs::write(out.join(format!("{id}.json")), format!("{text}\n")).expect("scrittura della prova");
    equal
}

fn main() {
    let out = radice().join("proofs").join("calcoli");
    fs::create_dir_all(&out).expect("cartella delle prove");
    let mut ok = 0u32;
    let mut ko = 0u32;
    let mut assenti: Vec<String> = Vec::new();

    // ------------------------------------------- regola di arrotondamento
    // L'oracolo chiama `_RoundToInt` (inv7.ocx 0x6006a5c3) con la firma `dr`
    // (double in ingresso, intero letto dallo slot argomento: è lì che la
    // funzione scrive il risultato, dopo `trunc(x ± 0,5)`). Valori costruiti:
    // nessun archivio, nessun dato da interpretare.
    //
    // Output dell'originale, uno per uno:
    //   2,5 → 3   −2,5 → −3   2,4 → 2   2,6 → 3   3,5 → 4
    //   4,5 → 5   0,5 → 1    −0,5 → −1  2076,468 → 2076   −2076,468 → −2076
    const CASI: [(f64, i64); 10] = [
        (2.5, 3),
        (-2.5, -3),
        (2.4, 2),
        (2.6, 3),
        (3.5, 4),
        (4.5, 5),
        (0.5, 1),
        (-0.5, -1),
        (2076.468, 2076),
        (-2076.468, -2076),
    ];
    let mut per_regola = serde_json::Map::new();
    for modo in Rounding::ALL {
        let mut uguali = 0u32;
        let mut dettaglio = Vec::new();
        for (valore, atteso) in CASI {
            let nostro = div_round(scale_decimal(valore, 3), 1000, modo) as i64;
            if nostro == atteso {
                uguali += 1;
            }
            dettaglio.push(json!({"valore": valore, "originale": atteso, "nostro": nostro}));
        }
        per_regola.insert(
            modo.name().to_string(),
            json!({"casi_uguali": uguali, "dettaglio": dettaglio}),
        );
    }
    let nostro_2_5 = div_round(scale_decimal(2.5, 3), 1000, Rounding::HalfUp) as i64;
    if scrivi(
        &out,
        "arith__half_up",
        "aritmetica",
        "oracolo",
        "_RoundToInt di inv7.ocx (0x6006a5c3, firma dr) su 10 valori costruiti: l'originale arrotonda mezzi verso l'esterno",
        json!({
            "comando": "money_oracle.exe inv7.ocx 6006a5c3 dr <valore>",
            "valori": CASI.iter().map(|(v, _)| *v).collect::<Vec<_>>(),
        }),
        3,
        nostro_2_5,
        json!({"casi": CASI.len(), "per_regola": per_regola}),
    ) {
        ok += 1;
    } else {
        ko += 1;
    }

    // --------------------------------- divisione troncante a scaglioni
    // `RoundingHelper` (inv7.ocx 0x60019ac7, firma `rh`) e' la funzione con cui
    // l'originale porta un importo allo scaglione: con `up=0` restituisce
    // `trunc(v / passo) * passo`, verso lo zero anche sui negativi. Passo 100,
    // valori costruiti, uscite lette dall'oracolo:
    //   1234 -> 1200     -1234 -> -1200   1250 -> 1200   -1250 -> -1200
    //     99 -> 0          -99 -> 0       100 -> 100     -100 -> -100
    //    149 -> 100        -149 -> -100
    const SCAGLIONI: [(i64, i64); 10] = [
        (1234, 1200),
        (-1234, -1200),
        (1250, 1200),
        (-1250, -1200),
        (99, 0),
        (-99, 0),
        (100, 100),
        (-100, -100),
        (149, 100),
        (-149, -100),
    ];
    let mut casi_uguali = 0u32;
    let mut casi = Vec::new();
    for (valore, atteso) in SCAGLIONI {
        let nostro = div_round(valore as i128, 100, Rounding::Truncate) as i64 * 100;
        if nostro == atteso {
            casi_uguali += 1;
        }
        casi.push(json!({"valore": valore, "originale": atteso, "nostro": nostro}));
    }
    let nostro_1250 = div_round(1250i128, 100, Rounding::Truncate) as i64 * 100;
    if scrivi(
        &out,
        "arith__truncate",
        "aritmetica",
        "oracolo",
        "RoundingHelper di inv7.ocx (0x60019ac7, firma rh, canale up=0) su 10 valori costruiti al passo 100: la divisione dell'originale tronca verso lo zero",
        json!({
            "comando": "money_oracle.exe inv7.ocx 60019ac7 rh <valore> 1 0",
            "passo": 100,
            "casi_uguali": casi_uguali,
        }),
        1200,
        nostro_1250,
        json!({"casi": casi}),
    ) {
        ok += 1;
    } else {
        ko += 1;
    }

    // ------------------------------------- arrotondamento per eccesso
    // Canale `up=1` della stessa `RoundingHelper` (inv7.ocx 0x60019ac7, firma
    // `rh`): somma `passo-1` e tronca verso lo zero. Passo 100, valori
    // costruiti, uscite lette dall'oracolo:
    //   1234 -> 1300   -1234 -> -1100   1250 -> 1300   -1250 -> -1100
    //     99 -> 100      -99 -> 0        100 -> 100     -100 -> 0
    //    149 -> 200     -149 -> 0         -1 -> 0       -101 -> 0
    //   -201 -> -100       1 -> 100      250 -> 300
    const ECCESSO: [(i64, i64); 14] = [
        (1234, 1300),
        (-1234, -1100),
        (1250, 1300),
        (-1250, -1100),
        (99, 100),
        (-99, 0),
        (100, 100),
        (-100, 0),
        (149, 200),
        (-149, 0),
        (-1, 0),
        (-101, 0),
        (-201, -100),
        (250, 300),
    ];
    let mut eccesso_uguali = 0u32;
    let mut eccesso_casi = Vec::new();
    for (valore, atteso) in ECCESSO {
        let nostro = div_round(valore as i128, 100, Rounding::Up) as i64 * 100;
        if nostro == atteso {
            eccesso_uguali += 1;
        }
        eccesso_casi.push(json!({"valore": valore, "originale": atteso, "nostro": nostro}));
    }
    let nostro_up_1250 = div_round(1250i128, 100, Rounding::Up) as i64 * 100;
    if scrivi(
        &out,
        "arith__up",
        "aritmetica",
        "oracolo",
        "RoundingHelper di inv7.ocx (0x60019ac7, firma rh, canale up=1) su 14 valori costruiti al passo 100: somma passo-1 e tronca verso lo zero",
        json!({
            "comando": "money_oracle.exe inv7.ocx 60019ac7 rh <valore> 1 1",
            "passo": 100,
            "casi_uguali": eccesso_uguali,
        }),
        1300,
        nostro_up_1250,
        json!({"casi": eccesso_casi}),
    ) {
        ok += 1;
    } else {
        ko += 1;
    }

    // ---------------------------------------------------------- prestiti
    // La rata memorizzata dall'originale sul conto prestito della fixture:
    // capitale 10.000.000 di lire, tasso 5%, 60 rate → `amtPI` 188.712,34
    // (VALUTAZIONE_GAP_X.md §3.10, GAP-010).
    let capitale = Money::from_units(10_000_000);
    let atteso_rata = 18_871_234_i64;
    let mut per_regola = serde_json::Map::new();
    let mut corrispondenti: Vec<&'static str> = Vec::new();
    for mode in Rounding::ALL {
        let value = loans::french_payment_with(capitale, 5.0, 60, mode);
        per_regola.insert(mode.name().to_string(), json!(value.cents()));
        if value.cents() == atteso_rata {
            corrispondenti.push(mode.name());
        }
    }
    let half_up = loans::french_payment(capitale, 5.0, 60);
    let prova_rata = json!({
        "capitale": capitale.cents(),
        "tasso_percento": 5.0,
        "rate": 60,
        "per_regola": per_regola,
        "regole_corrispondenti": corrispondenti,
    });
    if scrivi(
        &out,
        "loans__rata_francese",
        "prestiti",
        "valore_visibile",
        "hacct.amtPI 188.712,34 della fixture .parity/loan_session3.mny (§3.10 di VALUTAZIONE_GAP_X.md)",
        json!({"capitale": capitale.cents(), "tasso_percento": 5.0, "rate": 60}),
        atteso_rata,
        half_up.cents(),
        prova_rata.clone(),
    ) {
        ok += 1;
    } else {
        ko += 1;
    }

    // Misura: quante regole di arrotondamento riproducono l'unico valore
    // originale noto? Se ne basta una sola la regola è dimostrata; se le
    // riproducono tutte, il valore non le distingue e la voce resta
    // `non_dimostrata` nel ledger. Qui non si scrive una prova che non prova
    // nulla: si stampa il motivo. Il conteggio per regola resta dentro la prova
    // della rata, dove è un fatto misurato.
    if corrispondenti.len() > 1 {
        println!(
            "nota: la rata originale non distingue le regole di arrotondamento ({} la riproducono)",
            corrispondenti.join(", ")
        );
    } else if corrispondenti == ["half_up"] {
        println!("nota: solo half_up riproduce la rata originale");
    }

    // I parametri del prestito letti dall'archivio devono essere quelli su cui
    // l'originale ha calcolato la rata: se cambiano, la prova sopra non vale.
    let fixture_prestito = radice().join(".parity").join("loan_session3.mny");
    match importa_in_memoria(&fixture_prestito) {
        Some(db) => {
            let mut trovato = None;
            for conto in db.accounts().unwrap_or_default() {
                if let Ok(Some(termini)) = db.loan_terms(conto.id) {
                    trovato = Some((conto.id, termini));
                    break;
                }
            }
            if let Some((conto, termini)) = trovato {
                let coerenti = termini.principal == capitale
                    && (termini.annual_rate - 5.0).abs() < 1e-9
                    && termini.months == 60;
                let ottenuto = if coerenti { termini.principal.cents() } else { -1 };
                if scrivi(
                    &out,
                    "loans__parametri_fixture",
                    "prestiti",
                    "fixture",
                    ".parity/loan_session3.mny, tabella loan_terms importata da hacct",
                    json!({"conto": conto, "capitale_atteso": capitale.cents(), "tasso_atteso": 5.0, "rate_attese": 60}),
                    capitale.cents(),
                    ottenuto,
                    json!({
                        "tasso": termini.annual_rate,
                        "rate": termini.months,
                        "metodo": termini.method,
                        "campi_coerenti": coerenti
                    }),
                ) {
                    ok += 1;
                } else {
                    ko += 1;
                }
            } else {
                assenti.push("loans__parametri_fixture: nessun conto prestito nella fixture".into());
            }
        }
        None => assenti.push(format!(
            "loans__parametri_fixture: fixture assente ({})",
            fixture_prestito.display()
        )),
    }

    // --------------------------------------------------------- rendiconti
    // Valori letti dall'originale in esecuzione e fissati in
    // `engine::reports::dati_originale`, con il nome della cattura.
    use reports::dati_originale as orig;
    let reference = radice().join(".parity").join("reference.mny");
    match importa_in_memoria(&reference) {
        Some(db) => {
            let inizio = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
            let fine = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap();
            let conto = reports::income_statement(&db, inizio, fine).expect("conto economico");
            let coerenti =
                conto.total_expense.cents() == orig::SPESE_2026 && conto.net.cents() == orig::NETTO_2026;
            if scrivi(
                &out,
                "reports__conto_economico_2026",
                "rendiconti",
                "valore_visibile",
                "screenshots/orig/orig_r_incassi-2026_07_personalizzato.json (Incassi e spese 2026)",
                json!({"archivio": ".parity/reference.mny", "dal": "2026-01-01", "al": "2026-12-31"}),
                orig::ENTRATE_2026,
                if coerenti { conto.total_income.cents() } else { -1 },
                json!({
                    "spese": conto.total_expense.cents(),
                    "spese_attese": orig::SPESE_2026,
                    "netto": conto.net.cents(),
                    "netto_atteso": orig::NETTO_2026,
                    "tre_campi_coerenti": coerenti
                }),
            ) {
                ok += 1;
            } else {
                ko += 1;
            }

            let patrimonio = reports::net_worth_at(&db, fine).expect("patrimonio");
            if scrivi(
                &out,
                "reports__patrimonio_2026",
                "rendiconti",
                "valore_visibile",
                "screenshots/orig/orig_r_patrimonio-20261231_07_personalizzato.json",
                json!({"archivio": ".parity/reference.mny", "al": "2026-12-31"}),
                orig::ATTIVITA_2026,
                patrimonio.assets.cents(),
                json!({
                    "netto": patrimonio.net.cents(),
                    "netto_atteso": orig::PATRIMONIO_2026,
                    "conti": patrimonio.accounts.len(),
                    "conti_attesi": orig::CONTI_2026.len()
                }),
            ) {
                ok += 1;
            } else {
                ko += 1;
            }

            let flusso = reports::cash_flow(&db, inizio, 12).expect("flusso di cassa");
            let entrate: i64 = flusso.iter().map(|m| m.inflow.cents()).sum();
            let spese: i64 = flusso.iter().map(|m| m.outflow.cents()).sum();
            let netto: i64 = flusso.iter().map(|m| m.net().cents()).sum();
            let mesi_coerenti = flusso.len() == 12
                && flusso
                    .iter()
                    .enumerate()
                    .all(|(i, m)| m.inflow.cents() == orig::MESI_ENTRATE[i])
                && flusso
                    .iter()
                    .enumerate()
                    .all(|(i, m)| m.outflow.cents() == orig::MESI_SPESE[i]);
            if scrivi(
                &out,
                "reports__flusso_2026",
                "rendiconti",
                "valore_visibile",
                "screenshots/orig/orig_r_flusso-2026_07_personalizzato.json (colonne mensili)",
                json!({"archivio": ".parity/reference.mny", "dal": "2026-01-01", "mesi": 12}),
                orig::ENTRATE_2026,
                if mesi_coerenti { entrate } else { -1 },
                json!({
                    "spese": spese,
                    "spese_attese": orig::SPESE_2026,
                    "netto": netto,
                    "netto_atteso": orig::NETTO_2026,
                    "mesi_coerenti": mesi_coerenti
                }),
            ) {
                ok += 1;
            } else {
                ko += 1;
            }
        }
        None => assenti.push(format!(
            "rendiconti: archivio di riferimento assente ({})",
            reference.display()
        )),
    }

    // ------------------------------------------------------------- fatture
    let sample = radice().join("assets").join("sample.mny");
    match importa_in_memoria(&sample) {
        Some(db) => {
            let fatture = db.invoices().unwrap_or_default();
            let totale: i64 = fatture
                .iter()
                .map(|f| invoices::totals(&f.lines).total.cents())
                .sum();
            if scrivi(
                &out,
                "invoices__totali_campione",
                "fatture",
                "fixture",
                "hUKInvForm del campione originale: totale testate 248.400.000,00 ITL (§3.11 di VALUTAZIONE_GAP_X.md)",
                json!({"archivio": "assets/sample.mny"}),
                24_840_000_000,
                if fatture.len() == 69 { totale } else { -1 },
                json!({"fatture": fatture.len(), "fatture_attese": 69}),
            ) {
                ok += 1;
            } else {
                ko += 1;
            }

            let pagamenti: i64 = db
                .conn
                .query_row("SELECT COALESCE(SUM(amount_x4),0) FROM invoice_payments", [], |r| {
                    r.get(0)
                })
                .unwrap_or(0);
            let numero_pagamenti: i64 = db
                .conn
                .query_row("SELECT COUNT(*) FROM invoice_payments", [], |r| r.get(0))
                .unwrap_or(0);
            if scrivi(
                &out,
                "invoices__pagamenti_campione",
                "fatture",
                "fixture",
                "hUKInvPayments del campione originale: 61 pagamenti, 219.600.000,00 ITL",
                json!({"archivio": "assets/sample.mny"}),
                2_196_000_000_000,
                if numero_pagamenti == 61 { pagamenti } else { -1 },
                json!({"pagamenti": numero_pagamenti, "pagamenti_attesi": 61}),
            ) {
                ok += 1;
            } else {
                ko += 1;
            }
        }
        None => assenti.push(format!("fatture: campione assente ({})", sample.display())),
    }

    // ------------------------------------- totali per fattura (uno per uno)
    // La somma delle 69 testate può coincidere per compensazione; questa prova
    // confronta ogni singola fattura con il totale che l'originale ha scritto
    // in `invoices.total_x4`. Dimostra la regola «arrotonda la riga, poi somma»
    // documento per documento, non solo in aggregato.
    if let Some(db) = importa_in_memoria(&sample) {
        let fatture = db.invoices().unwrap_or_default();
        let mut st = db
            .conn
            .prepare("SELECT id,total_x4 FROM invoices WHERE total_x4 IS NOT NULL")
            .expect("query totali per fattura");
        let totali: Vec<(i64, i64)> = st
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .expect("lettura totali per fattura")
            .filter_map(Result::ok)
            .collect();
        let coerenti = fatture
            .iter()
            .filter(|f| {
                totali
                    .iter()
                    .find(|(id, _)| *id == f.id)
                    .map(|(_, x4)| invoices::totals(&f.lines).total.cents() == x4 / 100)
                    .unwrap_or(false)
            })
            .count();
        if scrivi(
            &out,
            "invoices__totali_per_fattura",
            "fatture",
            "fixture",
            "invoices.total_x4 del campione originale, confrontato fattura per fattura",
            json!({"archivio": "assets/sample.mny", "fatture_con_totale": totali.len()}),
            totali.len() as i64,
            coerenti as i64,
            json!({"fatture": fatture.len()}),
        ) {
            ok += 1;
        } else {
            ko += 1;
        }
    }

    // --------------------------------- ricerca del mezzo centesimo, per archivio
    // Un valore che cade esattamente su mezzo centesimo è l'unico che può
    // distinguere `half_up` da `half_even` e da `truncate`. Qui si contano in
    // ogni archivio disponibile, colonna per colonna: se il conto è zero, la
    // regola non è dimostrabile con questi dati — ed è un fatto misurato, non
    // un'ipotesi.
    let archivi = [
        "assets/sample.mny",
        ".parity/reference.mny",
        ".parity/reference_aggiornato.mny",
        ".parity/record_replica.mny",
        "fixtures/valuta_estera.mny",
        ".parity/loan_session3.mny",
        ".parity/loan_session3b.mny",
        ".parity/loan_session4.mny",
    ];
    let colonne = [
        ("transactions", "amount_x4"),
        ("transactions", "vat_x4"),
        ("tx_splits", "amount_x4"),
        ("invoice_lines", "line_balance_x4"),
        ("invoice_lines", "unit_price_x4"),
        ("invoice_payments", "amount_x4"),
        ("scheduled", "amount_x4"),
        ("scheduled_occurrences", "amount_x4"),
        ("investment_tx", "price_x4"),
    ];
    let mut scansione = Vec::new();
    let mut mezzi_totali = 0i64;
    let mut righe_totali = 0i64;
    for archivio in archivi {
        let Some(db) = importa_in_memoria(&radice().join(archivio)) else {
            continue;
        };
        let mut righe = 0i64;
        let mut mezzi = 0i64;
        for (tabella, colonna) in colonne {
            let sql = format!(
                "SELECT COUNT(*), COALESCE(SUM(CASE WHEN {colonna} % 100 IN (50,-50) THEN 1 ELSE 0 END),0) \
                 FROM {tabella}"
            );
            if let Ok((n, m)) = db
                .conn
                .query_row(&sql, [], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))
            {
                righe += n;
                mezzi += m;
            }
        }
        let totali_mezzo: i64 = db
            .conn
            .query_row(
                "SELECT COUNT(*) FROM invoices WHERE total_x4 % 100 IN (50,-50)",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);
        mezzi_totali += mezzi + totali_mezzo;
        righe_totali += righe;
        scansione.push(json!({
            "archivio": archivio,
            "righe_x4": righe,
            "su_mezzo_centesimo": mezzi,
            "totali_fattura_su_mezzo_centesimo": totali_mezzo,
        }));
    }
    let corpo = json!({
        "nota": "valori x4 che cadono esattamente su mezzo centesimo: gli unici che possono distinguere le quattro regole di arrotondamento",
        "archivi": scansione,
        "righe_esaminate": righe_totali,
        "casi_discriminanti": mezzi_totali,
    });
    fs::write(
        out.join("_ricerca_mezzi_archivi.json"),
        format!("{}\n", serde_json::to_string_pretty(&corpo).expect("serializzazione della scansione")),
    )
    .expect("scrittura della scansione");
    println!(
        "scansione mezzo centesimo: {righe_totali} righe x4 esaminate in {} archivi, {mezzi_totali} casi discriminanti",
        scansione.len()
    );

    // ------------------------------- investimenti: prezzo × quote dall'archivio
    // Gli acquisti titoli conservano prezzo (millesimi), quote (1/10000) e
    // l'importo che l'originale ha calcolato. Sono 40 righe reali, molte con
    // prezzo a tre decimali e risultato sotto il centesimo: è il confronto
    // diretto di `Price::value` con un solo arrotondamento.
    let mut confrontabili = 0i64;
    let mut coerenti = 0i64;
    for archivio in archivi {
        let Some(db) = importa_in_memoria(&radice().join(archivio)) else {
            continue;
        };
        let mut righe: Vec<(f64, i64, i64)> = Vec::new();
        if let Ok(mut st) = db
            .conn
            .prepare("SELECT shares, price, amount FROM investment_tx WHERE price > 0 AND shares > 0")
        {
            righe = st
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
                .map(|it| it.filter_map(Result::ok).collect())
                .unwrap_or_default();
        }
        for (quote, prezzo, importo) in righe {
            confrontabili += 1;
            if Price::from_milli(prezzo).value(quote).cents() == importo {
                coerenti += 1;
            }
        }
    }
    if scrivi(
        &out,
        "investments__prezzo_per_quote",
        "investimenti",
        "fixture",
        "investment_tx degli archivi originali: importo scritto dall'originale = prezzo × quote",
        json!({"archivi": archivi.len(), "righe_confrontabili": confrontabili}),
        confrontabili,
        coerenti,
        json!({"regola": "un solo arrotondamento ai centesimi"}),
    ) {
        ok += 1;
    } else {
        ko += 1;
    }

    // --------------------------------------- prestiti: rate spezzate dall'originale
    // La fixture prestiti conserva, per ogni rata, il movimento «Capitale» con
    // due ripartizioni: il pagamento (positivo) e gli interessi (negativo).
    // Sono i numeri che l'originale ha calcolato rata per rata: qui si
    // confrontano con il piano della replica, uno per uno.
    if let Some(db) = importa_in_memoria(&radice().join(".parity/loan_session3.mny")) {
        use microsoft_money_rust::model::AccountKind;
        let conto = db
            .accounts()
            .unwrap_or_default()
            .into_iter()
            .find(|a| a.kind == AccountKind::Loan);
        if let Some(conto) = conto {
            let condizioni = db.loan_terms(conto.id).ok().flatten();
            let mut movimenti: Vec<(i64, i64)> = Vec::new();
            if let Ok(mut st) = db
                .conn
                .prepare("SELECT id,amount FROM transactions WHERE account_id=?1 ORDER BY date,id")
            {
                movimenti = st
                    .query_map([conto.id], |r| Ok((r.get(0)?, r.get(1)?)))
                    .map(|it| it.filter_map(Result::ok).collect())
                    .unwrap_or_default();
            }
            // (pagamento, interessi, capitale) delle rate spezzate in due.
            let mut rate: Vec<(i64, i64, i64)> = Vec::new();
            for (id, importo) in &movimenti {
                let mut quote: Vec<i64> = Vec::new();
                if let Ok(mut st) = db
                    .conn
                    .prepare("SELECT amount FROM tx_splits WHERE transaction_id=?1")
                {
                    quote = st
                        .query_map([id], |r| r.get(0))
                        .map(|it| it.filter_map(Result::ok).collect())
                        .unwrap_or_default();
                }
                quote.sort_unstable();
                if quote.len() == 2 {
                    let (neg, pos) = (quote[0], quote[1]);
                    if pos > 0 && neg < 0 && pos + neg == *importo {
                        rate.push((pos, -neg, *importo));
                    }
                }
            }
            if let Some(t) = condizioni {
                // Le date non entrano negli importi: il piano si confronta sulle
                // rate, non sui giorni.
                let p = loans::LoanParams::new(t.principal, t.annual_rate, t.months);
                let piano = loans::schedule(&p);
                let n = rate.len().min(piano.len());
                let (mut interessi_ok, mut capitale_ok, mut residuo_ok) = (0usize, 0usize, 0usize);
                let mut residuo = t.principal;
                for (i, (_, interessi, capitale)) in rate.iter().take(n).enumerate() {
                    if piano[i].interest.cents() == *interessi {
                        interessi_ok += 1;
                    }
                    if piano[i].principal.cents() == *capitale {
                        capitale_ok += 1;
                    }
                    residuo -= Money::from_cents(*capitale);
                    if piano[i].balance.cents() == residuo.cents() {
                        residuo_ok += 1;
                    }
                }
                // Solo le rate che l'archivio contiene: `total_interest` sul
                // piano intero conterebbe anche i mesi non ancora registrati.
                let somma_interessi: i64 = rate.iter().map(|(_, i, _)| *i).sum();
                let somma_nostra: i64 = piano.iter().take(n).map(|r| r.interest.cents()).sum();
                let input = json!({
                    "archivio": ".parity/loan_session3.mny",
                    "conto": conto.id,
                    "rate_spezzate": rate.len(),
                    "rate_confrontate": n,
                });
                if scrivi(
                    &out,
                    "loans__interesse_rata",
                    "prestiti",
                    "fixture",
                    "ripartizione «Interessi» di ogni movimento «Capitale» del conto prestito nell'archivio originale",
                    input.clone(),
                    n as i64,
                    interessi_ok as i64,
                    json!({"prima_rata_interessi": rate.first().map(|r| r.1)}),
                ) {
                    ok += 1;
                } else {
                    ko += 1;
                }
                if scrivi(
                    &out,
                    "loans__capitale_rata",
                    "prestiti",
                    "fixture",
                    "importo del movimento «Capitale» di ogni rata nell'archivio originale",
                    input.clone(),
                    n as i64,
                    capitale_ok as i64,
                    json!({"prima_rata_capitale": rate.first().map(|r| r.2)}),
                ) {
                    ok += 1;
                } else {
                    ko += 1;
                }
                if scrivi(
                    &out,
                    "loans__residuo_rata",
                    "prestiti",
                    "fixture",
                    "residuo dopo ogni rata: capitale iniziale meno le quote capitale che l'originale ha registrato",
                    input.clone(),
                    n as i64,
                    residuo_ok as i64,
                    json!({"capitale": t.principal.cents()}),
                ) {
                    ok += 1;
                } else {
                    ko += 1;
                }
                if scrivi(
                    &out,
                    "loans__interessi_totali",
                    "prestiti",
                    "fixture",
                    "somma delle ripartizioni «Interessi» di tutte le rate dell'archivio originale",
                    json!({"rate": rate.len()}),
                    somma_interessi,
                    somma_nostra,
                    json!({"rate_confrontate": n}),
                ) {
                    ok += 1;
                } else {
                    ko += 1;
                }
                // Inversione: dal pagamento che l'originale ha scritto si deve
                // tornare al tasso che l'originale ha scritto.
                let tasso_atteso = (t.annual_rate * 100.0).round() as i64;
                let tasso_ottenuto = match rate.first() {
                    Some((pagamento, _, _)) => loans::rate_for_payment(
                        t.principal,
                        Money::from_cents(*pagamento),
                        t.months,
                    )
                    .map(|r| (r * 100.0).round() as i64)
                    .unwrap_or(-1),
                    None => -1,
                };
                if scrivi(
                    &out,
                    "loans__rate_for_payment",
                    "prestiti",
                    "fixture",
                    "tasso memorizzato dall'originale (hacct.amtRate) ritrovato invertendo la rata che ha scritto",
                    json!({"capitale": t.principal.cents(), "rata": rate.first().map(|r| r.0), "rate": t.months}),
                    tasso_atteso,
                    tasso_ottenuto,
                    json!({"tasso_originale": t.annual_rate}),
                ) {
                    ok += 1;
                } else {
                    ko += 1;
                }
            }
        }
    }

    // ------------------------------------------- ricerca del mezzo centesimo
    // `invoices.total_x4` è il totale che l'originale ha scritto nell'archivio.
    // Se una riga cade esattamente su mezzo centesimo di IVA, i quattro modi di
    // arrotondamento danno totali diversi e l'archivio dice quale ha usato.
    // Se invece nessuna riga ci cade, nessun totale può discriminare: è il
    // motivo misurato per cui la regola resta `non_dimostrata`.
    if let Some(db) = importa_in_memoria(&sample) {
        let mut st = db
            .conn
            .prepare("SELECT id, total_x4 FROM invoices WHERE total_x4 IS NOT NULL")
            .expect("query testate per la ricerca");
        let testate: Vec<(i64, i64)> = st
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .expect("lettura testate")
            .filter_map(Result::ok)
            .collect();
        let mut stl = db
            .conn
            .prepare(
                "SELECT invoice_id, quantity, unit_price, vat_rate, unit_price_x4, line_balance_x4 \
                 FROM invoice_lines",
            )
            .expect("query righe per la ricerca");
        let righe: Vec<(i64, f64, i64, f64, Option<i64>, Option<i64>)> = stl
            .query_map([], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?))
            })
            .expect("lettura righe")
            .filter_map(Result::ok)
            .collect();

        const MILE: i128 = 1_000_000;
        let mut con_totale = 0usize;
        let mut per_modo = [0usize; 4];
        let mut discriminanti = 0usize;
        let mut righe_mezzo = 0usize;
        let mut da_line_balance = 0usize;
        let mut sottocentesimo = 0usize;
        for (id, totale_x4) in &testate {
            let mie: Vec<&(i64, f64, i64, f64, Option<i64>, Option<i64>)> =
                righe.iter().filter(|r| r.0 == *id).collect();
            if mie.is_empty() {
                continue;
            }
            con_totale += 1;
            if totale_x4 % 100 != 0 {
                sottocentesimo += 1;
            }
            let mut totali = [0i128; 4];
            for riga in mie {
                let (_, quantita, unit_price, aliquota, unit_x4, line_x4) = *riga;
                let q4 = (quantita * 10_000.0).round() as i128;
                let imponibile_x4: i128 = match line_x4 {
                    Some(v) if v != 0 => {
                        da_line_balance += 1;
                        v as i128
                    }
                    _ => match unit_x4 {
                        Some(u) if u != 0 => div_round(u as i128 * q4, 10_000, Rounding::HalfUp),
                        _ => div_round((unit_price as i128) * 100 * q4, 10_000, Rounding::HalfUp),
                    },
                };
                // 1 centesimo = 100 unità da 1/10000, quindi:
                //   centesimi = x4 / 100
                //   iva_cent = x4 · aliquota / (1e6 · 100 · 100)
                let aliquota_e6 = (aliquota * MILE as f64).round() as i128;
                let numeratore_iva = imponibile_x4 * aliquota_e6;
                let denominatore_iva = MILE * 100 * 100;
                let resto = numeratore_iva % denominatore_iva;
                if resto != 0 && resto.unsigned_abs() * 2 == denominatore_iva as u128 {
                    righe_mezzo += 1;
                }
                for (i, modo) in Rounding::ALL.iter().enumerate() {
                    let imponibile = div_round(imponibile_x4, 100, *modo);
                    let iva = div_round(numeratore_iva, denominatore_iva, *modo);
                    totali[i] += imponibile + iva;
                }
            }
            let distinti = totali.iter().collect::<std::collections::BTreeSet<_>>().len();
            if distinti > 1 {
                discriminanti += 1;
            }
            let atteso = (*totale_x4 as i128) / 100;
            for (i, _) in Rounding::ALL.iter().enumerate() {
                if totali[i] == atteso {
                    per_modo[i] += 1;
                }
            }
        }

        let somma_totali: i128 = testate.iter().map(|(_, t)| *t as i128 / 100).sum();
        let mut esempi = Vec::new();
        for (id, totale_x4) in testate.iter().take(4) {
            if let Some(riga) = righe.iter().find(|r| r.0 == *id) {
                esempi.push(json!({
                    "id": id,
                    "total_x4": totale_x4,
                    "total_x4_div100": *totale_x4 / 100,
                    "line_balance_x4": riga.5,
                    "unit_price": riga.2,
                    "unit_price_x4": riga.4,
                    "quantity": riga.1,
                    "vat_rate": riga.3,
                }));
            }
        }
        let mut riepilogo = serde_json::Map::new();
        riepilogo.insert("archivio".into(), json!("assets/sample.mny"));
        riepilogo.insert("somma_total_x4_div100".into(), json!(somma_totali as i64));
        riepilogo.insert("esempi".into(), Value::Array(esempi));
        riepilogo.insert("fatture_con_totale".into(), json!(con_totale));
        riepilogo.insert("righe_da_line_balance_x4".into(), json!(da_line_balance));
        riepilogo.insert("righe_su_mezzo_centesimo".into(), json!(righe_mezzo));
        riepilogo.insert("fatture_discriminanti".into(), json!(discriminanti));
        riepilogo.insert("totali_non_interi_al_centesimo".into(), json!(sottocentesimo));
        for (i, modo) in Rounding::ALL.iter().enumerate() {
            riepilogo.insert(
                format!("fatture_riprodotte_{}", modo.name()),
                json!(per_modo[i]),
            );
        }
        let testo = serde_json::to_string_pretty(&Value::Object(riepilogo)).expect("serializzazione");
        fs::write(out.join("_ricerca_mezzo_centesimo.json"), format!("{testo}\n"))
            .expect("scrittura della ricerca");
        println!(
            "ricerca mezzo centesimo: {} fatture con totale, {} righe su mezzo centesimo, {} fatture discriminanti, riprodotte half_up {}/half_even {}/truncate {}/up {}",
            con_totale,
            righe_mezzo,
            discriminanti,
            per_modo[0],
            per_modo[1],
            per_modo[2],
            per_modo[3]
        );
    }

    // ------------------------------------------------------------- valute
    // Il conto in euro della fixture originale: −1.000 EUR valgono −1.936.270
    // lire al cambio dell'archivio (GAP-009, fixture `valuta_estera.mny`).
    let convertito = currency::convert_with_rates(Money::from_units(-1_000), 1.0, 1936.27);
    if scrivi(
        &out,
        "currency__conto_eur_itl",
        "valute",
        "fixture",
        "fixtures/valuta_estera.mny: movimento di −1.000,00 EUR convertito in −1.936.270 ITL",
        json!({"importo": -1_000, "da": "EUR", "a": "ITL", "cambio": 1936.27}),
        -193_627_000,
        convertito.cents(),
        json!({"ritorno_in_eur": currency::convert_with_rates(convertito, 1936.27, 1.0).cents()}),
    ) {
        ok += 1;
    } else {
        ko += 1;
    }

    println!("prove scritte: {ok} coerenti, {ko} discordanti");
    for nota in &assenti {
        println!("  non scritta — {nota}");
    }
    if ko > 0 {
        std::process::exit(1);
    }
}
