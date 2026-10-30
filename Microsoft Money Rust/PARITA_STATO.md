# Stato della parità — 30/10/2026

Questo foglio registra che cosa è misurato oggi, che cosa resta e perché.
I numeri vengono da `python tools/parity.py`, non sono copiati a mano; la
tabella completa sta in [PARITA_MISURATA.md](PARITA_MISURATA.md).

## Cosa è cambiato in questo passaggio

- La suite gira e passa su **entrambi** i sistemi: `cargo test` verde su
  `windows-latest` e su `ubuntu-latest` (workflow `.github/workflows/ci.yml`).
  Per arrivarci i quattro binari Win32 (`setup`, `shell_native`, `dlg_native`,
  `text_metrics`) non sono più crate `#![cfg(windows)]` senza `main`: su Linux
  resta un `main` che spiega perché non parte.
- Le catture del guscio sono state rifatte con il binario corrente
  (`target/debug/shell_native.exe`, toolchain GNU) su un'importazione **fresca**
  di `.parity/reference.mny`, non sulla home di lavoro accumulata dalle prove.

## Il cancello

```
python tools/parity.py --max 0 --no-report   →  exit 1
```

Il cancello resta **rosso**: 19 pagine su 21 sono sotto l'1% (la peggiore delle
19 è `home` a 0,03%), due sono sopra. Finché resta rosso la replica non è al
100% e non va dichiarata tale.

## I due divari sopra soglia

### `fatturazione` — 28.377 px (2,88%): è testo, non disegno

La mappa del diff colora di rosso ogni riga di testo e i filetti, ma il
confronto dei colori dice altro: i pixel **pieni** dei glifi hanno lo stesso
identico valore nelle due catture — (75,90,138) per le intestazioni, (0,0,0)
per i collegamenti, con lo stesso numero di pixel — e cambiano solo le
**sfumature** dei bordi, di 1–5 unità per canale. Righe, colonne, filetti,
icone e barre laterali cadono nello stesso punto: non c'è una parte di pagina
mancante né un dato sbagliato.

La causa è il raster del testo: la pagina dell'originale è un documento HTML
dentro Money, disegnato dal motore HTML con una correzione di gamma del
ClearType diversa da quella che GDI applica a `TextOut`. Lo stesso Tahoma,
alla stessa posizione, esce con le frange leggermente diverse. Sulla Panoramica
e su Conti, che l'originale disegna in modo nativo, lo stesso testo combacia
invece al pixel: la prova che il font e le coordinate sono giusti è lì.

Per portare la pagina a zero bisogna riprodurre la sfumatura del motore HTML,
non spostare niente. Dipingere la pagina su una tela fuori schermo non cambia
il risultato (misurato: 28.384 px, cioè nulla).

### `investimenti_portafoglio` — 16.823 px (1,71%): sono i dati

Qui il divario non è pittura. Con un'importazione fresca dello stesso archivio
certificato il guscio mostra numeri diversi dall'originale:

| Voce | Originale | Guscio |
|---|---|---|
| Ultimo prezzo SPXS.MI | 13,878 | 13,900 |
| Ultimo prezzo CSSPX.MI | 744,870 | 745,990 |
| Valore mercato SPXS.MI | 999,22 | 1.000,80 |
| Valore mercato CSSPX.MI | 16.387,14 | 16.411,78 |
| Guadagno SPXS.MI | 61,71 | 1,44 |
| Guadagno CSSPX.MI | 4.460,02 | 24,64 |
| Totale generale | 17.386,36 | 17.412,58 |
| Rendita anno data odierna | +24% | 0% |

Nel database importato la security ha `price=74599` (745,99) e
`prev_close=74487` (744,87): l'originale mostra come «Ultimo prezzo» il
prezzo di chiusura precedente, e i due valori non coincidono con quelli letti
dall'archivio. Il guadagno quasi nullo dice che il costo di carico non arriva
all'importazione come nell'originale. Sono difetti del motore investimenti
(importazione quotazioni e costo dei lotti), non della pagina: vanno corretti
prima di potare altri pixel.

## Che cosa manca per il 100%

Funzioni:
- la vista **Personalizzata** della Panoramica disegna ancora l'impaginazione
  della Completa;
- dei 66 rendiconti del selettore solo una parte apre un rendiconto vero, gli
  altri mostrano l'avviso «non riprodotto» (stato per voce in
  [RENDICONTI_GUSCIO.md](RENDICONTI_GUSCIO.md));
- i comandi locali dei menu e le finestre del catalogo non sono tutti cablati
  (matrice in [PIANO_1_1.md](PIANO_1_1.md): 527 firme, 18 fra scheletro e
  cablate, 509 non iniziate).

Disegno: `fatturazione` e `investimenti_portafoglio` come sopra; le altre 19
pagine sono sotto l'1% ma nessuna è a zero.

Calcoli e sincronizzazione: quotazioni e costo di carico degli investimenti
(sopra); la sincronizzazione dei prezzi ha una prova registrata offline e una
prova di rete che va rifatta alla prossima occasione
([QUOTAZIONI_SYNC.md](QUOTAZIONI_SYNC.md)).

## Come si rifà la misura

```bash
cargo +stable-x86_64-pc-windows-gnu build --bin shell_native
MONEY2000RUST_HOME=target-gnu/fresh_home ./target/debug/microsoft-money-rust.exe --import-mny .parity/reference.mny
python tools/shell_pages.py --exe=target/debug/shell_native.exe --home=target-gnu/fresh_home cmd:4210 cap:p_fatturazione
python tools/parity.py
python tools/parity.py --max 0 --no-report
```
