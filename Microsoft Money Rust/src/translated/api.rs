//! Facade tipizzata delle traduzioni.
//!
//! Il prodotto chiama queste funzioni, non `fn_<addr>` e non `State`. Ogni
//! wrapper deve corrispondere a una funzione già accettata nella matrice e
//! conservare l'indirizzo originale nel modulo di provenienza.

pub use crate::translated::registry::{
    find_batch, BatchRecord, SemanticStatus, ACCEPTED_FUNCTIONS, BATCHES, TOTAL_BATCHES,
    TOTAL_FUNCTIONS, UNSUPPORTED_FUNCTIONS,
};

/// `inv7:6003f44d` — rendimento semplice `(finale - iniziale) / iniziale`.
///
/// L'originale restituisce zero quando il capitale iniziale è zero. Il wrapper
/// mantiene lo stesso caso limite e non introduce una divisione per zero.
pub fn calculate_roi(initial: f64, final_value: f64) -> f64 {
    crate::translated::inv7_corretto_0002::calculate_roi(initial, final_value)
}

// Wrapper tipizzati per le funzioni pure di `inv7` usate dai percorsi
// osservabili (date, mesi, valute). Ognuno conserva l'indirizzo originale
// nel proprio nome e viene provato dall'oracolo 32-bit in `tools/`.

/// `inv7:600bd92d` — normalizza un anno a quattro cifre.
pub fn make_four_digit_year(year: i32) -> i32 {
    crate::translated::inv7_1b79::fn_600bd92d(year)
}

/// `inv7:6006985a` — limita `value` fra `min` e `max`.
pub fn between(value: i32, min: i32, max: i32) -> i32 {
    crate::translated::inv7_1b79::fn_6006985a(value, min, max)
}

/// `inv7:600be231` — vero per spazio, tabulazione, LF e CR ASCII.
pub fn is_space(byte: i8) -> bool {
    crate::translated::inv7_1b79::fn_600be231(byte) != 0
}

/// `inv7:600be24c` — vero per le lettere ASCII.
pub fn is_alpha(byte: i8) -> bool {
    crate::translated::inv7_1b79::fn_600be24c(byte) != 0
}

/// `inv7:600bfb55` — converte una minuscola ASCII in maiuscola.
pub fn upper_ascii(byte: i8) -> i8 {
    crate::translated::inv7_1b79::fn_600bfb55(byte)
}

/// `inv7:6009877b` — valuta l'id valuta originale (0..44).
pub fn is_valid_currency_id(id: i32) -> bool {
    crate::translated::inv7_1b79::fn_6009877b(id) != 0
}

/// `inv7:600be267` — vero per le cifre ASCII `0`..`9`.
pub fn is_digit(byte: i8) -> bool {
    crate::translated::inv7::fn_600be267(byte) != 0
}

/// `inv7:600bdcad` — vero per gli anni bisestili.
pub fn is_leap_year(year: i32) -> bool {
    crate::translated::inv7_date::fn_600bdcad(year) != 0
}

/// `inv7:600bd0ac` — giorni del mese, con febbraio bisestile.
pub fn days_in_month_original(month: i32, year: i32) -> i32 {
    crate::translated::inv7_date::fn_600bd0ac(month, year)
}

/// `inv7:600bd7d9` — valida una terna anno/mese/giorno.
pub fn valid_date_params(year: i32, month: i32, day: i32) -> bool {
    crate::translated::inv7_date::fn_600bd7d9(year, month, day) != 0
}

/// `inv7:6006faed` — vero per i caratteri ammessi in una data.
pub fn is_valid_date_char(byte: i8) -> bool {
    crate::translated::inv7_1b80::fn_6006faed(byte) != 0
}

/// Maiuscolo ASCII di una stringa, senza toccare i caratteri non ASCII.
pub fn upper_ascii_str(text: &str) -> String {
    text.chars()
        .map(|ch| {
            if ch.is_ascii() {
                upper_ascii(ch as i8) as u8 as char
            } else {
                ch
            }
        })
        .collect()
}

/// Rendimento percentuale di una posizione, derivato dalla stessa funzione ROI.
pub fn gain_percent(cost: f64, gain: f64) -> f64 {
    calculate_roi(cost, cost + gain) * 100.0
}

/// Stato del batch, utile ai report e ai test di integrazione.
pub fn batch_status(id: &str) -> Option<&'static BatchRecord> {
    find_batch(id)
}

