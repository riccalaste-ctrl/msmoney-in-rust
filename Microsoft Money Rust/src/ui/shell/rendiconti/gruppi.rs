//! gruppi.rs — i sette gruppi del selettore dei rendiconti.
//!
//! Il testo è trascritto dalle catture certificate del 29/10/2026
//! (`screenshots/orig/rendiconti.png` per «Spese personali» e
//! `rendiconti_disponibilita.png`, `rendiconti_impegni.png`,
//! `rendiconti_investimenti.png`, `rendiconti_imposte.png`,
//! `rendiconti_mensili.png`, `rendiconti_preferiti.png` per gli altri): titoli,
//! descrizioni e ordine sono quelli dell'originale, non un elenco inventato.
//!
//! Qui c'è solo il **catalogo**: nomi, voci e cromatura che cambia da gruppo a
//! gruppo (altezza delle righe, elenco compatto dei mesi, casella dell'intervallo
//! o dei conti, terzo pulsante). L'impaginazione di un rendiconto aperto vive nel
//! modulo del suo gruppo.

use chrono::{Datelike, Months, NaiveDate};

/// Una voce del selettore: titolo e descrizione, come li scrive l'originale.
pub(super) struct Voce {
    pub titolo: &'static str,
    pub descrizione: &'static str,
}

/// Il controllo in fondo al selettore: l'originale ne mostra uno diverso per
/// gruppo — l'intervallo, il conto, oppure nessuno.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Periodo {
    Intervallo,
    Conti,
    Nessuno,
}

pub(super) struct Gruppo {
    pub nome: &'static str,
    /// Le voci dell'elenco. Vuoto per «Spese personali» — che le prende da
    /// `REPORTS`, dove stanno già col loro corpo —, per «Rendiconti mensili»,
    /// che si generano dal mese corrente, e per «Preferiti», che è vuoto.
    pub voci: &'static [Voce],
    /// «Spese personali»: le voci sono i nove rendiconti già impaginati.
    pub spese: bool,
    pub mensile: bool,
    /// Fondo della fascia con il nome del gruppo, prima riga dell'elenco, passo
    /// e quota del testo dentro la riga.
    pub banda: i32,
    pub top: i32,
    pub riga: i32,
    pub titolo_y: i32,
    /// Quota della descrizione; 0 quando la voce non ne ha una.
    pub desc_y: i32,
    /// Titolo in grassetto: sì negli elenchi con descrizione, no nei mesi.
    pub grassetto: bool,
    /// Inchiostro del titolo: (25,25,25) negli elenchi con descrizione, nero
    /// nei mesi, come misurato sulle due catture.
    pub inchiostro: u32,
    pub periodo: Periodo,
    /// Terzo pulsante della barra: «Reimposta» nei gruppi, «Elimina» nei
    /// preferiti.
    pub terzo: &'static str,
}

const DISPONIBILITA: [Voce; 5] = [
    Voce {
        titolo: "Patrimonio netto",
        descrizione:
            "Confrontare il valore di ciò che si possiede con l'ammontare dei propri debiti.",
    },
    Voce {
        titolo: "Patrimonio netto nel tempo",
        descrizione:
            "Individuare tendenze del patrimonio netto in un determinato periodo di tempo.",
    },
    Voce {
        titolo: "Saldo conti",
        descrizione: "Verificare la distribuzione del patrimonio netto sui diversi conti.",
    },
    Voce {
        titolo: "Andamento storico del conto",
        descrizione: "Verificare in che modo il saldo dei conti selezionati è cambiato nel tempo.",
    },
    Voce {
        titolo: "Dettagli conto",
        descrizione: "Recuperare informazioni su tutti i conti in un unico rendiconto.",
    },
];

const IMPEGNI: [Voce; 5] = [
    Voce {
        titolo: "Scadenzario",
        descrizione: "Dare un rapido sguardo alle spese ricorrenti.",
    },
    Voce {
        titolo: "Scadenze del mese",
        descrizione: "Prevedere i depositi e i prelievi necessari durante il mese.",
    },
    Voce {
        titolo: "Situazione carte di credito",
        descrizione: "Analizzare l'ammontare dei debiti e le somme disponibili per ciascuna carta di credito.",
    },
    Voce {
        titolo: "Condizioni prestiti",
        descrizione: "Rivedere i dettagli dei prestiti rateali in corso.",
    },
    Voce {
        titolo: "Rateizzazione prestiti",
        descrizione: "Visualizzare il numero di pagamenti necessari per estinguere il prestito rateale.",
    },
];

