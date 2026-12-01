//! dataset — costruisce l'archivio di prova e lo verifica.
//!
//! Legge `dataset/archivio_completo.json` (prodotto da
//! `tools/genera_dataset.py`: tre anni di operazioni, titoli, budget) e ne fa
//! un archivio vero, aggiungendo quello che il formato seed non copre:
//! scadenze, soggetti e fatture, movimenti di investimento, condizioni del
//! prestito. Poi stampa i totali ricalcolati dal motore, così il dataset non è
//! solo un file: è un controllo con numeri che si possono rifare.
//!
//! Esporta anche i QIF dei conti: è il ponte verso l'originale, che importa
//! QIF e salva l'archivio in `.mny` (la replica sa leggere il `.mny`, non
//! scriverlo: il formato MSISAM non è un formato nostro).
//!
//! Uso: cargo run --bin dataset

use std::path::PathBuf;

use chrono::{Datelike, NaiveDate};
use microsoft_money_rust::model::{
    InvestKind, Invoice, InvoiceKind, InvoiceLine, LoanTerms, Party, Scheduled,
};
use microsoft_money_rust::money::{Money, Price};
use microsoft_money_rust::qif;
use microsoft_money_rust::storage::Db;

use microsoft_money_rust::model::InvestmentTx;

fn data(testo: &str) -> NaiveDate {
    NaiveDate::parse_from_str(testo, "%Y-%m-%d").expect("data del dataset")
}

fn euro(centesimi: i64) -> String {
    format!("{:.2}", centesimi as f64 / 100.0)
}

