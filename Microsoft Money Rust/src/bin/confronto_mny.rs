//! confronto_mny — la prova «stessi numeri».
//!
//! Legge lo stesso archivio due volte:
//!
//! 1. **motore**: il database del nostro dataset (`dataset/archivio_completo.db`);
//! 2. **parser**: lo stesso contenuto riletto da un `.mny` con [`mny::import_mny`],
//!    cioè con il lettore del formato Microsoft Money.
//!
//! Affianca i valori dei gruppi che il database espone (conti, patrimonio,
//! transazioni, titoli e posizioni, budget per categoria, fatture e righe,
//! scadenze, prestito) e conta gli scostamenti. Con `--gruppi` si sceglie su
//! quali gruppi si basa il codice d'uscita: `1` se uno di quelli non coincide.
//!
//! Uso:
//!   cargo run --bin confronto_mny -- --motore dataset/archivio_completo.db \
//!       --mny dataset/mny/archivio_completo.mny [--gruppi conti,patrimonio,transazioni]
//!       [--dettaglio]

use std::collections::{BTreeMap, HashMap};

use anyhow::Result;
use microsoft_money_rust::model::{AccountKind, TxFilter};
use microsoft_money_rust::money::Money;
use microsoft_money_rust::mny;
use microsoft_money_rust::storage::Db;

/// Un valore confrontato: etichetta, numero del motore, numero riletto dal `.mny`.
struct Riga {
    gruppo: &'static str,
    voce: String,
    motore: String,
    parser: String,
    uguale: bool,
}

impl Riga {
    fn soldi(gruppo: &'static str, voce: impl Into<String>, motore: Money, parser: Money) -> Self {
        Riga {
            gruppo,
            voce: voce.into(),
            motore: euro(motore),
            parser: euro(parser),
            uguale: motore == parser,
        }
    }

    fn testo(gruppo: &'static str, voce: impl Into<String>, motore: String, parser: String) -> Self {
        Riga {
            gruppo,
            voce: voce.into(),
            uguale: motore == parser,
            motore,
            parser,
        }
    }
}

fn euro(valore: Money) -> String {
    let segno = if valore.cents() < 0 { "-" } else { "" };
    let centesimi = valore.cents().abs();
    format!("{segno}{}.{:02}", centesimi / 100, centesimi % 100)
}

fn quote(valore: f64) -> String {
    format!("{valore:.4}")
}

/// I conti per nome, con saldo: è la chiave che sopravvive all'import.
fn saldi(db: &Db) -> Result<BTreeMap<String, (AccountKind, Money)>> {
    let mut mappa = BTreeMap::new();
    for conto in db.accounts()? {
        let saldo = db.balance(conto.id)?;
        mappa.insert(conto.name.clone(), (conto.kind, saldo));
    }
    Ok(mappa)
}

/// Posizioni per simbolo: quantità e costo di carico.
fn posizioni(db: &Db) -> Result<BTreeMap<String, (f64, Money)>> {
    let mut mappa = BTreeMap::new();
    for vista in db.holding_views()? {
        let voce = mappa
            .entry(vista.symbol.clone())
            .or_insert((0.0, Money::ZERO));
        voce.0 += vista.holding.shares;
        voce.1 += vista.holding.cost_basis;
    }
    Ok(mappa)
}

/// Le operazioni come multinsieme: conto, data, importo, beneficiario, categoria.
///
/// Il multinsieme (e non un elenco ordinato) è la forma giusta perché due
/// operazioni identiche nello stesso giorno sono legittime e vanno contate due
/// volte, mentre l'ordine delle righe non significa nulla.
fn operazioni(db: &Db) -> Result<HashMap<String, i32>> {
    let mut mappa: HashMap<String, i32> = HashMap::new();
    for vista in db.transactions(&TxFilter::default())? {
        // I movimenti di borsa (riga con `hsec`) non sono operazioni di cassa:
        // il motore li tiene in `investment_tx` e li confronta il gruppo
        // «investimenti». Tenerli qui mescolerebbe due registri diversi.
        if vista.tx.security_id.is_some() {
            continue;
        }
        let chiave = format!(
            "{}|{}|{}|{}|{}",
            vista.account_name,
            vista.tx.date.format("%Y-%m-%d"),
            vista.tx.amount.cents(),
            vista.tx.payee,
            vista.category_name
        );
        *mappa.entry(chiave).or_insert(0) += 1;
    }
    Ok(mappa)
}