const INVESTIMENTI: [Voce; 9] = [
    Voce {
        titolo: "Valore portaf. per conto investimenti",
        descrizione: "Esaminare i guadagni non realizzati e le perdite relative agli investimenti.",
    },
    Voce {
        titolo: "Valore portaf. per tipo di investimento",
        descrizione: "Visualizzare un dettaglio dei tipi di investimenti nel portafoglio.",
    },
    Voce {
        titolo: "Rendimento per conto investimenti",
        descrizione: "Visualizzare i conti investimento con i migliori rendimenti.",
    },
    Voce {
        titolo: "Rendimento per tipo di investimento",
        descrizione: "Verificare quale tipo di investimento realizza il maggior rendimento.",
    },
    Voce {
        titolo: "Andamento storico del prezzo",
        descrizione: "Individuare tendenze che possono aiutare a prendere decisioni sugli investimenti da effettuare.",
    },
    Voce {
        titolo: "Operazioni di investimento",
        descrizione: "Visualizzare una panoramica di: quotazioni, quantità, commissioni e totale degli investimenti.",
    },
    Voce {
        titolo: "Verifica allocazione attività",
        descrizione: "Verificare che il portafoglio presenti le diversificazioni desiderate.",
    },
    Voce {
        titolo: "Riepilogo investimenti",
        descrizione: "Dettagli relativi agli investimenti in obbligazioni.",
    },
    Voce {
        titolo: "Rendimento obbligazioni",
        descrizione: "Informazioni dettagliate sul rendimento degli investimenti in obbligazioni.",
    },
];

const IMPOSTE: [Voce; 6] = [
    Voce {
        titolo: "Operazioni inerenti le imposte",
        descrizione: "Raccogliere tutte le operazioni utili per la compilazione della dichiarazione dei redditi.",
    },
    Voce {
        titolo: "Guadagni da capitale",
        descrizione: "Determinare i guadagni netti o le perdite relative alla vendita degli investimenti nell'anno in corso.",
    },
    Voce {
        titolo: "Interesse prestito rateale",
        descrizione: "Controllare l'interesse totale pagato per tutti i prestiti rateali in un determinato periodo di tempo.",
    },
    Voce {
        titolo: "Rendiconto fiscale",
        descrizione: "Preparare in modo rapido e semplice i dati relativi alle imposte per la dichiarazione dei redditi.",
    },
    Voce {
        titolo: "Imposta valore aggiunto per aliquota",
        descrizione: "Controllare velocemente le spese e i redditi relativi all'IVA raggruppati per aliquota.",
    },
    Voce {
        titolo: "Imposta valore aggiunto per categoria",
        descrizione: "Controllare velocemente le spese e i redditi relativi all'IVA raggruppati per categoria.",
    },
];

