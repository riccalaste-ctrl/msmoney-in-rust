//! Adapter del dominio portafoglio.
//!
//! Il rendimento percentuale usa la funzione ROI tradotta; non duplica la
//! formula nel codice del prodotto.

pub use crate::translated::api::{calculate_roi, gain_percent};

/// Rendimento percentuale di una posizione espresso come `gain / costo`.
pub fn position_gain_percent(cost: f64, gain: f64) -> f64 {
    gain_percent(cost, gain)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn posizione_in_guadagno() {
        assert!((position_gain_percent(100.0, 10.0) - 10.0).abs() < 1e-12);
    }
}
