//! Prova complementare a `rete_spenta.rs`: la finestra apre la rete, e la
//! richiesta parte davvero solo dentro la finestra.
//!
//! File separato e un solo test: il processo parte pulito e nessun altro test
//! può aprire finestre mentre questo controlla.

use cifra_market::net;

#[test]
fn la_finestra_e_l_unico_modo_per_fare_una_richiesta() {
    assert!(!net::is_open());
    let spenti = net::attempts();

    // Senza finestra non si costruisce nessuna richiesta.
    assert!(net::net_get_for_test("http://127.0.0.1:1/x").is_err());
    assert_eq!(net::attempts(), spenti);

    // Con la finestra aperta la richiesta si costruisce: `attempts` cresce.
    {
        let _finestra = net::NetworkWindow::open_by_user_action();
        assert!(net::is_open());
        assert!(net::net_get_for_test("http://127.0.0.1:1/x").is_ok());
        assert_eq!(net::attempts(), spenti + 1);
    }

    // Chiusa la finestra, la rete torna spenta.
    assert!(!net::is_open());
    assert!(net::net_get_for_test("http://127.0.0.1:1/x").is_err());
    assert_eq!(net::attempts(), spenti + 1);
}
