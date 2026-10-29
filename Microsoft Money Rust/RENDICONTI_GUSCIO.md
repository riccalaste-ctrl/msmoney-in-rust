# I due rendiconti a periodo del guscio nativo (29/10/2026)

Le pagine **«Incassi e spese»** e **«Flusso di cassa mensile»** del guscio
nativo erano vuote: il ramo `Body::Period` di `src/ui/shell/rendiconti.rs`
scriveva solo la riga del periodo. Ora leggono i rendiconti da
`src/engine/reports.rs` e mostrano gli stessi numeri che l'originale mostra
sull'archivio di riferimento.

I valori attesi sono quelli trascritti in
[RENDICONTI_ORIGINALE.md](RENDICONTI_ORIGINALE.md), letti dalle catture
`orig_r_incassi-2026_07_personalizzato.png` e
`orig_r_flusso-2026_07_personalizzato.png`. Le catture del guscio sono in
[screenshots/shell/rendiconti_2026](screenshots/shell/rendiconti_2026).

## Cosa è cambiato

* `src/ui/shell/rendiconti.rs`: due corpi nuovi, `Body::IncomeStatement` e
  `Body::CashFlow`; `income_rows` costruisce le righe di «Incassi e spese»
  (categorie di primo livello, radici «non assegnato» per ultime, totali del
  motore), `flow_rows` le tre righe mensili e la colonna Totale.
* `src/engine/reports.rs`: `ReportRow` porta ora `category_id` (solo dato, non
  cambia alcun totale). Serve alla pagina per raggruppare le foglie sotto la
  categoria di primo livello, come fa l'originale: Alimentari + Ristorante →
  Alimentazione, Viaggi → Vacanze.
* I valori dell'originale sono in `dati_originale` (`#[cfg(test)]`): li usano
  sia il test del motore sia i due test del guscio, così non possono divergere.

Nessun calcolo è stato ricostruito nella pagina: gli importi delle voci e i
totali vengono da `reports::income_statement`; le colonne mensili e la colonna
Totale da `reports::cash_flow`.

## La prova sul guscio

Build GNU, senza installare:

```bash
cargo +stable-x86_64-pc-windows-gnu build --target-dir target-gnu --bins
```

Archivio isolato e importazione (la sorgente non viene mai aperta in
scrittura; il suo SHA-256 resta
`2923558af847b05e4e2c5c4ec143274f653e31836a41e519b0d89509aca1a591`):

```bash
rm -rf target-gnu/playtest_home && mkdir -p target-gnu/playtest_home
MONEY2000RUST_HOME="$PWD/target-gnu/playtest_home" \
  target-gnu/debug/microsoft-money-rust.exe --import-mny .parity/reference.mny
# valuta=EUR conti=5 categorie=108 operazioni=1063 titoli=55 posizioni=2
```

Il guscio è stato guidato come un utente, con
`tools/shell_pages.py` (finestra trovata per PID, clic veri, `PrintWindow`):
menu **Rendiconti** (`WM_COMMAND 4211`), riga del rendiconto nell'elenco,
**Vai a rendic./grafico**, poi la casella **Intervallo** fino ad **Anno
corrente** (01/01/2026–31/12/2026). Ogni passo ha la sua cattura:

| Passo | Cattura |
|---|---|
| Avvio | [00_home](screenshots/shell/rendiconti_2026/00_home.png) |
| Menu Rendiconti | [01_rendiconti](screenshots/shell/rendiconti_2026/01_rendiconti.png) |
| «Incassi e spese» scelto | [02_incassi_scelto](screenshots/shell/rendiconti_2026/02_incassi_scelto.png) |
| Aperto (Ultimi 30 giorni) | [03_incassi_aperto](screenshots/shell/rendiconti_2026/03_incassi_aperto.png) |
| Intervallo, sei clic | [1](screenshots/shell/rendiconti_2026/04_incassi_range_1.png) · [2](screenshots/shell/rendiconti_2026/04_incassi_range_2.png) · [3](screenshots/shell/rendiconti_2026/04_incassi_range_3.png) · [4](screenshots/shell/rendiconti_2026/04_incassi_range_4.png) · [5](screenshots/shell/rendiconti_2026/04_incassi_range_5.png) · [6](screenshots/shell/rendiconti_2026/04_incassi_range_6.png) |
| **Incassi 2026** | [05_incassi_2026](screenshots/shell/rendiconti_2026/05_incassi_2026.png) |
| Ritorno al selettore | [06_rendiconti](screenshots/shell/rendiconti_2026/06_rendiconti.png) |
| «Flusso di cassa mensile» scelto | [07_flusso_scelto](screenshots/shell/rendiconti_2026/07_flusso_scelto.png) |
| Aperto (Ultimi 12 mesi) | [08_flusso_aperto](screenshots/shell/rendiconti_2026/08_flusso_aperto.png) |
| Intervallo, sette clic | [1](screenshots/shell/rendiconti_2026/09_flusso_range_1.png) · [2](screenshots/shell/rendiconti_2026/09_flusso_range_2.png) · [3](screenshots/shell/rendiconti_2026/09_flusso_range_3.png) · [4](screenshots/shell/rendiconti_2026/09_flusso_range_4.png) · [5](screenshots/shell/rendiconti_2026/09_flusso_range_5.png) · [6](screenshots/shell/rendiconti_2026/09_flusso_range_6.png) · [7](screenshots/shell/rendiconti_2026/09_flusso_range_7.png) |
| **Flusso 2026** | [10_flusso_2026](screenshots/shell/rendiconti_2026/10_flusso_2026.png) |

