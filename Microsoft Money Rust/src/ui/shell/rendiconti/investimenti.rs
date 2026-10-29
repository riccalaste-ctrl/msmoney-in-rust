//! investimenti.rs — il rendiconto «Valore portaf. per conto investimenti».
//!
//! Misure dalla cattura `orig_r_valore_conto-2026_07_personalizzato.png`: il
//! filtro a 98, la data a 125, le due righe di intestazione a 167 e 181, i
//! filetti a 192 e 206, il totale a 209, gli importi a 367/599/797.
//!
//! **La griglia è vuota come nella cattura.** Sull'archivio certificato
//! l'originale apre questo rendiconto senza righe e con «Totale generale»
//! 0,00 anche se la sua pagina Investimenti elenca le due posizioni del conto
//! Fineco Investimenti: la differenza è dell'originale, non del guscio, e si
//! riproduce com'è. Resta registrata in PARITA_MISURATA.md.
//!
//! Le altre otto voci del gruppo non hanno una cattura e restano la pagina
//! dichiaratamente non riprodotta di `non_riprodotto`.

use super::super::paint::Canvas;
use super::gruppi::Periodo;
use super::tabella::{self, Cella, Colonna, Foglio, Misure, Riga, Testata};
use super::*;

const COLONNE: [Colonna; 7] = [
    Colonna { titolo: "Investimento", x: 21, destra: false },
    Colonna { titolo: "Quantità", x: 126, destra: false },
    Colonna { titolo: "Ultimo prezzo", x: 203, destra: false },
    Colonna { titolo: "Valore unitario", x: 309, destra: false },
    Colonna { titolo: "Per azione", x: 490, destra: true },
    Colonna { titolo: "non realizzati", x: 624, destra: true },
    Colonna { titolo: "Valore globale a ultimo prezzo", x: 822, destra: true },
];

/// Le due colonne che portano il titolo su due righe.
const TESTATA_ALTA: [Testata; 2] = [
    Testata { testo: "Costo medio", x: 490, destra: true },
    Testata { testo: "Guadagni / Perdite", x: 624, destra: true },
];

const FILETTI: [(i32, i32, i32); 2] = [(192, 17, 826), (206, 17, 826)];

const MISURE: Misure = Misure {
    filtro_y: 97,
    data_y: 124,
    testata_y: 181,
    testata_alta_y: 167,
    prima_riga: 0,
    passo: 14,
    salto_gruppo: 0,
    subtotale_x: 0,
    inchiostro_testata: NAVY,
};

/// Disegna il rendiconto della voce `voce`; la casella in fondo è quella dei
/// conti, come nella cattura.
pub(super) fn paint(shell: &mut Shell, c: &Canvas, voce: usize, _from: NaiveDate, to: NaiveDate) -> Periodo {
    if voce != 0 {
        super::non_riprodotto(shell, c, 3, voce);
        return Periodo::Nessuno;
    }
    let zero = amount_text(Money::ZERO);
    let foglio = Foglio {
        filtro: Some("Tutti i conti investimenti"),
        data: format!("In data {}", date_it(to)),
        testata_alta: &TESTATA_ALTA,
        colonne: &COLONNE,
        filetti: &FILETTI,
        // Il totale è quello delle righe elencate: nessuna, come nella cattura.
        righe: vec![Riga::Fissa {
            y: 209,
            celle: vec![
                Cella::testo(21, "Totale generale", Style::Bold, NAVY),
                // Gli importi del totale stanno in colonne proprie, allineati a
                // sinistra: 366, 598 e 796 nella cattura.
                Cella::testo(367, &zero, Style::Body, NAVY),
                Cella::testo(599, &zero, Style::Body, NAVY),
                Cella::testo(797, &zero, Style::Body, NAVY),
            ],
        }],
        misure: MISURE,
    };
    tabella::dipingi(c, &foglio);
    Periodo::Conti
}