/// Esegue una funzione P-Code tramite il registry dinamico del prodotto.
///
/// Il loader usa le DLL in `pcode_waves/`; se il registry non è disponibile
/// (per esempio in un test isolato) usa le ondate statiche già compilate.
/// Non dichiara equivalenza semantica: è il layer transpilato/compilato.
pub fn pcode_run(address: u32, memory_bytes: usize) -> Result<(), String> {
    let mut memory = vec![0u8; memory_bytes];
    match crate::translated::pcode_dynamic::run_dynamic(address, &mut memory) {
        Ok(()) => Ok(()),
        Err(error) => {
            if crate::translated::pcode_dynamic::has_dynamic(address) {
                Err(error.to_string())
            } else if let Some(symbol) = crate::translated::pcode_lookup::lookup(address as u64) {
                let mut state = crate::translated::pcode_runtime::State::new(
                    crate::translated::pcode_runtime::CONST_SPACE,
                    memory_bytes,
                );
                symbol(&mut state).map_err(|error| format!("{error:?}"))
            } else {
                Err(format!("indirizzo P-Code non servito: {address:08x}"))
            }
        }
    }
}

/// Esegue un indirizzo con errore tipizzato, senza fallback statico.
pub fn pcode_run_typed(
    address: u32,
    memory_bytes: usize,
) -> Result<(), crate::translated::pcode_dynamic::PcodeRunError> {
    let mut memory = vec![0u8; memory_bytes];
    crate::translated::pcode_dynamic::run_dynamic(address, &mut memory)
}

/// Vero se l'indirizzo è servito dal registry dinamico o dalle ondate statiche.
pub fn pcode_has_address(address: u32) -> bool {
    crate::translated::pcode_dynamic::has_dynamic(address)
        || crate::translated::pcode_lookup::lookup(address as u64).is_some()
}

/// Carica tutte le DLL P-Code e restituisce il conteggio delle librerie.
pub fn pcode_load_waves() -> Result<crate::translated::pcode_dynamic::LoadReport, String> {
    crate::translated::pcode_dynamic::load_waves()
}

/// Numero di indirizzi serviti dal registry dinamico.
pub fn pcode_served_count() -> Result<usize, String> {
    crate::translated::pcode_dynamic::served_count()
}

/// Confronta il registry con il catalogo; restituisce (attesi, serviti, mancanti).
pub fn pcode_coverage(
    catalog: &std::path::Path,
) -> Result<(usize, usize, Vec<u32>), String> {
    crate::translated::pcode_dynamic::coverage(catalog)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roi_e_percentuale() {
        assert!((calculate_roi(100.0, 110.0) - 0.1).abs() < 1e-12);
        assert!((gain_percent(100.0, 10.0) - 10.0).abs() < 1e-12);
        assert_eq!(calculate_roi(0.0, 10.0), 0.0);
    }

    #[test]
    fn normalizza_anno_come_l_originale() {
        assert_eq!(make_four_digit_year(31), 1931);
        assert_eq!(make_four_digit_year(99), 1999);
        assert_eq!(make_four_digit_year(30), 2030);
        assert_eq!(make_four_digit_year(2026), 2026);
    }

    #[test]
    fn limita_e_classifica_come_l_originale() {
        assert_eq!(between(13, 1, 12), 12);
        assert_eq!(between(0, 1, 12), 1);
        assert!(is_space(9) && is_space(32) && !is_space(65));
        assert!(is_alpha(b'a' as i8) && !is_alpha(b'0' as i8));
        assert_eq!(upper_ascii(b'a' as i8), b'A' as i8);
        assert!(is_valid_currency_id(44) && !is_valid_currency_id(45));
    }

    #[test]
    fn date_e_mesi_come_l_originale() {
        assert!(is_leap_year(2000) && !is_leap_year(1900) && is_leap_year(2024));
        assert_eq!(days_in_month_original(2, 2024), 29);
        assert_eq!(days_in_month_original(2, 2023), 28);
        assert_eq!(days_in_month_original(4, 2023), 30);
        assert!(valid_date_params(2024, 2, 29));
        assert!(!valid_date_params(2023, 2, 29));
        assert!(!valid_date_params(1899, 12, 31));
        assert!(is_digit(b'7' as i8) && !is_digit(b'a' as i8));
        assert!(is_valid_date_char(b'/' as i8) && !is_valid_date_char(b'x' as i8));
    }

    #[test]
    fn pcode_onde_integrate_nel_crate() {
        assert!(pcode_has_address(0x27119b26));
        assert!(pcode_has_address(0x0254d022));
        assert!(pcode_has_address(0x2993b738));
        assert!(pcode_has_address(0x29929b6c));
        assert!(pcode_has_address(0x299398d0));
        assert!(!pcode_has_address(0x00000000));
        assert!(pcode_run(0x27119b26, 1 << 20).is_ok());
        assert!(pcode_run(0x00000000, 1 << 20).is_err());
    }

    #[test]
    fn registro_visibile_dal_facade() {
        assert_eq!(TOTAL_BATCHES, 314);
        assert_eq!(TOTAL_FUNCTIONS, 130_629);
        assert!(ACCEPTED_FUNCTIONS >= 2_258);
        assert_eq!(UNSUPPORTED_FUNCTIONS, 78);
        let batch = batch_status("batch_inv7_0002.raw.jsonl").expect("batch presente");
        assert_eq!(batch.functions, 500);
        assert!(batch.accepted >= 54);
    }
}