/// I gruppi nell'ordine della barra laterale. Le quote vengono dalle catture:
/// gli elenchi con descrizione hanno righe da 40 px (titolo a +8, descrizione a
/// +23); «Rendiconti mensili» comincia a 80 con righe da 19 px, senza
/// descrizioni.
pub(super) const GRUPPI: [Gruppo; 7] = [
    Gruppo {
        nome: "Spese personali",
        voci: &[],
        spese: true,
        mensile: false,
        top: 86,
        banda: 86,
        riga: 40,
        titolo_y: 8,
        desc_y: 23,
        grassetto: true,
        inchiostro: 0x0019_1919,
        periodo: Periodo::Intervallo,
        terzo: "Reimposta",
    },
    Gruppo {
        nome: "Disponibilità",
        spese: false,
        voci: &DISPONIBILITA,
        mensile: false,
        top: 86,
        banda: 86,
        riga: 40,
        titolo_y: 8,
        desc_y: 23,
        grassetto: true,
        inchiostro: 0x0019_1919,
        periodo: Periodo::Nessuno,
        terzo: "Reimposta",
    },
    Gruppo {
        nome: "Impegni di spesa",
        spese: false,
        voci: &IMPEGNI,
        mensile: false,
        top: 86,
        banda: 86,
        riga: 40,
        titolo_y: 8,
        desc_y: 23,
        grassetto: true,
        inchiostro: 0x0019_1919,
        periodo: Periodo::Nessuno,
        terzo: "Reimposta",
    },
    Gruppo {
        nome: "Investimenti",
        spese: false,
        voci: &INVESTIMENTI,
        mensile: false,
        top: 86,
        banda: 86,
        riga: 40,
        titolo_y: 8,
        desc_y: 23,
        grassetto: true,
        inchiostro: 0x0019_1919,
        periodo: Periodo::Conti,
        terzo: "Reimposta",
    },
    Gruppo {
        nome: "Imposte",
        spese: false,
        voci: &IMPOSTE,
        mensile: false,
        top: 86,
        banda: 86,
        riga: 40,
        titolo_y: 8,
        desc_y: 23,
        grassetto: true,
        inchiostro: 0x0019_1919,
        periodo: Periodo::Intervallo,
        terzo: "Reimposta",
    },
    Gruppo {
        nome: "Rendiconti mensili",
        spese: false,
        voci: &[],
        mensile: true,
        top: 86,
        banda: 86,
        riga: 16,
        titolo_y: 2,
        desc_y: 0,
        grassetto: false,
        inchiostro: 0x0000_0000,
        periodo: Periodo::Nessuno,
        terzo: "Reimposta",
    },
    Gruppo {
        nome: "Preferiti",
        spese: false,
        voci: &[],
        mensile: false,
        top: 86,
        banda: 86,
        riga: 40,
        titolo_y: 8,
        desc_y: 23,
        grassetto: true,
        inchiostro: 0x0019_1919,
        periodo: Periodo::Nessuno,
        terzo: "Elimina",
    },
];

/// Quanti mesi elenca «Rendiconti mensili»: il mese in corso e i 32 precedenti.
const MESI: usize = 33;

/// Quante voci ha il gruppo: i mesi sono generati, gli altri sono un elenco.
pub(super) fn quanti(gruppo: usize) -> usize {
    let g = &GRUPPI[gruppo.min(GRUPPI.len() - 1)];
    if g.spese {
        super::REPORTS.len()
    } else if g.mensile {
        MESI
    } else {
        g.voci.len()
    }
}

/// Il mese a cui si riferisce una voce dei «Rendiconti mensili». È l'unico
/// proprietario del riferimento: il titolo e il periodo della pagina leggono
/// da qui, così non possono indicare due mesi diversi.
pub(super) fn mese(indietro: usize, oggi: NaiveDate) -> NaiveDate {
    oggi.checked_sub_months(Months::new(indietro as u32))
        .unwrap_or(oggi)
}

/// Il periodo di un rendiconto mensile: dal primo giorno del mese al suo
/// ultimo; per il mese in corso fino a oggi, così non entrano operazioni che
/// l'archivio non ha ancora.
pub(super) fn intervallo_mese(voce: usize, oggi: NaiveDate) -> (NaiveDate, NaiveDate) {
    let mese = mese(voce, oggi);
    let from = NaiveDate::from_ymd_opt(mese.year(), mese.month(), 1).unwrap_or(mese);
    let to = if voce == 0 {
        oggi
    } else {
        from.checked_add_months(Months::new(1))
            .and_then(|d| d.pred_opt())
            .unwrap_or(from)
    };
    (from, to)
}

/// Il titolo di una voce: per i mesi si calcola dalla data di oggi, come
/// l'originale; il mese in corso porta «(in corso)».
pub(super) fn titolo(gruppo: usize, voce: usize, oggi: NaiveDate) -> String {
    let g = &GRUPPI[gruppo.min(GRUPPI.len() - 1)];
    if g.spese {
        return super::REPORTS
            .get(voce)
            .map(|r| r.title.to_string())
            .unwrap_or_default();
    }
    if g.mensile {
        let m = mese(voce, oggi);
        let nome = MESI_IT[(m.month() - 1) as usize];
        if voce == 0 {
            format!("Rendiconto relativo a {} {} (in corso)", nome, m.year())
        } else {
            format!("Rendiconto relativo a {} {}", nome, m.year())
        }
    } else {
        g.voci
            .get(voce)
            .map(|v| v.titolo.to_string())
            .unwrap_or_default()
    }
}