Le catture misurano 1360×729: il guscio chiede 725 px di area cliente e
Windows aggiunge le quattro righe di tolleranza già descritte in
`window.rs`; il confronto con l'originale usa l'area comune 1360×725.

## I valori mostrati

### Incassi e spese — 01/01/2026–31/12/2026

| Voce | Guscio | Originale |
|---|---:|---:|
| assegno unico universale | 29,10 | 29,10 |
| Reddito - non assegnato | 4.109,06 | 4.109,06 |
| **Totale Categorie di reddito** | **4.138,16** | **4.138,16** |
| Alimentazione | 41,98 | 41,98 |
| giroconto | 20,00 | 20,00 |
| Vacanze | 18,10 | 18,10 |
| Spesa - non assegnato | 3.810,96 | 3.810,96 |
| **Totale Categorie di spesa** | **3.891,04** | **3.891,04** |
| **Totale generale** | **247,12** | **247,12** |

Le righe e i filetti coincidono con la cattura: periodo a 111, intestazione a
153 e filetto a 164, prima riga a 181, gruppi a 181/251, totali a 223/321/349,
filetti a 192/262/346. Le tre righe di dettaglio hanno origine 279/293/307:
il font regolare incide da un pixel sotto, quindi le bande sono 280/294/308
come nella cattura. Le colonne sono etichetta a 21 e importi appoggiati a 220.

### Flusso di cassa mensile — 01/01/2026–31/12/2026

| Mese | Reddito | Spese | Reddito meno spese |
|---|---:|---:|---:|
| 01/2026 | 148,70 | 121,67 | 27,03 |
| 02/2026 | 139,10 | 129,87 | 9,23 |
| 03/2026 | 122,50 | 202,22 | −79,72 |
| 04/2026 | 171,80 | 148,85 | 22,95 |
| 05/2026 | 548,20 | 286,51 | 261,69 |
| 06/2026 | 938,10 | 1.666,10 | −728,00 |
| 07/2026 | 1.424,00 | 698,40 | 725,60 |
| 08/2026 | 92,86 | 89,55 | 3,31 |
| 09/2026 | 489,60 | 152,09 | 337,51 |
| 10/2026 | 63,30 | 395,78 | −332,48 |
| 11/2026 | — | — | — |
| 12/2026 | — | — | — |
| **Totale** | **4.138,16** | **3.891,04** | **247,12** |

Novembre e dicembre non hanno operazioni e restano colonne vuote, come nella
cattura. Le intestazioni dei mesi sono a 153, le tre righe a 181/209/237, il
filetto sopra il netto a 230; il primo importo si appoggia a 237 con passo
76, il Totale a 1145.

## Differenze dichiarate

* Il flusso è la versione **compatta** richiesta da questo passo: tre righe
  (Reddito, Spese, Reddito meno spese) e la colonna Totale. L'originale, nella
  stessa pagina, mostra anche il dettaglio per categoria e sottocategoria; qui
  non è riprodotto.
* La casella dell'intervallo dice **«Anno corrente»**, mentre la cattura
  dell'originale fu fissata con «Date personalizz.»: le date mostrate
  (01/01/2026–31/12/2026) sono le stesse. Il modulo «Personalizza…» non è
  stato toccato.
