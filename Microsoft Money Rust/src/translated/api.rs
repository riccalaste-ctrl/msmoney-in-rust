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

/// Rendimento percentuale di una posizione, derivato dalla stessa funzione ROI.
pub fn gain_percent(cost: f64, gain: f64) -> f64 {
    calculate_roi(cost, cost + gain) * 100.0
}

/// Stato del batch, utile ai report e ai test di integrazione.
pub fn batch_status(id: &str) -> Option<&'static BatchRecord> {
    find_batch(id)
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
