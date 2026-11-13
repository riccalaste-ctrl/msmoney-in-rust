# Onda unica 500 — esito dell’esecuzione

## Perimetro

L’onda copre **tutte le 500 funzioni** di `batch_inv7_0002`. Ogni indirizzo è stato
verificato in quattro fonti:

| Fonte | Righe trovate |
|---|---:|
| Batch P-Code `batch_inv7_0002.raw.jsonl` | 500 |
| Corpus Ghidra `corpus/functions/inv7.jsonl` | 500 |
| Funzioni generate `grezzo/generated.rs` | 500 |
| Piano `PIANO_500.json` | 500 indirizzi unici |

Non ci sono funzioni del batch fuori dal piano, né indirizzi duplicati.

## Esito

| Stato | Funzioni | Significato |
|---|---:|---|
| Coperte dall’onda | **500/500** | tutte localizzate e classificate |
| `compila` | **72/500** | esiste una funzione Rust con annotazione e stato |
| Corrette in `inv7_corretto_0002` | **43/500** | riscritte a mano, con 7 test |
| Onda 1 in `inv7_onda1` | **18/500** | accessor/predicati, con 11 test |
| Già `compila` da lotti precedenti | **11/500** | `1B-78`…`1B-83`, da rivedere |
| Da correggere | **428/500** | nessuna funzione Rust corretta e verificata |
| `equivalenza provata` | **0/500** | nessuna prova differenziale |

L’onda è quindi **eseguita come copertura e audit**, non come traduzione completa.
Le 428 funzioni restanti non sono state dichiarate corrette.

## Perché non sono state dichiarate tutte `compila`

Il batch non è composto da 500 accessor. I dati misurati sono:

| Vincolo | Valore |
|---|---:|
| Operazioni P-Code totali | 108.459 |
| Righe Rust generate | 122.909 |
| Byte del file generato | 8.490.118 |
| Funzioni con chiamate dirette o di coda | 212 delle 428 residue |
| Operazioni di chiamata totali | 3.091 |
| Chiamate interne al batch | 641 |
| Chiamate verso indirizzi esterni | 2.450 |
| Indirizzi esterni distinti | 418 |
| Funzioni con chiamate indirette/virtuali | 96 |
| Funzioni con dati globali o vftable | 78 |
| Funzioni UI/Win32/COM | 133 |
| Funzioni grandi (>=1000 byte) | 11 |
| Funzioni con `call_tail` | 8, per 10 chiamate di coda |

Le 428 residue si distribuiscono così:

| Gruppo | Funzioni | Blocco reale |
|---|---:|---|
| Helper leaf puri | 2 | vettori e confini |
| Chiamate dirette | 108 | 641 archi interni e 418 esterni |
| Dati globali/vftable | 78 | tabelle e costanti dal binario |
| Chiamate indirette/virtuali | 96 | vtable e modello oggetto |
| UI/Win32/COM | 133 | handle, messaggi, `HRESULT` |
| Funzioni grandi | 11 | scomposizione e traccia |

Questi gruppi non sono separazioni burocratiche: sono dipendenze reali. Una
funzione con chiamata indiretta non può essere dichiarata corretta senza la
vtable; una funzione con tabella globale non può essere riempita con zeri
“probabili”; una funzione Win32 non può essere verificata senza un adapter
headless. Per questo l’onda unica copre tutte le 500, ma porta a `compila` solo
le 72 che hanno già una prova.

## Verifiche eseguite

- 72/72 funzioni `compila` hanno un’annotazione `inv7:ADDR` nel sorgente.
- 500/500 funzioni hanno un `fn_<ADDR>` in `generated.rs`.
- 500/500 hanno una riga nel corpus.
- 500/500 sono assegnate una sola volta nel piano.
- Suite principale: **517 passati, 0 falliti, 1 ignorato** (test di rete).
- Crate isolato: **7 passati, 0 falliti**.
- `git diff --check`: exit 0.
- `python -m py_compile` del generatore del piano: exit 0.

## Regola rispettata

Non è stato inventato alcun offset, tabella, vtable o stato. Le 428 funzioni
restano esplicitamente da correggere; il loro passaggio a `compila` richiede
la prova del gruppo corrispondente. `equivalenza provata` resta 0/500.

## File

- `PIANO_500.md` — piano dettagliato e criteri per gruppo.
- `PIANO_500.json` — assegnazione macchina delle 500 funzioni.
- `MAPPATURA.md` — mappa delle 43 funzioni del primo blocco.
- `ONDA_1_INV7.md` — dettaglio delle 18 funzioni dell’Onda 1.
- `../../src/translated/inv7_corretto_0002.rs` — modulo del primo blocco.
- `../../src/translated/inv7_onda1.rs` — modulo dell’Onda 1.
- `../../tools/functions_overrides.json` — stato `compila` verificato.