* Con **«Tutte le date»** il flusso parte dal 1900 (le colonne sono vuote);
  l'originale su quell'intervallo non è stato catturato, quindi non è stato
  inventato un comportamento. «Incassi e spese» su «Tutte le date» mostra
  invece i totali dell'archivio e funziona.
* I caratteri sono Tahoma 11 come nel resto del guscio; l'originale usa il
  suo font, quindi alcune etichette sono larghe un pixel in più.

## Test

```bash
cargo test --lib ui::shell::rendiconti     # 10 passati
cargo test --lib engine::reports           # 4 passati
cargo test --lib                           # 254 passati, 1 ignorato
```

I due test nuovi del guscio sono
`incassi_e_spese_mostrano_i_totali_dell_originale` (righe, importi e quote
verticali) e `flusso_mensile_mostra_le_colonne_dell_originale` (dodici celle
per riga e Totale). Entrambi importano `.parity/reference.mny` in memoria e
leggono le costanti di `dati_originale`; il test del motore continua a
confrontare gli stessi totali con la stessa fonte. `.parity/reference.mny` non
è stato modificato.

## Il foglio condiviso

`rendiconti/tabella.rs` possiede una volta sola ciò che ogni pagina ripeteva:
la riga del filtro, la riga della data, le intestazioni di colonna, i filetti,
il passo delle righe, i gruppi con il loro subtotale e le righe di totale. Una
pagina è un `Foglio`: colonne (`titolo`, `x`, allineamento), righe (`Gruppo`,
`Valori`, `Subtotale`, `Fissa`), filetti e le misure verticali prese dalla sua
cattura. `disponibilita.rs` (Patrimonio netto e Saldo conti, stesso foglio),
`impegni.rs` (Scadenzario) e `investimenti.rs` (Valore portaf. per conto
investimenti) sono ora descrittori: le quote restano quelle misurate, scritte
accanto ai numeri che le usano.

## Stato delle voci (29/10/2026)

Tre stati, uno per voce:

* **misurato** — cliccato nel guscio e con una riga di `tools/parity.py` su un
  riferimento dello stesso archivio (`370e2284…`), catturato lo stesso giorno;
* **chiuso** — dipinto e verificato da un test o dalle costanti della cattura,
  senza una riga di parity (il motivo è nella tabella);
* **bloccato** — pagina dichiaratamente non riprodotta: la voce apre il suo
  avviso con il motivo, non una pagina inventata.

### Spese personali — 9 voci

| Voce | Stato | Riferimento / motivo |
|---|---|---|
| Destinazioni di spesa | misurato | `rendiconto_destinazioni` 0,24% |
| Suddivisione spese | chiuso | dipinta (grafico a barre), nessuna cattura |
| Flusso di cassa mensile | chiuso | cattura `orig_r_flusso-2026_07_personalizzato`; test `flusso_mensile_mostra_le_colonne_dell_originale`; l'intervallo della cattura è «Date personalizz.», il guscio apre «Anno corrente» sulle stesse date |
| Spese suddivise per categoria | misurato | `rendiconto_categorie` 0,51% |
| Spese suddivise per beneficiario | chiuso | dipinta, nessuna cattura |
| Operazioni conto | chiuso | dipinta, nessuna cattura |
| Incassi e spese | chiuso | cattura `orig_r_incassi-2026_07_personalizzato`; test `incassi_e_spese_mostrano_i_totali_dell_originale`; stesso scarto di intervallo |
| Budget personale | chiuso | dipinta, nessuna cattura |
| Scostamenti dal budget | chiuso | dipinta, nessuna cattura |

### Disponibilità — 5 voci

| Voce | Stato | Riferimento / motivo |
|---|---|---|
| Patrimonio netto | misurato | `rendiconto_patrimonio` 0,08% (`orig_r_patrimonio-20261231-conti-frozen_07_personalizzato`) |
| Patrimonio netto nel tempo | bloccato | l'originale disegna un grafico a dodici colonne, non una tabella: fuori dal foglio condiviso (cattura `orig_r_patrimonio-tempo-2026_07_personalizzato.png`) |
| Saldo conti | misurato | `rendiconto_saldo` 0,08% (`orig_r_saldo-2026_07_personalizzato`), stesso foglio di Patrimonio netto |
| Andamento storico del conto | bloccato | nessuna cattura dell'originale |
| Dettagli conto | bloccato | la cattura non si apre nella finestra del client: il dialogo delle date non compare, il riferimento non è valido |

