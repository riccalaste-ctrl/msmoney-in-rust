//! tabella.rs — il foglio tabellare dei rendiconti dei gruppi.
//!
//! Il foglio possiede una volta sola le cose che ogni pagina ripeteva: la riga
//! del filtro, la riga della data, le intestazioni di colonna, i filetti, il
//! passo delle righe, i gruppi con il loro subtotale e le righe di totale.
//! La pagina fornisce soltanto le colonne, il contenuto delle righe e le
//! misure verticali misurate sulla sua cattura.

use super::super::paint::Canvas;
use super::*;

/// Una colonna del foglio: dove parte il testo e se è allineata a destra.
pub(super) struct Colonna {
    pub titolo: &'static str,
    pub x: i32,
    pub destra: bool,
}

/// Una riga di intestazione alta, per le colonne a due righe della griglia
/// Investimenti.
pub(super) struct Testata {
    pub testo: &'static str,
    pub x: i32,
    pub destra: bool,
}

/// Una cella di una riga di totale, con il suo stile.
pub(super) struct Cella {
    pub testo: String,
    pub x: i32,
    pub destra: bool,
    pub stile: Style,
    pub inchiostro: u32,
}

/// Una riga del corpo: il foglio decide dove cade, la pagina cosa dice.
pub(super) enum Riga {
    /// Intestazione di gruppo, in grassetto nero.
    Gruppo(String),
    /// Riga di dati: un testo per colonna, nell'ordine delle colonne.
    Valori(Vec<String>),
    /// Subtotale di gruppo, in blu con l'etichetta rientrata.
    Subtotale { etichetta: String, importo: Money },
    /// Riga di totale o di riepilogo, alla sua quota.
    Fissa { y: i32, celle: Vec<Cella> },
    /// Totale a fine foglio: filetto sopra e celle alla quota corrente, per i
    /// fogli con un numero di righe che dipende dai dati.
    Totale(Vec<Cella>),
}

/// Le quote verticali della famiglia di pagina, prese dalla sua cattura.
pub(super) struct Misure {
    /// Riga del filtro; 0 quando la pagina non ne ha una.
    pub filtro_y: i32,
    pub data_y: i32,
    pub testata_y: i32,
    /// Riga alta delle intestazioni a due righe; 0 quando non c'è.
    pub testata_alta_y: i32,
    pub prima_riga: i32,
    pub passo: i32,
    /// Righe vuote fra il subtotale e il gruppo seguente.
    pub salto_gruppo: i32,
    pub subtotale_x: i32,
    /// Inchiostro delle intestazioni: nero nelle tabelle dei conti, blu nella
    /// griglia degli investimenti.
    pub inchiostro_testata: u32,
    /// Carattere delle intestazioni.
    pub testata: Style,
    /// Carattere del corpo: Tahoma 11 nelle famiglie, 41 nel riepilogo Imposte.
    pub corpo: Style,
    /// Bordo sinistro dei filetti orizzontali.
    pub filetto_sinistra: i32,
    /// Margine sinistro della riga del filtro e di quella della data.
    pub margine: i32,
}

pub(super) struct Foglio<'a> {
    pub filtro: Option<&'a str>,
    pub data: String,
    pub testata_alta: &'a [Testata],
    pub colonne: &'a [Colonna],
    /// Filetti orizzontali: quota, bordo sinistro, bordo destro.
    pub filetti: &'a [(i32, i32, i32)],
    pub righe: Vec<Riga>,
    pub misure: Misure,
}

impl Foglio<'_> {
    /// Vero quando il foglio ha righe di dati: un totale fisso da solo non
    /// conta, come nello Scadenzario vuoto e nel Valore per conto.
    pub(super) fn ha_dati(&self) -> bool {
        self.righe.iter().any(|r| {
            matches!(
                r,
                Riga::Gruppo(_) | Riga::Valori(_) | Riga::Subtotale { .. }
            )
        })
    }
}

