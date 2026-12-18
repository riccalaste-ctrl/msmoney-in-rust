//! Fuzz deterministico e bounded dei parser di import.
//!
//! Non usa `cargo-fuzz`: il workspace non richiede nightly e i parser devono
//! restare senza panico anche nel normale `cargo test`. Il corpus di partenza
//! copre i quattro formati; ogni caso applica mutazioni pseudo-casuali con un
//! seed fisso, così un fallimento è riproducibile.

use cifra_import::{
    detect_format, import_camt053, import_csv, import_csv_lenient, import_ofx, import_ofx_lenient,
    import_qif, import_qif_lenient, parse_csv, read_csv, validate_profile, BankProfile, ColumnMap,
};
use cifra_money::Currency;
use std::panic::{catch_unwind, AssertUnwindSafe};

const ITERATIONS: usize = 5_000;
const SEED: u64 = 0xC1F4_1A09_2D05_2026;

const SEEDS: &[&str] = &[
    "Data;Importo;Descrizione;Beneficiario\n\
     01/10/2025;-1.234,56;Spesa supermercato;Esselunga\n\
     02/10/2025;2.000,00;Stipendio ottobre;ACME SpA\n",
    "\"Data\",\"Importo\",\"Descrizione\"\r\n\"2025-10-01\",\"-10.50\",\"Caffè\"\r\n",
    "<OFX><STMTTRN><DTPOSTED>20261103<TRNAMT>-23.00<NAME>Cena</STMTTRN>\
     <STMTTRN><DTPOSTED>20261105<NAME>Senza importo</STMTTRN></OFX>",
    "!Type:Bank\nD03/11/2026\nT-18,50\nPPanificio\nMPane\n^\n\
     D05/11/2026\nT\nPSenza importo\n^\n",
    "<Document><BkToCstmrStmt><Stmt><Ntry><Amt>12.50</Amt>\
     <CdtDbtInd>CRDT</CdtDbtInd><BookgDt><Dt>2026-11-03</Dt></BookgDt>\
     <Ustrd>Prova</Ustrd></Ntry></Stmt></BkToCstmrStmt></Document>",
    "",
];

const ALPHABET: &[char] = &[
    ';', ',', '\t', '|', '"', '<', '>', '\n', '\r', '^', '!', ':', '/', '.', '-', '+', ' ', '\'',
    '0', '1', '2', '9', 'a', 'b', 'C', 'D', 'M', 'P', 'T', 'Z', 'X', 'è', 'é', '€',
];

fn next(state: &mut u64) -> u64 {
    // xorshift64*: deterministico, senza dipendenze e adatto a un test.
    let mut value = *state;
    value ^= value << 13;
    value ^= value >> 7;
    value ^= value << 17;
    *state = value;
    value
}

fn mutated(seed: &str, state: &mut u64) -> String {
    let mut chars: Vec<char> = seed.chars().collect();
    let operations = 1 + (next(state) % 16) as usize;
    for _ in 0..operations {
        let position = if chars.is_empty() {
            0
        } else {
            (next(state) as usize) % chars.len()
        };
        match next(state) % 6 {
            0 => {
                let inserted = ALPHABET[(next(state) as usize) % ALPHABET.len()];
                chars.insert(position, inserted);
            }
            1 if !chars.is_empty() => {
                chars.remove(position);
            }
            2 if !chars.is_empty() => {
                let replacement = ALPHABET[(next(state) as usize) % ALPHABET.len()];
                chars[position] = replacement;
            }
            3 if !chars.is_empty() => {
                chars.truncate(position);
            }
            4 if !chars.is_empty() => {
                let end = (position + 1 + (next(state) as usize) % 8).min(chars.len());
                let tail: Vec<char> = chars[position..end].to_vec();
                chars.splice(position..position, tail);
            }
            _ => {
                let inserted = ALPHABET[(next(state) as usize) % ALPHABET.len()];
                chars.insert(position, inserted);
            }
        }
    }
    chars.into_iter().collect()
}

fn fuzz_profile(state: &mut u64) -> BankProfile {
    let column = |state: &mut u64| (next(state) % 6) as usize;
    let date = column(state);
    let description = column(state);
    let amount = if next(state).is_multiple_of(3) {
        None
    } else {
        Some(column(state))
    };
    let debit = if next(state).is_multiple_of(4) {
        Some(column(state))
    } else {
        None
    };
    let credit = if next(state).is_multiple_of(4) {
        Some(column(state))
    } else {
        None
    };
    let payee = if next(state).is_multiple_of(2) {
        Some(column(state))
    } else {
        None
    };
    let delimiter = [';', ',', '\t', '|'][(next(state) as usize) % 4];
    let date_format = [
        "%d/%m/%Y",
        "%Y-%m-%d",
        "%d.%m.%Y",
        "%d/%m/%y",
        "non-un-formato",
    ][(next(state) as usize) % 5]
        .to_string();
    BankProfile {
        name: "fuzz".into(),
        delimiter,
        date_format,
        decimal_comma: next(state).is_multiple_of(2),
        columns: ColumnMap {
            date,
            amount,
            debit,
            credit,
            description,
            payee,
        },
        invert_sign: next(state).is_multiple_of(2),
        skip_rows: (next(state) % 4) as usize,
        has_header: next(state).is_multiple_of(2),
    }
}

#[test]
fn import_parsers_never_panic_on_deterministic_fuzz() {
    let mut state = SEED;
    for case in 0..ITERATIONS {
        let seed = SEEDS[case % SEEDS.len()];
        let input = mutated(seed, &mut state);
        let result = catch_unwind(AssertUnwindSafe(|| {
            for delimiter in [';', ',', '\t', '|'] {
                let _ = parse_csv(&input, delimiter);
            }
            let _ = detect_format("fuzz.csv", &input);
            let _ = detect_format("fuzz.qif", &input);
            let _ = detect_format("fuzz.ofx", &input);
            let _ = detect_format("fuzz.xml", &input);

            let profile = fuzz_profile(&mut state);
            if let Ok(document) = read_csv(&input, &profile) {
                let _ = validate_profile(&profile, document.width);
            }
            let _ = import_csv(&input, &profile, Currency::EUR, "conto-fuzz");
            let _ = import_csv_lenient(&input, &profile, Currency::EUR, "conto-fuzz");

            let day_first = next(&mut state).is_multiple_of(2);
            let invert_sign = next(&mut state).is_multiple_of(2);
            let _ = import_ofx(&input, Currency::EUR, "conto-fuzz");
            let _ = import_ofx_lenient(&input, Currency::EUR, "conto-fuzz", invert_sign);
            let _ = import_qif(&input, Currency::EUR, "conto-fuzz", day_first);
            let _ = import_qif_lenient(&input, Currency::EUR, "conto-fuzz", day_first, invert_sign);
            let _ = import_camt053(&input, Currency::EUR, "conto-fuzz");
        }));
        assert!(
            result.is_ok(),
            "panic del parser al caso {case} (seed {SEED:#x}); input: {input:?}"
        );
    }
}