/// Movimenti di borsa: conto, data, titolo e importo, come multinsieme
/// (il motore li tiene in `investment_tx`, Money nello stesso `htrn`).
fn movimenti_investimento(db: &Db) -> Result<BTreeMap<String, (i32, Money)>> {
    let conti: HashMap<i64, String> = db
        .accounts()?
        .into_iter()
        .map(|conto| (conto.id, conto.name))
        .collect();
    let titoli: HashMap<i64, String> = db
        .securities()?
        .into_iter()
        .map(|titolo| (titolo.id, titolo.symbol))
        .collect();
    let mut mappa: BTreeMap<String, (i32, Money)> = BTreeMap::new();
    for movimento in db.investment_transactions(None)? {
        let chiave = format!(
            "{}|{}|{}|{}",
            conti.get(&movimento.account_id).cloned().unwrap_or_default(),
            movimento.date.format("%Y-%m-%d"),
            titoli.get(&movimento.security_id).cloned().unwrap_or_default(),
            movimento.amount.cents()
        );
        let voce = mappa.entry(chiave).or_insert((0, Money::ZERO));
        voce.0 += 1;
        voce.1 += movimento.amount;
    }
    Ok(mappa)
}

/// I mesi che compaiono nel budget del motore, così il confronto non ne inventa.
fn mesi_con_budget(db: &Db) -> Result<Vec<String>> {
    let mut mesi = Vec::new();
    for anno in 2020..=2027 {
        for mese in 1..=12 {
            let chiave = format!("{anno}-{mese:02}");
            let mut trovato = false;
            for categoria in db.categories()? {
                if !db.budget_amount(categoria.id, &chiave)?.is_zero() {
                    trovato = true;
                    break;
                }
            }
            if trovato {
                mesi.push(chiave);
            }
        }
    }
    Ok(mesi)
}

