//! Adapter del dominio pianificazione.
//!
//! Le funzioni di calcolo saranno aggiunte qui man mano che i batch `pfplan`,
//! `pfcplan`, `mplplan` e `mpplan` vengono ricostruiti. Il catalogo espone
//! intanto i batch reali, senza inventare API di calcolo.

use crate::translated::registry::{BatchRecord, BATCHES};

/// Batch che appartengono ai moduli di pianificazione.
pub fn batches() -> impl Iterator<Item = &'static BatchRecord> {
    BATCHES.iter().filter(|batch| {
        matches!(batch.module, "pfplan" | "pfcplan" | "mplplan" | "mpplan")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogo_pianificazione_non_vuoto() {
        assert!(batches().next().is_some());
    }
}