### Impegni di spesa — 5 voci

| Voce | Stato | Riferimento / motivo |
|---|---|---|
| Scadenzario | misurato | `rendiconto_scadenzario` 0,12% (`orig_r_scadenzario-2026_07_personalizzato`) |
| Scadenze del mese | bloccato | nessuna cattura dell'originale |
| Situazione carte di credito | bloccato | nessuna cattura dell'originale |
| Condizioni prestiti | bloccato | nessuna cattura dell'originale |
| Rateizzazione prestiti | bloccato | nessuna cattura dell'originale |

### Investimenti — 9 voci

| Voce | Stato | Riferimento / motivo |
|---|---|---|
| Valore portaf. per conto investimenti | misurato | `rendiconto_investimenti` 0,15% (`orig_r_valore_conto-2026_07_personalizzato`) |
| Valore portaf. per tipo di investimento | bloccato | nessuna cattura dell'originale |
| Rendimento per conto investimenti | bloccato | nessuna cattura dell'originale |
| Rendimento per tipo di investimento | bloccato | nessuna cattura dell'originale |
| Andamento storico del prezzo | bloccato | nessuna cattura dell'originale |
| Operazioni di investimento | bloccato | nessuna cattura dell'originale |
| Verifica allocazione attività | bloccato | nessuna cattura dell'originale |
| Riepilogo investimenti | bloccato | nessuna cattura dell'originale |
| Rendimento obbligazioni | bloccato | nessuna cattura dell'originale |

### Imposte — 6 voci

Tutte **bloccate** dallo stesso motivo, documentato: l'originale apre questi
rendiconti in una finestra di riepilogo HTML, fuori dall'area cliente, con
caratteri di 28 px (data a 233, intestazioni a 389, filetto a 428, totale a
493). La cattura di «Operazioni inerenti le imposte» esiste
(`orig_r_imposte_operazioni-2026_07_personalizzato.png`), la tipografia del
guscio non ha quella misura. Voci: Operazioni inerenti le imposte, Guadagni da
capitale, Interesse prestito rateale, Rendiconto fiscale, Imposta valore
aggiunto per aliquota, Imposta valore aggiunto per categoria.

### Rendiconti mensili — 32 voci

Tutte **bloccate**: il rendiconto del mese si apre nello stesso riepilogo HTML
e la cattura del 29/10 chiamata «mensile» riprende invece «Operazioni inerenti
le imposte», quindi non è un riferimento valido.

### Preferiti — nessuna voce

Elenco vuoto, dipinto come nella cattura: riga `rendiconti_preferiti` 0,14%.

### Conto

Sei voci misurate, sette chiuse, cinquantatré bloccate su 66. Le sei righe di
parity sono `rendiconto_destinazioni`, `rendiconto_categorie`,
`rendiconto_patrimonio`, `rendiconto_saldo`, `rendiconto_scadenzario`,
`rendiconto_investimenti`.

## Playtest del 29/10

Un difetto visto aprendo i rendiconti a mano: con un rendiconto aperto, il
comando di area «Rendiconti» della barra laterale non faceva niente, perché
`navigate` esce quando la pagina è già quella. Chi legge un rendiconto e clicca
l'area si aspetta il selettore: adesso `Act::Go(Page::Reports)` chiude il
rendiconto aperto (e riporta lo scorrimento in cima) anche quando l'area è già
attiva. Verificato cliccando: dopo `cmd:4211` la cattura è identica al selettore
già misurato (`p_rendiconti_disponibilita`, zero pixel di differenza).

Le cinque righe dei rendiconti sono state rimisurate sul binario finale, con le
catture rifatte oggi dall'archivio congelato: 1.565 / 794 / 794 / 1.155 /
1.446 px, gli stessi numeri di prima del foglio condiviso, cioè il passaggio a
`tabella.rs` non ha spostato niente. `cargo test --lib`: 254 passati, 1
ignorato.

Le catture di questo passaggio sono state prese **oggi** dall'archivio
congelato con `python tools/orig_reports.py harvest <voce> --tag <nome>`
(`patrimonio --radio Conti`, `saldo`, `patrimonio_tempo`, `dettagli`): copia
usa e getta in `%TEMP%`, `.parity/reference.mny` intatto, sha256 `370e2284…`
nei manifest. Di ogni serie resta la cattura di stato finale e il suo manifest;
i passi intermedi sono stati rimossi.