/// La descrizione della voce, vuota dove l'originale non la scrive.
pub(super) fn descrizione(gruppo: usize, voce: usize) -> &'static str {
    if GRUPPI[gruppo.min(GRUPPI.len() - 1)].spese {
        return super::REPORTS
            .get(voce)
            .map(|r| r.description)
            .unwrap_or("");
    }
    GRUPPI[gruppo.min(GRUPPI.len() - 1)]
        .voci
        .get(voce)
        .map(|v| v.descrizione)
        .unwrap_or("")
}

const MESI_IT: [&str; 12] = [
    "gennaio",
    "febbraio",
    "marzo",
    "aprile",
    "maggio",
    "giugno",
    "luglio",
    "agosto",
    "settembre",
    "ottobre",
    "novembre",
    "dicembre",
];

#[cfg(test)]
mod tests {
    use super::*;

    fn oggi() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 10, 29).unwrap()
    }

    /// Gli elenchi sono quelli delle catture: sette gruppi, con il numero di
    /// voci che l'originale mostra in ciascuno.
    #[test]
    fn i_gruppi_del_selettore_sono_quelli_delle_catture() {
        let conta: Vec<usize> = (0..GRUPPI.len()).map(quanti).collect();
        assert_eq!(conta, vec![9, 5, 5, 9, 6, 33, 0]);
        assert_eq!(GRUPPI[0].nome, "Spese personali");
        assert_eq!(GRUPPI[1].nome, "Disponibilità");
        assert_eq!(GRUPPI[6].nome, "Preferiti");
        // Le voci non sono intercambiabili: ogni gruppo ha la sua prima riga.
        assert_eq!(titolo(1, 0, oggi()), "Patrimonio netto");
        assert_eq!(titolo(2, 0, oggi()), "Scadenzario");
        assert_eq!(
            titolo(3, 0, oggi()),
            "Valore portaf. per conto investimenti"
        );
        assert_eq!(titolo(4, 0, oggi()), "Operazioni inerenti le imposte");
        assert_eq!(
            descrizione(1, 0),
            "Confrontare il valore di ciò che si possiede con l'ammontare dei propri debiti."
        );
    }

    /// «Rendiconti mensili» si genera dal mese corrente: ottobre 2026 in corso,
    /// poi settembre, e trentatré voci in tutto.
    #[test]
    fn i_mesi_partono_dal_mese_corrente() {
        assert_eq!(
            titolo(5, 0, oggi()),
            "Rendiconto relativo a ottobre 2026 (in corso)"
        );
        assert_eq!(titolo(5, 1, oggi()), "Rendiconto relativo a settembre 2026");
        assert_eq!(titolo(5, 31, oggi()), "Rendiconto relativo a marzo 2024");
        assert_eq!(titolo(5, 32, oggi()), "Rendiconto relativo a febbraio 2024");
        assert_eq!(quanti(5), 33);
    }

    /// La cromatura cambia da gruppo a gruppo: i preferiti hanno «Elimina» e
    /// nessuna voce; solo «Imposte» e «Spese personali» mostrano l'intervallo.
    #[test]
    fn la_cromatura_del_gruppo_e_quella_della_cattura() {
        assert_eq!(GRUPPI[6].terzo, "Elimina");
        assert_eq!(GRUPPI[6].voci.len(), 0);
        assert_eq!(GRUPPI[0].periodo, Periodo::Intervallo);
        assert_eq!(GRUPPI[4].periodo, Periodo::Intervallo);
        assert_eq!(GRUPPI[3].periodo, Periodo::Conti);
        assert_eq!(GRUPPI[1].periodo, Periodo::Nessuno);
        assert_eq!(GRUPPI[5].riga, 16);
        assert_eq!(GRUPPI[5].top, 86);
    }
}
