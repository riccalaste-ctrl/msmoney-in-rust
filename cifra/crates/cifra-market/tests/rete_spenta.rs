//! Prova che una build normale non apre connessioni in uscita (ADR 0016).
//!
//! Questo è un binario di test separato: parte da un processo nuovo, quindi lo
//! stato di `cifra_market::net` è quello iniziale. Se qualcuno accendesse la rete
//! all'avvio, o se un percorso dimenticasse la finestra, questo test deve
//! fallire. Per questo c'è **un solo** test nel file: nessun altro test può
//! aprire una finestra mentre questo controlla.

use chrono::NaiveDate;
use cifra_market::{net, MarketError};
use cifra_money::Currency;

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).expect("data valida")
}

#[test]
fn all_avvio_la_rete_e_spenta_e_nessuna_richiesta_parte() {
    assert!(!net::is_open(), "la rete deve essere spenta all'avvio");
    assert_eq!(net::attempts(), 0, "nessuna richiesta prima di un atto esplicito");

    // Feed BCE: rifiutato senza finestra.
    assert_eq!(
        cifra_market::fetch_ecb_daily().unwrap_err(),
        MarketError::ConsentRequired
    );

    // Anche con un URL locale iniettato il rifiuto arriva prima del socket.
    assert_eq!(
        cifra_market::fetch_ecb_daily_from("http://127.0.0.1:1/ecb.xml").unwrap_err(),
        MarketError::ConsentRequired
    );

    // Serie di cambio: stesso rifiuto.
    assert_eq!(
        cifra_market::fetch_yahoo_fx_history(Currency::EUR, Currency::USD, date(2026, 1, 1), date(2026, 1, 31))
            .unwrap_err(),
        MarketError::ConsentRequired
    );

    assert_eq!(
        net::attempts(),
        0,
        "una richiesta è stata costruita: la rete non era chiusa"
    );
    assert!(!net::is_open(), "nessuna finestra deve restare aperta");
}
