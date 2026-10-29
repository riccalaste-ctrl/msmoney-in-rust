//! impegni.rs — i rendiconti del gruppo «Impegni di spesa».
//!
//! «Scadenzario» ha una cattura dell'originale aperto
//! (`orig_r_scadenzario-2026_07_personalizzato.png`): periodo a 111, colonne a
//! 21/76/163/257/318/401, filetto a 164 da 17 a 451, e nessuna riga — su questo
//! archivio non ci sono operazioni ricorrenti. Le altre quattro voci non hanno
//! una cattura e restano una pagina dichiaratamente non riprodotta.

use chrono::NaiveDate;

use super::super::paint::Canvas;
use super::gruppi::Periodo;
use super::tabella::{self, Colonna, Foglio, Misure};
use super::*;

/// Colonne della cattura: Data, Frequenza, Beneficiario, Conto, Categoria,
/// Importo.
const COLONNE: [Colonna; 6] = [
    Colonna { titolo: "Data", x: 21, destra: false },
    Colonna { titolo: "Frequenza", x: 76, destra: false },
    Colonna { titolo: "Beneficiario", x: 163, destra: false },
    Colonna { titolo: "Conto", x: 257, destra: false },
    Colonna { titolo: "Categoria", x: 318, destra: false },
    Colonna { titolo: "Importo", x: 401, destra: false },
];

const FILETTI: [(i32, i32, i32); 1] = [(164, 17, 452)];

/// Il filetto della cattura arriva a 451 (l'ultima lettera di «Importo»).
const MISURE: Misure = Misure {
    filtro_y: 0,
    data_y: 111,
    testata_y: 153,
    testata_alta_y: 0,
    prima_riga: 0,
    passo: 14,
    salto_gruppo: 0,
    subtotale_x: 0,
    inchiostro_testata: NAVY,
};

pub(super) fn paint(
    shell: &mut Shell,
    c: &Canvas,
    voce: usize,
    from: NaiveDate,
    to: NaiveDate,
) -> Periodo {
    if voce != 0 {
        super::non_riprodotto(shell, c, 2, voce);
        return Periodo::Nessuno;
    }
    let foglio = Foglio {
        filtro: None,
        data: format!("Da: {} a: {}", date_it(from), date_it(to)),
        testata_alta: &[],
        colonne: &COLONNE,
        filetti: &FILETTI,
        // Nessuna riga: le operazioni ricorrenti dell'archivio sono zero, come
        // nella cattura. Il formato di una riga non è documentato e non si
        // inventa.
        righe: Vec::new(),
        misure: MISURE,
    };
    tabella::dipingi(c, &foglio);
    Periodo::Nessuno
}
