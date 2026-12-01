# Audit visivo dei dialoghi

Il catalogo delle finestre originali contiene 676 risorse. Questo audit le apre
tutte dal menu vero del guscio, cattura il solo cliente della finestra e
verifica il cromo con misure automatiche più un controllo a vista delle tavole
di contatto. Non sostituisce i test di parità funzionale: certifica che ogni
finestra abbia il restyle Cifra e che nessuna mostri il vecchio beige o un
segnaposto del dump.

## Metodo

1. `.parity/dialog_steps.txt` contiene due tappe per ogni voce del catalogo:
   `cmdq:9000+indice` apre la finestra, `cropcapq:x,y,w,h,nome` cattura il
   ritaglio certificato dal client della risorsa.
2. `tools/shell_pages.py` esegue le tappe sulla build debug:
   `cargo build --bin shell_native`, poi la galleria con archivio di prova.
3. `tools/dialog_audit.py` legge `.parity/dialog_audit_meta.json` e ogni PNG,
   scrive `screenshots/dialoghi_audit/audit.json` e 34 tavole da 20 finestre in
   `screenshots/dialoghi_audit/sheets/`.
4. Le tavole sono state ispezionate una per una (1–34), non a campione.

Comando della galleria:

```bash
PYTHONIOENCODING=utf-8 MONEY_TODAY=2026-11-16 \
  python tools/shell_pages.py \
  --exe=target/debug/shell_native.exe \
  --home=target-gnu/dialoghi_audit \
  --out=screenshots/dialoghi_audit \
  --steps-file=.parity/dialog_steps.txt
python tools/dialog_audit.py
```

Su Windows conviene chiudere una shell rimasta aperta prima della build:
`taskkill //IM shell_native.exe //F`.

## Esito

| Controllo | Risultato |
|---|---|
| Finestre catturate | 676 / 676 |
| Pixel del beige storico (`#CDD9DD`, `#EFF7F7`) | 0 |
| Finestre con pixel di beige | 0 |
| Finestre con accento Cifra | 673 |
| Finestre senza inchiostro scuro | 2 |
| Dimensioni degeneri | 3 |
| Tavole di contatto | 34 |
| Errori di cattura o dimensione | 0 |

I colori del vecchio cromo sono cercati in modo esatto, non per somiglianza: il
fondo freddo e le superfici nuove non vengono contati come beige. L'accento è
la famiglia `#0E7490`, `#0B5A70`, `#67C5D8`; il conteggio serve a distinguere
una finestra ridisegnata da una striscia vuota.

## Eccezioni note

- **Indice 39, `mnyob99:3511`, 420×27**: striscia alta 27 px, senza corpo del
  dialogo né titolo. Conserva superficie e bordo, ma non c'è spazio per altro.
- **Indice 230, `mnyob99:12321`, «Finto», 13×41**: risorsa degenerata del dump,
  con 11 pixel di inchiostro in tutto. Il motore la apre e mostra il proprio
  stato vuoto; non è una finestra d'uso.
- **Indice 621, `planui:27029`, vuota, 1×28**: ritaglio largo 1 px nella
  tabella clienti originale. Non c'è superficie su cui disegnare il cromo.
- **Indici 354 e 360, `mnyob99:12470` e `12477`, 210×725**: strisce verticali
  senza barra del titolo; non hanno accento perché non sono finestre complete,
  ma mantengono superficie, testo e bordi freddi.
- **Due finestre sotto la soglia di inchiostro** (meno di 20 pixel scuri) sono
  le già citate 230 e 621: gli altri stati senza dati mostrano la didascalia o
  lo stato vuoto del motore, quindi conservano inchiostro.

## Segnaposto rimossi

Il dump contiene testi di sviluppo che il runtime Money risolveva. Il motore
non li mostra più come se fossero contenuto:

- marcatori `{{fnts=...}}`, `{{imes=...}}` e simili;
- `%s`, `%d`, `%1`–`%4`, sostituiti da `…` quando il valore è calcolato;
- nomi di controllo (`Static`, `Finto`, `Widget`, `Spin1`, `Button1`,
  `Button2`, `* ctl`, `* control`, `freq`);
- campi interamente `X`/`x`, che diventano vuoti;
- descrizioni fra parentesi quadre (`[College expenses for <name>]`), che
  diventano `…`: la casella o il radio restano leggibili, ma il testo inglese
  di sviluppo non viene spacciato per contenuto.

Le varianti sovrapposte dello stesso testo o dello stesso campo vengono
soppresse: per le etichette resta la più piccola, per i campi il primo, per
radio e caselle la variante compatta che non invade i campi a destra.

## Cosa non dimostra

L'audit è visivo e strutturale. Non prova che ogni campo del dump sia cablato
all'archivio: le finestre del catalogo restano in sola visualizzazione, con la
conferma spenta e la spiegazione nel piè di pagina. La parità funzionale delle
procedure reali è coperta dai test del guscio (`cargo test --lib`).

## File

- `screenshots/dialoghi_audit/audit.json` — esito macchina, una riga per
  finestra con indice, modulo, id, titolo, dimensione, hash, pixel di beige,
  inchiostro e accento.
- `screenshots/dialoghi_audit/sheets/sheet_01.png` … `sheet_34.png` — tavole di
  contatto.
- `screenshots/dialoghi_audit/d000_*.png` … `d675_*.png` — le 676 catture.
- `screenshots/cifra_final/` — una selezione per la documentazione del
  prodotto.