fn main() -> anyhow::Result<()> {
    let radice = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let sorgente = radice.join("dataset/archivio_completo.json");
    let archivio = radice.join("dataset/archivio_completo.db");
    let json = std::fs::read_to_string(&sorgente)?;
    // Un archivio vecchio confonderebbe i numeri: si riparte da zero.
    let _ = std::fs::remove_file(&archivio);
    let mut db = Db::open(&archivio)?;
    // `Db::open` applica il seed dimostrativo al primo avvio: qui i dati sono
    // i nostri, quindi si parte da un archivio vuoto.
    db.clear_data()?;
    db.seed_from_json(&json)?;

    // --- scadenze: quello che ogni mese torna ---------------------------
    // La pianificazione copre sei mesi, non un solo giorno: ogni voce ritorna
    // nello stesso giorno di ogni mese, con l'importo della sua serie.
    let scadenze = [
        (1, 1, -80_000, "Proprietario", 202, "Affitto"),
        (1, 27, 265_000, "Datore di lavoro", 101, "Stipendio"),
        (1, 12, -9_000, "Energia", 203, "Luce e gas"),
        (1, 5, -23_000, "Banca - prestito auto", 270, "Rata"),
        (3, 20, -2_000, "Abbonamento", 250, "Rivista"),
    ];
    for mese in 1..=6u32 {
        for (conto, giorno, importo, voce, categoria, memo) in scadenze {
            let giorno_del_mese = NaiveDate::from_ymd_opt(2026, mese, giorno)
                .expect("giorno valido per ogni mese del semestre");
            let mut s = Scheduled {
                id: 0,
                account_id: conto,
                due_date: giorno_del_mese,
                amount: Money::from_cents(importo),
                payee: voce.to_string(),
                category_id: Some(categoria),
                recurrence: "monthly".into(),
                every: 1,
                anchor_day: giorno,
                remaining: None,
                auto: false,
                notice: 3,
                memo: memo.to_string(),
                splits: Vec::new(),
            };
            db.save_scheduled(&mut s)?;
        }
    }

    // --- soggetti e fatture --------------------------------------------
    let mut clienti: Vec<(String, i64)> = Vec::new();
    for (nome, partita_iva, fornitore) in [
        ("Studio Rossi", "01234567890", false),
        ("Alfa Costruzioni", "09876543210", false),
        ("Forniture Beta", "05566778899", true),
    ] {
        let mut p = Party::new(nome);
        p.vat_number = partita_iva.into();
        p.supplier = fornitore;
        db.save_party(&mut p)?;
        clienti.push((nome.to_string(), p.id));
    }

    // --- fatture: quelle del dataset, riga per riga ---------------------
    // Ogni fattura è un gruppo di movimenti che portano lo stesso numero
    // (`number`), ognuno con la sua IVA in `vat_cents`: la testata dice
    // scadenza, stato e tipo, la riga dice descrizione, quantità, prezzo e
    // aliquota. Il motore ricostruisce le fatture da questi movimenti, così il
    // numero che mostra è lo stesso che il `.mny` porta nelle operazioni.
    let mut fatture = 0;
    let mut righe_fattura = 0;
    let dati_json: serde_json::Value = serde_json::from_str(&json)?;
    let mut per_numero: std::collections::BTreeMap<String, Vec<&serde_json::Value>> =
        std::collections::BTreeMap::new();
    for operazione in dati_json["transactions"].as_array().into_iter().flatten() {
        if let Some(numero) = operazione["invoice_number"].as_str() {
            per_numero
                .entry(numero.to_string())
                .or_default()
                .push(operazione);
        }
    }
    for (numero, righe) in &per_numero {
        let testata = righe[0];
        let vendita = testata["invoice_kind"].as_str() == Some("sale");
        let cliente = testata["payee"]
            .as_str()
            .and_then(|nome| clienti.iter().find(|(n, _)| n == nome))
            .map(|(_, id)| *id);
        let giorno = testata["date"].as_str().unwrap_or("2023-01-01");
        let mut fattura = Invoice::new(
            if vendita {
                InvoiceKind::Sale
            } else {
                InvoiceKind::Purchase
            },
            cliente,
            data(giorno),
        );
        fattura.number = numero.clone();
        fattura.due_date = data(testata["invoice_due"].as_str().unwrap_or(giorno));
        fattura.paid = testata["invoice_paid"].as_bool().unwrap_or(false);
        for riga in righe {
            let linea = &riga["invoice_line"];
            fattura.lines.push(InvoiceLine::new(
                linea["description"].as_str().unwrap_or(""),
                linea["quantity"].as_f64().unwrap_or(0.0),
                Money::from_cents(linea["unit_price_cents"].as_i64().unwrap_or(0)),
                linea["vat_rate"].as_f64().unwrap_or(0.0),
            ));
            righe_fattura += 1;
        }
        db.save_invoice(&mut fattura)?;
        fatture += 1;
    }

    // --- movimenti di investimento -------------------------------------
    let movimenti = [
        (6, 1, "2023-03-15", InvestKind::Buy, 120.0, 1_300, 1_000),
        (6, 2, "2023-09-01", InvestKind::Buy, 400.0, 300, 1_500),
        (6, 3, "2024-02-20", InvestKind::Buy, 60.0, 2_700, 900),
        (6, 4, "2024-07-10", InvestKind::Buy, 25.0, 8_900, 2_000),
        (7, 5, "2023-11-05", InvestKind::Buy, 10.0, 9_800, 1_200),
        (7, 6, "2025-01-15", InvestKind::Buy, 5.0, 18_400, 1_500),
        (6, 1, "2025-06-20", InvestKind::Sell, 20.0, 1_500, 800),
        (6, 2, "2025-09-05", InvestKind::Sell, 100.0, 350, 700),
        // Frazionamento 2 a 1 di Eni: le quote raddoppiano, il costo di carico
        // resta quello dei lotti e non esce denaro dal conto.
        (6, 1, "2024-05-15", InvestKind::Split, 2.0, 0, 0),
    ];
    for (conto, titolo, giorno, kind, quote, prezzo, spese) in movimenti {
        let mut m = InvestmentTx {
            id: 0,
            account_id: conto,
            security_id: titolo,
            date: data(giorno),
            kind,
            shares: quote,
            price: Price(prezzo),
            fee: Money::from_cents(spese),
            amount: Money::from_cents((quote * prezzo as f64 * 10.0) as i64),
            memo: String::new(),
            tx_id: None,
        };
        db.save_investment_tx(&mut m)?;
    }

    // --- condizioni del prestito ---------------------------------------
    db.save_loan_terms(&LoanTerms {
        account_id: 5,
        principal: Money::from_cents(1_200_000),
        annual_rate: 4.5,
        months: 60,
        method: "francese".into(),
        start: data("2024-01-05"),
        extra_payment: Money::ZERO,
        other_expenses: Money::ZERO,
        paid: 24,
    })?;

    // --- QIF: il ponte verso l'originale -------------------------------
    let qif_dir = radice.join("dataset/qif");
    // Si riparte da una cartella vuota: i file di un'esecuzione precedente
    // (o di un dataset diverso) non devono restare lì a confondere l'import.
    let _ = std::fs::remove_dir_all(&qif_dir);
    std::fs::create_dir_all(&qif_dir)?;
    let conti = db.accounts()?;
    let mut esportati = 0;
    for conto in &conti {
        if matches!(
            conto.kind,
            microsoft_money_rust::model::AccountKind::Bank
                | microsoft_money_rust::model::AccountKind::Cash
                | microsoft_money_rust::model::AccountKind::CreditCard
        ) {
            let nome = format!("{}.qif", conto.id);
            let n = qif::export(&db, &qif_dir.join(nome), Some(conto.id))?;
            if n > 0 {
                esportati += n;
            }
        }
    }

    // --- verifica: i numeri si ricalcolano dal motore -------------------
    println!("archivio: {}", archivio.display());
    println!("conti: {}", conti.len());
    let mut totale_patrimonio = 0i64;
    for conto in &conti {
        let saldo = db.balance(conto.id)?;
        println!("  {:28} {:>12} EUR  ({})", conto.name, euro(saldo.0), conto.kind.as_str());
        if matches!(
            conto.kind,
            microsoft_money_rust::model::AccountKind::Bank
                | microsoft_money_rust::model::AccountKind::Cash
                | microsoft_money_rust::model::AccountKind::CreditCard
        ) {
            totale_patrimonio += saldo.0;
        }
    }
    let posizioni = db.holdings()?;
    let valore_titoli: i64 = posizioni
        .iter()
        .map(|p| p.cost_basis.0)
        .sum();
    println!("posizioni: {} (valore di carico {} EUR)", posizioni.len(), euro(valore_titoli));
    println!("patrimonio dei conti: {} EUR", euro(totale_patrimonio));
    println!("fatture: {} ({} righe)", fatture, righe_fattura);
    println!("scadenze: {}", db.scheduled()?.len());
    println!("QIF esportati: {esportati} operazioni in {}", qif_dir.display());
    Ok(())
}