pub(super) fn dipingi(c: &Canvas, f: &Foglio) {
    let m = &f.misure;
    let panel_left = m.filetto_sinistra.max(12);
    let panel_right = f
        .colonne
        .iter()
        .map(|colonna| colonna.x + 90)
        .max()
        .unwrap_or(panel_left + 320)
        .min(1328);
    // La testata è una fascia della scheda, non una riga del vecchio foglio:
    // il corpo resta sulle quote certificate, cambia il croma attorno.
    let header = Rect {
        left: panel_left,
        top: (m.testata_y - 6).max(106),
        right: panel_right,
        bottom: m.testata_y + 16,
    };
    c.round_rect(header, 7, SURFACE_MUTED, SURFACE_MUTED);
    c.fill(
        Rect {
            left: header.left + 10,
            top: header.top,
            right: header.left + 42,
            bottom: header.top + 2,
        },
        ACCENT,
    );
    if let Some(filtro) = f.filtro {
        c.text_clipped(m.margine, m.filtro_y, filtro, m.corpo, INK);
    }
    c.text_clipped_from(m.margine - 1, m.margine, m.data_y, &f.data, m.corpo, INK);

    if m.testata_alta_y != 0 {
        for testata in f.testata_alta {
            if testata.destra {
                c.text_right_clipped(
                    testata.x,
                    m.testata_alta_y,
                    testata.testo,
                    m.testata,
                    m.inchiostro_testata,
                );
            } else {
                c.text_clipped(
                    testata.x,
                    m.testata_alta_y,
                    testata.testo,
                    m.testata,
                    m.inchiostro_testata,
                );
            }
        }
    }
    for colonna in f.colonne {
        if colonna.destra {
            c.text_right_clipped(
                colonna.x,
                m.testata_y,
                colonna.titolo,
                m.testata,
                m.inchiostro_testata,
            );
        } else {
            c.text_clipped(
                colonna.x,
                m.testata_y,
                colonna.titolo,
                m.testata,
                m.inchiostro_testata,
            );
        }
    }

    for (y, sinistra, destra) in f.filetti {
        c.hline(*sinistra, *destra, *y, TOTAL_RULE);
    }

    let mut y = m.prima_riga;
    let mut slot = 0usize;
    for riga in &f.righe {
        match riga {
            Riga::Gruppo(testo) => {
                if slot % 2 == 1 {
                    c.fill(
                        Rect {
                            left: panel_left,
                            top: y - 2,
                            right: panel_right,
                            bottom: y + m.passo - 2,
                        },
                        SURFACE_MUTED,
                    );
                }
                c.text_clipped(f.colonne[0].x, y, testo, m.testata, INK);
                c.hline(f.colonne[0].x, panel_right - 12, y + m.passo - 4, BORDER);
                y += m.passo;
            }
            Riga::Valori(celle) => {
                if slot % 2 == 1 {
                    c.fill(
                        Rect {
                            left: panel_left,
                            top: y - 2,
                            right: panel_right,
                            bottom: y + m.passo - 2,
                        },
                        SURFACE_MUTED,
                    );
                }
                for (colonna, testo) in f.colonne.iter().zip(celle) {
                    if colonna.destra {
                        c.text_right_clipped(colonna.x, y, testo, m.corpo, INK);
                    } else {
                        c.text_clipped(colonna.x, y, testo, m.corpo, INK);
                    }
                }
                y += m.passo;
            }
            Riga::Subtotale { etichetta, importo } => {
                c.text_clipped(m.subtotale_x, y, etichetta, m.corpo, NAVY);
                c.text_right_clipped(importo_x(f), y, &amount_text(*importo), m.corpo, NAVY);
                y += m.passo + m.salto_gruppo;
            }
            Riga::Fissa { y, celle } => {
                for cella in celle {
                    if cella.destra {
                        c.text_right_clipped(
                            cella.x,
                            *y,
                            &cella.testo,
                            cella.stile,
                            cella.inchiostro,
                        );
                    } else {
                        c.text_clipped(cella.x, *y, &cella.testo, cella.stile, cella.inchiostro);
                    }
                }
            }
            Riga::Totale(celle) => {
                c.hline(m.filetto_sinistra, importo_x(f), y - 4, TOTAL_RULE);
                for cella in celle {
                    if cella.destra {
                        c.text_right_clipped(
                            cella.x,
                            y,
                            &cella.testo,
                            cella.stile,
                            cella.inchiostro,
                        );
                    } else {
                        c.text_clipped(cella.x, y, &cella.testo, cella.stile, cella.inchiostro);
                    }
                }
                y += m.passo;
            }
        }
        slot += 1;
    }
}

/// La colonna degli importi è l'ultima allineata a destra.
fn importo_x(f: &Foglio) -> i32 {
    f.colonne
        .iter()
        .rev()
        .find(|colonna| colonna.destra)
        .map(|colonna| colonna.x)
        .unwrap_or(0)
}

impl Cella {
    pub(super) fn testo(x: i32, testo: &str, stile: Style, inchiostro: u32) -> Self {
        Cella {
            testo: testo.to_string(),
            x,
            destra: false,
            stile,
            inchiostro,
        }
    }

    pub(super) fn importo(x: i32, valore: Money, stile: Style, inchiostro: u32) -> Self {
        Cella {
            testo: amount_text(valore),
            x,
            destra: true,
            stile,
            inchiostro,
        }
    }

    /// Un numero già scritto (una percentuale): allineato a destra come un
    /// importo.
    pub(super) fn numero(x: i32, testo: &str, stile: Style, inchiostro: u32) -> Self {
        Cella {
            testo: testo.to_string(),
            x,
            destra: true,
            stile,
            inchiostro,
        }
    }
}
