//! Interruttore unico della rete (ADR 0016).
//!
//! **La rete è spenta per default.** Nessuna funzione di questo crate apre un
//! socket se prima non esiste una [`NetworkWindow`]. La finestra si apre solo
//! con un atto esplicito dell'utente: l'API la tiene aperta per la sola durata
//! del comando che l'utente ha chiesto.
//!
//! Il controllo sta qui, non nei chiamanti: ogni funzione di rete passa da
//! [`get`], e senza finestra riceve `MarketError::ConsentRequired` senza toccare
//! il sistema operativo. Così un percorso nuovo non può dimenticare il consenso.

use std::sync::atomic::{AtomicUsize, Ordering};

use crate::MarketError;

/// Finestre aperte in questo momento. Zero = rete spenta.
static OPEN_WINDOWS: AtomicUsize = AtomicUsize::new(0);
/// Richieste HTTP costruite davvero: prova che il controllo è prima del socket.
static ATTEMPTS: AtomicUsize = AtomicUsize::new(0);

/// Vero solo mentre una finestra è aperta.
pub fn is_open() -> bool {
    OPEN_WINDOWS.load(Ordering::SeqCst) > 0
}

/// Numero di richieste HTTP costruite da questo processo.
pub fn attempts() -> usize {
    ATTEMPTS.load(Ordering::SeqCst)
}

/// Finestra di rete aperta da un atto esplicito dell'utente.
///
/// Il nome dice il vincolo: si crea dopo una scelta visibile (un comando
/// «scarica», un interruttore acceso), mai all'avvio, mai in background. Alla
/// caduta la rete torna chiusa: in un'esecuzione normale le finestre non sono
/// mai aperte.
#[derive(Debug)]
pub struct NetworkWindow(());

impl NetworkWindow {
    /// Apre la finestra per il comando in corso.
    pub fn open_by_user_action() -> Self {
        OPEN_WINDOWS.fetch_add(1, Ordering::SeqCst);
        Self(())
    }
}

impl Drop for NetworkWindow {
    fn drop(&mut self) {
        // Non può scendere sotto zero: ogni finestra ha il suo incremento.
        OPEN_WINDOWS.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Come [`get`], ma visibile ai test d'integrazione: serve a provare che la
/// costruzione di una richiesta passa dall'interruttore. Non fa rete.
#[doc(hidden)]
pub fn net_get_for_test(url: &str) -> Result<ureq::Request, MarketError> {
    get(url)
}

/// Costruisce una richiesta HTTP solo se una finestra è aperta.
///
/// Senza finestra non si crea nessun `ureq::Request`: nessun DNS, nessun
/// socket, nessun timeout che parte.
pub(crate) fn get(url: &str) -> Result<ureq::Request, MarketError> {
    if !is_open() {
        return Err(MarketError::ConsentRequired);
    }
    ATTEMPTS.fetch_add(1, Ordering::SeqCst);
    Ok(ureq::get(url))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Le prove sul "prima" e sul "dopo" stanno nei test d'integrazione
    /// (`rete_spenta.rs`, `finestra_rete.rs`): lì il processo è nuovo e nessun
    /// altro test apre finestre in parallelo. Qui si verifica solo che la
    /// finestra apra la rete e che si chiuda da sola.
    #[test]
    fn la_finestra_apre_la_rete_e_la_chiude_alla_caduta() {
        let before = is_open();
        {
            let _window = NetworkWindow::open_by_user_action();
            assert!(is_open());
            assert!(net_get_for_test("http://127.0.0.1:1/").is_ok());
        }
        assert_eq!(is_open(), before, "alla caduta la rete torna com'era");
    }
}
