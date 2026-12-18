//! Prove sui limiti di sicurezza degli import.
//!
//! Un file ostile non deve poter bloccare l'app: ogni percorso rifiuta un
//! contenuto troppo grande, troppo lungo, troppo annidato o con troppi
//! elementi, e lo fa in tempi brevi. I test misurano anche il tempo: un
//! rifiuto che arriva dopo un minuto non è un rifiuto, è un blocco.

use cifra_import::{
    import_camt053, import_csv, import_csv_lenient, import_ofx_lenient, import_qif_lenient,
    read_csv, BankProfile, ImportError, MAX_IMPORT_BYTES, MAX_IMPORT_ROWS, MAX_XML_DEPTH,
    MAX_XML_ELEMENTS,
};
use cifra_money::Currency;
use std::time::{Duration, Instant};

/// Ogni caso patologico deve chiudersi entro questo tempo.
const BUDGET: Duration = Duration::from_secs(5);

fn within_budget<T>(case: &str, run: impl FnOnce() -> T) -> T {
    let started = Instant::now();
    let outcome = run();
    let elapsed = started.elapsed();
    assert!(
        elapsed < BUDGET,
        "{case}: il rifiuto ha impiegato {elapsed:?}, oltre il budget di {BUDGET:?}"
    );
    outcome
}

fn is_limit(error: &ImportError) -> bool {
    matches!(error, ImportError::Limit(_))
}

fn huge_text() -> String {
    // Un byte oltre il limite: il rifiuto deve arrivare prima di interpretare.
    "a".repeat(MAX_IMPORT_BYTES + 1)
}

fn many_rows_csv() -> String {
    let mut text = String::from("Data;Importo;Descrizione\n");
    for _ in 0..=MAX_IMPORT_ROWS {
        text.push_str("01/10/2025;-1,00;riga\n");
    }
    text
}

#[test]
fn un_file_oltre_il_limite_e_rifiutato_prima_di_essere_letto() {
    let text = huge_text();
    let profile = BankProfile::italian_default();

    let csv_error = within_budget("CSV enorme", || {
        read_csv(&text, &profile).unwrap_err()
    });
    assert!(is_limit(&csv_error), "{csv_error}");
    assert!(csv_error.to_string().contains("troppo grande"), "{csv_error}");

    let csv_import_error = within_budget("import CSV enorme", || {
        import_csv_lenient(&text, &profile, Currency::EUR, "conto").unwrap_err()
    });
    assert!(is_limit(&csv_import_error), "{csv_import_error}");

    let ofx_error = within_budget("OFX enorme", || {
        import_ofx_lenient(&text, Currency::EUR, "conto", false).unwrap_err()
    });
    assert!(is_limit(&ofx_error), "{ofx_error}");

    let qif_error = within_budget("QIF enorme", || {
        import_qif_lenient(&text, Currency::EUR, "conto", true, false).unwrap_err()
    });
    assert!(is_limit(&qif_error), "{qif_error}");

    let camt_error = within_budget("CAMT enorme", || {
        import_camt053(&text, Currency::EUR, "conto").unwrap_err()
    });
    assert!(is_limit(&camt_error), "{camt_error}");
}

#[test]
fn un_file_con_troppe_righe_e_rifiutato() {
    let text = many_rows_csv();
    let profile = BankProfile::italian_default();
    let error = within_budget("CSV con troppe righe", || {
        import_csv(&text, &profile, Currency::EUR, "conto").unwrap_err()
    });
    assert!(is_limit(&error), "{error}");
    assert!(error.to_string().contains("troppo lungo"), "{error}");
}

#[test]
fn un_xml_annidato_a_migliaia_di_livelli_e_rifiutato() {
    let mut text = String::new();
    for _ in 0..(MAX_XML_DEPTH * 100) {
        text.push_str("<a>");
    }
    text.push_str("<Ntry><Amt>1.00</Amt></Ntry>");
    let error = within_budget("XML annidato", || {
        import_camt053(&text, Currency::EUR, "conto").unwrap_err()
    });
    assert!(is_limit(&error), "{error}");
    assert!(error.to_string().contains("annidato"), "{error}");
}

#[test]
fn un_xml_con_troppi_elementi_e_rifiutato() {
    // Un elemento di apertura per ogni unità: si supera il tetto di elementi
    // senza superare il tetto di profondità.
    let mut text = String::from("<Document>");
    for _ in 0..=MAX_XML_ELEMENTS {
        text.push_str("<a></a>");
    }
    text.push_str("</Document>");
    let error = within_budget("XML con troppi elementi", || {
        import_camt053(&text, Currency::EUR, "conto").unwrap_err()
    });
    assert!(is_limit(&error), "{error}");
    assert!(error.to_string().contains("elementi"), "{error}");
}

#[test]
fn un_csv_patologico_non_si_blocca() {
    // Virgolette mai chiuse: il parser non deve entrare in un ciclo infinito e
    // deve comunque fermarsi al limite di dimensione.
    let mut text = String::from("Data;Importo;Descrizione\n\"");
    text.push_str(&"campo;".repeat(1_500_000));
    let profile = BankProfile::italian_default();
    let outcome = within_budget("CSV con virgolette aperte", || {
        import_csv_lenient(&text, &profile, Currency::EUR, "conto")
    })
    .expect("l'import tollerante non deve fallire: scarta la riga e continua");
    // Una citazione mai chiusa rende la riga illeggibile: l'import tollerante
    // la scarta con un motivo. Non deve produrre movimenti: se il parser si
    // bloccasse, il budget di tempo lo farebbe fallire prima di arrivare qui.
    assert!(
        outcome.transactions.is_empty(),
        "un CSV con virgolette aperte non deve produrre movimenti: {:?}",
        outcome.transactions
    );
    assert!(
        !outcome.rejected.is_empty(),
        "la riga illeggibile deve comparire tra gli scarti con un motivo"
    );
}

#[test]
fn i_file_normali_passano_ancora() {
    let profile = BankProfile::italian_default();
    let csv = "Data;Importo;Descrizione\n01/10/2025;-1.234,56;Spesa\n02/10/2025;2.000,00;Stipendio\n";
    let rows = import_csv(csv, &profile, Currency::EUR, "conto").unwrap();
    assert_eq!(rows.len(), 2);

    let ofx = "<OFX><STMTTRN><DTPOSTED>20251103<TRNAMT>-23.00<NAME>Cena</STMTTRN></OFX>";
    let outcome = import_ofx_lenient(ofx, Currency::EUR, "conto", false).unwrap();
    assert_eq!(outcome.transactions.len(), 1);

    let qif = "!Type:Bank\nD03/11/2026\nT-18,50\nPPanificio\n^ \n";
    let outcome = import_qif_lenient(qif, Currency::EUR, "conto", true, false).unwrap();
    assert_eq!(outcome.transactions.len(), 1);

    let camt = "<Document><BkToCstmrStmt><Stmt><Ntry><Amt>12.34</Amt>\
<CdtDbtInd>DBIT</CdtDbtInd><BookgDt><Dt>2025-10-01</Dt></BookgDt>\
<Ustrd>Spesa</Ustrd></Ntry></Stmt></BkToCstmrStmt></Document>";
    let rows = import_camt053(camt, Currency::EUR, "conto").unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].amount.minor(), -1234);
}