fn main() -> Result<()> {
    let mut motore_path = String::from("dataset/archivio_completo.db");
    let mut mny_path = String::from("dataset/mny/archivio_completo.mny");
    let mut ambito: Vec<String> = vec![
        "conti".into(),
        "patrimonio".into(),
        "transazioni".into(),
    ];
    let mut dettaglio = false;
    let args: Vec<String> = std::env::args().collect();
    let mut indice = 1;
    while indice < args.len() {
        match args[indice].as_str() {
            "--motore" if indice + 1 < args.len() => {
                motore_path = args[indice + 1].clone();
                indice += 2;
            }
            "--mny" if indice + 1 < args.len() => {
                mny_path = args[indice + 1].clone();
                indice += 2;
            }
            "--gruppi" if indice + 1 < args.len() => {
                ambito = args[indice + 1]
                    .split(',')
                    .map(|voce| voce.trim().to_string())
                    .filter(|voce| !voce.is_empty())
                    .collect();
                indice += 2;
            }
            "--dettaglio" => {
                dettaglio = true;
                indice += 1;
            }
            altro => {
                eprintln!("argomento sconosciuto: {altro}");
                std::process::exit(2);
            }
        }
    }

    println!("motore : {motore_path}");
    println!("parser : {mny_path}");
    println!("ambito : {}", ambito.join(", "));

    let motore = Db::open(&motore_path)?;
    let mut parser = Db::memory(false)?;
    parser.clear_data()?;
    let rapporto = mny::import_mny(&mut parser, &mny_path)?;
    println!(
        "import : {} conti, {} categorie, {} operazioni, {} titoli, {} posizioni, \
         {} budget, {} fatture ({} righe), {} scadenze, {} prestiti",
        rapporto.accounts,
        rapporto.categories,
        rapporto.transactions,
        rapporto.securities,
        rapporto.holdings,
        rapporto.budgets,
        rapporto.invoices,
        rapporto.invoice_lines,
        rapporto.scheduled,
        rapporto.loans
    );

    let mut righe: Vec<Riga> = Vec::new();

    // ---------------------------------------------------------------- conti
    let conti_motore = saldi(&motore)?;
    let conti_parser = saldi(&parser)?;
    let mut nomi: Vec<&String> = conti_motore.keys().chain(conti_parser.keys()).collect();
    nomi.sort();
    nomi.dedup();
    for nome in &nomi {
        let (_, a) = conti_motore
            .get(*nome)
            .cloned()
            .unwrap_or((AccountKind::Bank, Money::ZERO));
        let (_, b) = conti_parser
            .get(*nome)
            .cloned()
            .unwrap_or((AccountKind::Bank, Money::ZERO));
        if !conti_motore.contains_key(*nome) || !conti_parser.contains_key(*nome) {
            righe.push(Riga::testo(
                "conti",
                format!("{nome} (presente solo da una parte)"),
                if conti_motore.contains_key(*nome) { "sì" } else { "no" }.into(),
                if conti_parser.contains_key(*nome) { "sì" } else { "no" }.into(),
            ));
        }
        righe.push(Riga::soldi("conti", (*nome).clone(), a, b));
    }
    let patrimonio_motore: Money = conti_motore.values().map(|(_, m)| *m).sum();
    let patrimonio_parser: Money = conti_parser.values().map(|(_, m)| *m).sum();
    righe.push(Riga::soldi(
        "patrimonio",
        "PATRIMONIO CONTI",
        patrimonio_motore,
        patrimonio_parser,
    ));

    // --------------------------------------------------------- transazioni
    let op_motore = operazioni(&motore)?;
    let op_parser = operazioni(&parser)?;
    let totale_motore: i32 = op_motore.values().sum();
    let totale_parser: i32 = op_parser.values().sum();
    let mut chiavi: Vec<&String> = op_motore.keys().chain(op_parser.keys()).collect();
    chiavi.sort();
    chiavi.dedup();
    let (mut abbinate, mut mancanti, mut eccedenti) = (0i32, 0i32, 0i32);
    let mut esempio_mancanti: Vec<&String> = Vec::new();
    let mut esempio_eccedenti: Vec<&String> = Vec::new();
    for chiave in chiavi {
        let a = *op_motore.get(chiave).unwrap_or(&0);
        let b = *op_parser.get(chiave).unwrap_or(&0);
        abbinate += a.min(b);
        if a > b {
            mancanti += a - b;
            if esempio_mancanti.len() < 8 {
                esempio_mancanti.push(chiave);
            }
        } else if b > a {
            eccedenti += b - a;
            if esempio_eccedenti.len() < 8 {
                esempio_eccedenti.push(chiave);
            }
        }
    }
    righe.push(Riga::testo(
        "transazioni",
        "numero operazioni",
        totale_motore.to_string(),
        totale_parser.to_string(),
    ));
    let mut riga_abbinate = Riga::testo(
        "transazioni",
        "abbinate (data, importo, beneficiario, categoria)",
        abbinate.to_string(),
        abbinate.to_string(),
    );
    riga_abbinate.uguale = abbinate == totale_motore;
    righe.push(riga_abbinate);
    let mut riga_mancanti = Riga::testo(
        "transazioni",
        "mancanti nel .mny",
        mancanti.to_string(),
        mancanti.to_string(),
    );
    riga_mancanti.uguale = mancanti == 0;
    righe.push(riga_mancanti);
    let mut riga_ecc = Riga::testo(
        "transazioni",
        "eccedenti nel .mny (non nel motore)",
        eccedenti.to_string(),
        eccedenti.to_string(),
    );
    riga_ecc.uguale = eccedenti == 0;
    righe.push(riga_ecc);
    if dettaglio {
        println!();
        println!("--- operazioni nel .mny (prime 40) ---");
        for vista in parser.transactions(&TxFilter::default())?.iter().take(40) {
            println!(
                "{} | {:>10} | {:<24} | {} | {}",
                vista.tx.date,
                euro(vista.tx.amount),
                vista.tx.payee.chars().take(24).collect::<String>(),
                vista.category_name,
                vista.account_name
            );
        }
        println!("--- operazioni mancanti (prime 10) ---");
        for chiave in esempio_mancanti.iter().take(10) {
            println!("{chiave}");
        }
        println!("--- operazioni eccedenti (prime 10) ---");
        for chiave in esempio_eccedenti.iter().take(10) {
            println!("{chiave}");
        }
    }

    // ------------------------------------------------- titoli e posizioni
    let titoli_motore: Vec<String> = motore
        .securities()?
        .iter()
        .map(|titolo| titolo.symbol.clone())
        .collect();
    let titoli_parser: Vec<String> = parser
        .securities()?
        .iter()
        .map(|titolo| titolo.symbol.clone())
        .collect();
    righe.push(Riga::testo(
        "titoli",
        "numero titoli",
        titoli_motore.len().to_string(),
        titoli_parser.len().to_string(),
    ));

    let pos_motore = posizioni(&motore)?;
    let pos_parser = posizioni(&parser)?;
    let mut simboli: Vec<&String> = pos_motore.keys().chain(pos_parser.keys()).collect();
    simboli.sort();
    simboli.dedup();
    for simbolo in &simboli {
        let (quote_a, costo_a) = pos_motore
            .get(*simbolo)
            .cloned()
            .unwrap_or((0.0, Money::ZERO));
        let (quote_b, costo_b) = pos_parser
            .get(*simbolo)
            .cloned()
            .unwrap_or((0.0, Money::ZERO));
        righe.push(Riga::testo(
            "posizioni",
            format!("{simbolo} quantità"),
            quote(quote_a),
            quote(quote_b),
        ));
        righe.push(Riga::soldi(
            "posizioni",
            format!("{simbolo} carico"),
            costo_a,
            costo_b,
        ));
    }

    // ------------------------------------------------------ investimenti
    let mov_motore = movimenti_investimento(&motore)?;
    let mov_parser = movimenti_investimento(&parser)?;
    let totale_mov: i32 = mov_motore.values().map(|(n, _)| *n).sum();
    let totale_mov_parser: i32 = mov_parser.values().map(|(n, _)| *n).sum();
    let importo_mov: Money = mov_motore.values().map(|(_, m)| *m).sum();
    let importo_mov_parser: Money = mov_parser.values().map(|(_, m)| *m).sum();
    righe.push(Riga::testo(
        "investimenti",
        "numero movimenti",
        totale_mov.to_string(),
        totale_mov_parser.to_string(),
    ));
    righe.push(Riga::soldi(
        "investimenti",
        "totale movimenti",
        importo_mov,
        importo_mov_parser,
    ));
    let mut chiavi_mov: Vec<&String> = mov_motore.keys().chain(mov_parser.keys()).collect();
    chiavi_mov.sort();
    chiavi_mov.dedup();
    for chiave in &chiavi_mov {
        let a = mov_motore.get(*chiave).map(|(n, _)| *n).unwrap_or(0);
        let b = mov_parser.get(*chiave).map(|(n, _)| *n).unwrap_or(0);
        righe.push(Riga::testo("investimenti", (*chiave).clone(), a.to_string(), b.to_string()));
    }

    // -------------------------------------------------------------- budget
    let mesi = mesi_con_budget(&motore)?;
    let categorie = motore.categories()?;
    // Il `.mny` porta gli id che Money ha gia' per le categorie che esistono nel
    // suo template: l'id del motore non vale piu' come chiave comune, il nome si.
    let id_parser: HashMap<String, i64> = parser
        .categories()?
        .into_iter()
        .map(|c| (c.name.clone(), c.id))
        .collect();
    let mut budget_motore = Money::ZERO;
    let mut budget_parser = Money::ZERO;
    for mese in &mesi {
        for categoria in &categorie {
            let a = motore.budget_amount(categoria.id, mese)?;
            let b = match id_parser.get(&categoria.name) {
                Some(id) => parser.budget_amount(*id, mese)?,
                None => Money::ZERO,
            };
            if a.is_zero() && b.is_zero() {
                continue;
            }
            budget_motore += a;
            budget_parser += b;
            righe.push(Riga::soldi(
                "budget",
                format!("{} {mese}", categoria.name),
                a,
                b,
            ));
        }
    }
    righe.push(Riga::soldi("budget", "TOTALE BUDGET", budget_motore, budget_parser));

    // ------------------------------------------------------------- fatture
    let fatture_motore = motore.invoices()?;
    let fatture_parser = parser.invoices()?;
    righe.push(Riga::testo(
        "fatture",
        "numero fatture",
        fatture_motore.len().to_string(),
        fatture_parser.len().to_string(),
    ));
    let totali = |elenco: &[microsoft_money_rust::model::Invoice]| -> (usize, Money, Money, Money) {
        let mut linee = 0;
        let (mut imponibile, mut iva) = (Money::ZERO, Money::ZERO);
        for fattura in elenco {
            linee += fattura.lines.len();
            for riga in &fattura.lines {
                imponibile += riga.taxable();
                iva += riga.vat();
            }
        }
        (linee, imponibile, iva, imponibile + iva)
    };
    let (linee_a, imponibile_a, iva_a, totale_a) = totali(&fatture_motore);
    let (linee_b, imponibile_b, iva_b, totale_b) = totali(&fatture_parser);
    righe.push(Riga::testo(
        "fatture",
        "righe fattura",
        linee_a.to_string(),
        linee_b.to_string(),
    ));
    righe.push(Riga::soldi("fatture", "imponibile", imponibile_a, imponibile_b));
    righe.push(Riga::soldi("fatture", "IVA", iva_a, iva_b));
    righe.push(Riga::soldi("fatture", "totale", totale_a, totale_b));
    // Anche l'incasso è un fatto del file: la fattura pagata ha una riga
    // `hpmt` con la sua data e il suo importo, letta dal parser come stato.
    let pagate = |elenco: &[microsoft_money_rust::model::Invoice]| -> (usize, Money) {
        let mut quante = 0;
        let mut somma = Money::ZERO;
        for fattura in elenco {
            if fattura.paid {
                quante += 1;
                for riga in &fattura.lines {
                    somma += riga.taxable() + riga.vat();
                }
            }
        }
        (quante, somma)
    };
    let (pagate_a, importo_a) = pagate(&fatture_motore);
    let (pagate_b, importo_b) = pagate(&fatture_parser);
    righe.push(Riga::testo(
        "fatture",
        "fatture pagate",
        pagate_a.to_string(),
        pagate_b.to_string(),
    ));
    righe.push(Riga::soldi("fatture", "importo pagato", importo_a, importo_b));

    // ------------------------------------------------------------ scadenze
    let scadenze_motore = motore.scheduled()?;
    let scadenze_parser = parser.scheduled()?;
    righe.push(Riga::testo(
        "scadenze",
        "numero scadenze",
        scadenze_motore.len().to_string(),
        scadenze_parser.len().to_string(),
    ));
    righe.push(Riga::soldi(
        "scadenze",
        "importo totale",
        scadenze_motore.iter().map(|s| s.amount).sum(),
        scadenze_parser.iter().map(|s| s.amount).sum(),
    ));

    // ------------------------------------------------------------- prestito
    for conto in motore.accounts()? {
        if conto.kind != AccountKind::Loan {
            continue;
        }
        let a = motore.loan_terms(conto.id)?;
        let b = parser
            .accounts()?
            .into_iter()
            .find(|altro| altro.name == conto.name)
            .map(|altro| parser.loan_terms(altro.id))
            .transpose()?
            .flatten();
        match (a, b) {
            (Some(a), Some(b)) => {
                righe.push(Riga::soldi(
                    "prestito",
                    format!("{} capitale", conto.name),
                    a.principal,
                    b.principal,
                ));
                righe.push(Riga::testo(
                    "prestito",
                    format!("{} tasso", conto.name),
                    format!("{:.4}", a.annual_rate),
                    format!("{:.4}", b.annual_rate),
                ));
                righe.push(Riga::testo(
                    "prestito",
                    format!("{} rate", conto.name),
                    a.months.to_string(),
                    b.months.to_string(),
                ));
                righe.push(Riga::testo(
                    "prestito",
                    format!("{} metodo", conto.name),
                    a.method.clone(),
                    b.method.clone(),
                ));
            }
            (a, b) => righe.push(Riga::testo(
                "prestito",
                format!("{} condizioni", conto.name),
                if a.is_some() { "presenti" } else { "assenti" }.into(),
                if b.is_some() { "presenti" } else { "assenti" }.into(),
            )),
        }
    }

    // --------------------------------------------------------------- esito
    println!();
    println!(
        "{:<12} {:<46} {:>14} {:>14}  esito",
        "gruppo", "voce", "motore", "da .mny"
    );
    println!("{}", "-".repeat(92));
    let mut scostamenti_ambito = 0;
    let mut scostamenti_totali = 0;
    for riga in &righe {
        if !riga.uguale {
            scostamenti_totali += 1;
            if ambito.iter().any(|gruppo| gruppo == riga.gruppo) {
                scostamenti_ambito += 1;
            }
        }
        println!(
            "{:<12} {:<46} {:>14} {:>14}  {}",
            riga.gruppo,
            riga.voce,
            riga.motore,
            riga.parser,
            if riga.uguale { "ok" } else { "SCOSTAMENTO" }
        );
    }
    println!("{}", "-".repeat(92));
    println!(
        "confronti: {} · scostamenti totali: {scostamenti_totali} · \
         scostamenti nell'ambito ({}): {scostamenti_ambito}",
        righe.len(),
        ambito.join(",")
    );
    if scostamenti_ambito > 0 {
        std::process::exit(1);
    }
    Ok(())
}
