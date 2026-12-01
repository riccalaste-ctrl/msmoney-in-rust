# Cifra — sistema visivo

Cifra conserva l'architettura informativa del gestionale storico, ma non la sua
pelle. Il tema è unico: non esiste una modalità «classica» con asset derivati
dall'originale.

## Token

| Ruolo | Valore |
|---|---|
| Sfondo pagina | `#F5F5F7` |
| Superficie / card | `#FFFFFF` |
| Rail | `#0B0B0F` |
| Testo | `#1D1D1F` |
| Testo secondario | `#6E6E73` |
| Accento | `#0E7490` |
| Accento scuro | `#0B5A70` |
| Bordo | `#E5E5EA` |
| Ombra card | `#E9E9EE` |
| Positivo / negativo | `#1D8A3D` / `#D70015` |
| Grafici | teal, ambra `#D97706`, indaco `#4F46E5`, rosa `#BE123C`, ardesia `#64748B` |

I valori vivono in `src/ui/shell/look.rs`; le pagine usano i token semantici e
non colori letterali.

## Tipografia

Segoe UI di sistema: numero hero 32 px semibold, titolo pagina 22 px, titolo di
scheda 17 px semibold, corpo 11 px, didascalie 10 px. Gli importi sono
allineati a destra e i negativi usano il rosso. I dialoghi usano Segoe UI a
10/11 px (non più Tahoma 8 pt) con le stesse coordinate DLU.

## Struttura

- Rail scuro da 144 px con marchio procedurale e riga d'area evidenziata da una
  barra d'accento, non da una fascia piena.
- Toolbar compatta: icone Indietro / Avanti / Panoramica e aree a linguette.
- Fascia del titolo bianca con barra d'accento e curve di livello generate in
  GDI; nessuna bitmap.
- Corpo su fondo freddo con card bianche arrotondate (10 px), ombra appena
  accennata, bordo da 1 px e pulsanti arrotondati (7 px).
- Footer dei rendiconti in accento scuro con icone disegnate e testi bianchi.
- Focus e hover sono dipinti nello stesso ciclo GDI; niente animazioni web.
- La Panoramica «Completa» è una dashboard: patrimonio con delta mensile,
  composizione per conto, movimenti recenti, conti, scadenze e suggerimenti.
  La vista «Base» resta fedele alla cattura storica.
- Pianificazione, Investimenti, Conti e Fatturazione hanno una pagina
  d'ingresso a dashboard (piani, budget, scadenze, debiti; portafoglio e
  allocazione; elenco conti e riepilogo; fatture e azioni).
- Il pannello del Registro è sempre visibile: linguette segmentate, campi
  bianchi con bordo freddo e focus in accento. I comandi di pagina stanno su
  una sola riga, con «OK» accanto a «Nuovo» in Pagamenti.

## Grafici

Le serie e i calcoli sono quelli certificati dalla suite.

- Ciambella con totale al centro e legenda con percentuali.
- Barre senza bordi, testa arrotondata, griglia chiara e valore sopra la barra.
- Linee a 2 px con punti evidenziati e area di riempimento tenue.
- Stato vuoto esplicito quando il periodo non ha dati.

## Dialoghi

Il catalogo conserva ID, campi, coordinate e azioni delle finestre. Tutte le
676 risorse passano dallo stesso motore (`src/ui/shell/template.rs`): superficie
bianca, ombra fredda, bordo `BORDER`, barra d'accento da 1 px e pulsanti
arrotondati (primario in accento, secondario bianco). Le finestre core (operazione,
conto, scadenza, budget, prestito, rendiconti) hanno una cura manuale sopra lo
stesso cromo.

- Le vecchie bitmap delle procedure guidate sono sostituite da un pannello
  laterale chiaro con una scheda e barre disegnate in GDI (`paint_side_art`):
  nessun asset del prodotto storico.
- I segnaposto del dump (`{{...}}`, `%s`, `%d`, nomi di controllo, `XXXXX`,
  descrizioni fra parentesi quadre) non arrivano a video come testo grezzo:
  diventano vuoti o `…`, mentre gli stati senza dati mostrano una didascalia o
  uno stato vuoto, non un rettangolo bianco muto.
- Le varianti sovrapposte dello stesso controllo vengono filtrate: resta una
  sola etichetta, un solo campo e una sola opzione per gruppo.
- Radio e caselle sono allineati al centro del proprio controllo, anche quando
  la didascalia del dump è più alta della riga.
- La Guida in linea è un pannello GDI originale: non usa CHM, HTML Help o
  contenuti Microsoft.

Metodo e risultati della galleria completa: `docs/DIALOGHI_AUDIT.md`.
