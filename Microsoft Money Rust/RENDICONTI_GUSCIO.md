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

## Disponibilità chiusa (03/11/2026)

Le tre voci del gruppo che restavano dietro l'avviso «non riprodotto»
aprono ora un rendiconto vero, con i dati dell'archivio importato. Il
gruppo non ha più nessuna voce bloccata: cinque su cinque.

| Voce | Pagina | Dati |
|---|---|---|
| Patrimonio netto | foglio dei conti (già misurato) | `reports::net_worth_at` |
| Patrimonio netto nel tempo | grafico a una colonna per mese | `reports::net_worth_at` alla fine di ogni mese |
| Saldo conti | foglio dei conti (già misurato) | `reports::net_worth_at` |
| Andamento storico del conto | foglio: saldo iniziale, entrate, uscite, saldo finale | `reports::account_flows` |
| Dettagli conto | foglio: conto, tipo, saldo | `reports::net_worth_at` |

Un solo proprietario dei saldi: `AccountKind::enters_net_worth` dentro
`net_worth_at` e dentro `account_flows`, quindi il conto investimenti
resta fuori da tutte e cinque le pagine e i totali non possono
contraddirsi. `account_flows` legge il saldo del giorno prima di `from`,
le entrate e le uscite del periodo: apertura + entrate − uscite = saldo
finale, e il saldo finale di ogni conto è quello che il patrimonio elenca
alla stessa data.

Il grafico «Patrimonio netto nel tempo» usa l'istogramma condiviso di
`rendiconti.rs` (`istogramma`, estratto da «Suddivisione spese»), con sette
intervalli sull'asse come la cattura `orig_r_patrimonio-tempo-2026_07_personalizzato`
(0…1.400 con passo 200), le etichette dei mesi sotto le barre e la legenda
«Patrimonio netto». Le altezze coincidono con le colonne della cattura:
gennaio 781,21, giugno 267,36, settembre 1.333,78, dicembre 1.001,30.

La cattura mostra anche la casella **Intervallo** in fondo alla pagina, che
il guscio non disegnava: senza di essa il grafico restava fermo su «Anno
data odierna» e non poteva raggiungere le dodici colonne del riferimento.
Ora il grafico e «Andamento storico del conto» la mostrano (sono rendiconti a
periodo) e il clic gira sugli stessi otto intervalli del resto dell'area:
con «Anno corrente» il grafico ha le dodici colonne 01/2026…12/2026 della
cattura. I due rendiconti «in data» (Patrimonio netto, Saldo conti, Dettagli
conto) restano senza, come la cattura del patrimonio.

Dove non c'era una cattura valida (Andamento storico del conto; Dettagli
conto, la cui cattura del 29/10 non si apre nella finestra del client) la
pagina usa il foglio del gruppo con le sue misure, non una pagina
disegnata a intuito: nessuna riga di parity è stata aggiunta e nessun
riferimento è stato ricatturato in questo passaggio.

Percorso provato nel guscio su un'importazione fresca di
`.parity/reference.mny` (`target-gnu/disp_home`), con cattura a ogni passo:

| Passo | Cattura |
|---|---|
| Gruppo «Disponibilità» nel selettore | [01_selettore_disponibilita](screenshots/shell/rendiconti_disponibilita/01_selettore_disponibilita.png) |
| «Patrimonio netto nel tempo» aperto | [02_patrimonio_tempo](screenshots/shell/rendiconti_disponibilita/02_patrimonio_tempo.png) |
| Intervallo, tre clic fino ad «Anno corrente» | [1](screenshots/shell/rendiconti_disponibilita/02a_intervallo_1.png) · [2](screenshots/shell/rendiconti_disponibilita/02b_intervallo_2.png) · [3](screenshots/shell/rendiconti_disponibilita/02c_intervallo_3.png) |
| «Andamento storico del conto» aperto | [03_andamento_conti](screenshots/shell/rendiconti_disponibilita/03_andamento_conti.png) |
| «Dettagli conto» aperto | [04_dettagli_conto](screenshots/shell/rendiconti_disponibilita/04_dettagli_conto.png) |

```bash
cargo +stable-x86_64-pc-windows-gnu build --target-dir target-gnu --bin shell_native
rm -rf target-gnu/disp_home && mkdir -p target-gnu/disp_home
MONEY2000RUST_HOME="$PWD/target-gnu/disp_home" \
  target-gnu/debug/microsoft-money-rust.exe --import-mny .parity/reference.mny
python tools/shell_pages.py --home=target-gnu/disp_home \
  --out=screenshots/shell/rendiconti_disponibilita \
  cmd:4211 click:70,103 cap:01_selettore_disponibilita \
  click:250,146 click:208,708 click:1100,708 cap:02a_intervallo_1 \
  click:1100,708 cap:02b_intervallo_2 click:1100,708 cap:02c_intervallo_3 \
  cap:02_patrimonio_tempo \
  click:1283,43 click:250,226 click:208,708 cap:03_andamento_conti \
  click:1283,43 click:250,266 click:208,708 cap:04_dettagli_conto
```

Due difetti visti guidando il guscio, entrambi corretti: `python
tools/shell_pages.py` usava le righe a 146/186/226 pensando che l'elenco
partisse da 106 (parte da 86, quindi i centri sono 106/146/186/226/266) e
la prima cattura di «Andamento» mostrava «Saldo conti»; e il grafico
apriva l'asse a 3.000 perché `nice_step` con sei intervalli arrotondava a
500 — la cattura ne ha sette, e con sette il passo è 200 e la cima 1.400.

Test aggiunti (tutti verdi):

* `disponibilita::tests::ogni_voce_del_gruppo_ha_la_sua_pagina` — le
  cinque voci hanno una pagina, fuori catalogo nessuna;
* `il_patrimonio_nel_tempo_ha_una_colonna_per_mese` — etichette dei mesi,
  ultima colonna 1.001,30 e altezze della cattura;
* `l_andamento_dei_conti_chiude_sui_saldi_del_patrimonio`;
* `i_dettagli_dei_conti_elencano_tipo_e_saldo`;
* `reports::tests::i_saldi_per_conto_tornano_con_il_patrimonio` e
  `il_saldo_iniziale_e_quello_del_giorno_prima` (motore).

## Rendiconti mensili chiusi (03/11/2026)

Le trentadue voci di «Rendiconti mensili» aprono ora il conto economico del
mese: è lo stesso foglio di «Incassi e spese» (`income_statement_sheet`) con
il periodo del mese, non una nuova impaginazione. Nessuna voce apre più
l'avviso.

Un solo proprietario del riferimento mensile: `gruppi::mese(voce, oggi)` dice
quale mese è una voce, e `gruppi::intervallo_mese` ne ricava il periodo — dal
primo giorno del mese al suo ultimo; per il mese in corso fino a oggi, così
non entrano operazioni che l'archivio non ha ancora. Il titolo della fascia
(`gruppi::titolo`) e la pagina leggono dalla stessa funzione, quindi non
possono indicare due mesi diversi. L'intervallo scelto nella casella non
entra in questa famiglia: la voce *è* il mese.

I totali del mese sono quelli che l'originale mostra nella colonna del mese di
«Flusso di cassa mensile» ([RENDICONTI_ORIGINALE.md](RENDICONTI_ORIGINALE.md)):
giugno 2026 938,10 / 1.666,10 / −728,00; luglio 1.424,00 / 698,40 / 725,60;
febbraio 139,10 / 129,87 / 9,23; novembre 2026 (in corso) 0,00. Non è un
confronto con il guscio: sono le cifre della cattura, e il test
`i_totali_del_rendiconto_mensile_sono_quelli_dell_originale` le fissa
sull'archivio importato.

Percorso provato nel guscio su un'importazione fresca di
`.parity/reference.mny` (`target-gnu/mens_home`), con cattura a ogni passo:

| Passo | Cattura |
|---|---|
| Gruppo «Rendiconti mensili» nel selettore | [01_selettore_mensili](screenshots/shell/rendiconti_mensili/01_selettore_mensili.png) |
| «Rendiconto relativo a novembre 2026 (in corso)» | [02_novembre_2026](screenshots/shell/rendiconti_mensili/02_novembre_2026.png) |
| «Rendiconto relativo a luglio 2026» | [03_luglio_2026](screenshots/shell/rendiconti_mensili/03_luglio_2026.png) |
| «Rendiconto relativo a giugno 2026» | [04_giugno_2026](screenshots/shell/rendiconti_mensili/04_giugno_2026.png) |
| «Rendiconto relativo a febbraio 2026» | [05_febbraio_2026](screenshots/shell/rendiconti_mensili/05_febbraio_2026.png) |

```bash
rm -rf target-gnu/mens_home && mkdir -p target-gnu/mens_home
MONEY2000RUST_HOME="$PWD/target-gnu/mens_home" \
  target-gnu/debug/microsoft-money-rust.exe --import-mny .parity/reference.mny
python tools/shell_pages.py --home=target-gnu/mens_home \
  --out=screenshots/shell/rendiconti_mensili \
  cmd:4211 click:70,186 cap:01_selettore_mensili \
  click:250,94 click:208,708 cap:02_novembre_2026 \
  click:1283,43 click:250,158 click:208,708 cap:03_luglio_2026 \
  click:1283,43 click:250,174 click:208,708 cap:04_giugno_2026 \
  click:1283,43 click:250,238 click:208,708 cap:05_febbraio_2026
```

Le righe dell'elenco sono alte 16 px: i centri sono 94 + 16·i (94, 110, 126,
142, 158 …), e la voce 0 è il mese in corso. Un primo giro di catture era stato nominato coi
mesi sbagliati (ottobre invece di novembre): è stato rifatto, non corretto a
mano nei documenti.

Test aggiunti (tutti verdi):

* `ogni_rendiconto_mensile_apre_il_mese_della_sua_voce` — tutte e 32 le voci,
  il periodo è quello di `gruppi::mese`, il mese in corso finisce oggi;
* `i_totali_del_rendiconto_mensile_sono_quelli_dell_originale`;
* `il_mese_precedente_attraversa_l_anno` — il 15 gennaio la voce 1 è dicembre;
* `un_mese_senza_operazioni_e_un_rendiconto_vuoto` — archivio vuoto: totali a
  zero, nessuna riga, nessun errore.

La cattura del 29/10 chiamata «mensile» riprende invece «Operazioni inerenti
le imposte»: non è un riferimento valido, quindi queste voci non hanno una
riga di parity e restano **chiuse**, non misurate. Non è stato ricatturato
nulla.

## Stato delle voci (29/10/2026, aggiornato al 03/11/2026)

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
| Patrimonio netto nel tempo | chiuso | grafico condiviso, una colonna per mese; cattura `orig_r_patrimonio-tempo-2026_07_personalizzato` per asse, colonne e legenda; test `il_patrimonio_nel_tempo_ha_una_colonna_per_mese` |
| Saldo conti | misurato | `rendiconto_saldo` 0,08% (`orig_r_saldo-2026_07_personalizzato`), stesso foglio di Patrimonio netto |
| Andamento storico del conto | chiuso | foglio dei conti con saldo iniziale, entrate, uscite e saldo finale da `reports::account_flows`; nessuna cattura, quindi nessuna riga di parity: il disegno è quello del gruppo; test `l_andamento_dei_conti_chiude_sui_saldi_del_patrimonio` |
| Dettagli conto | chiuso | foglio dei conti con tipo e saldo da `reports::net_worth_at`; la cattura del 29/10 non si apre nella finestra del client, non è un riferimento; test `i_dettagli_dei_conti_elencano_tipo_e_saldo` |

### Impegni di spesa — 5 voci

| Voce | Stato | Riferimento / motivo |
|---|---|---|
| Scadenzario | misurato | `rendiconto_scadenzario` 0,12% (`orig_r_scadenzario-2026_07_personalizzato`) |
| Scadenze del mese | chiuso | foglio del gruppo con le scadenze del mese corrente da `shell.scheduled`; nessuna cattura, quindi nessuna riga di parity. L'archivio certificato non ha scadenze (0), quindi la pagina apre intestazione e intervallo senza righe; test `le_scadenze_del_mese_sono_quelle_del_mese_con_il_totale`, `il_confine_del_mese_e_l_ultimo_giorno` |
| Situazione carte di credito | chiuso | foglio del gruppo con una riga per conto carta da `reports::net_worth_at`; nessuna cattura. L'archivio certificato non ha carte di credito (0), quindi la pagina apre la sola intestazione; test `le_carte_sono_i_conti_carta_con_il_loro_saldo` |
| Condizioni prestiti | chiuso | foglio del gruppo con capitale, tasso e rate da `Db::loan_terms`; nessuna cattura. L'archivio certificato non ha prestiti (0); test `le_condizioni_del_prestito_sono_capitale_tasso_e_rate` |
| Rateizzazione prestiti | chiuso | foglio del gruppo con il piano di `Db::loan_plan`; nessuna cattura. L'archivio certificato non ha prestiti (0); test `la_rateizzazione_elenca_il_piano_del_motore` |

### Investimenti — 9 voci

| Voce | Stato | Riferimento / motivo |
|---|---|---|
| Valore portaf. per conto investimenti | misurato | `rendiconto_investimenti` 0,15% (`orig_r_valore_conto-2026_07_personalizzato`) |
| Valore portaf. per tipo di investimento | chiuso | foglio del gruppo su `portfolio_view::groups` per tipo; nessuna cattura. Nel guscio: due titoli di tipo «fondo», 16.387,14 + 999,22, subtotale 17.386,36; test `il_valore_per_tipo_ha_un_subtotale_per_tipo` |
| Rendimento per conto investimenti | chiuso | foglio del gruppo con valore, guadagno e rendimento per conto; nessuna cattura. Nel guscio: Fineco Investimenti 17.386,36 / 4.521,73 / 35,15%; test `il_rendimento_per_conto_somma_i_gruppi_sul_costo` |
| Rendimento per tipo di investimento | chiuso | stesso foglio raggruppato per tipo; nel guscio una riga «fondo» con gli stessi totali del conto |
| Andamento storico del prezzo | chiuso | prezzo di carico per azione (`costo / quote`), chiusura dell'anno prima e ultimo prezzo; nessuna cattura. Nel guscio: CSSPX.MI 542,14 → 744,870, SPXS.MI 13,02 → 13,878; test `il_prezzo_di_carico_e_per_azione` |
| Operazioni di investimento | chiuso | foglio del gruppo sui movimenti di `Db::investment_transactions`; nel guscio 5 acquisti dal 07/06/2024 al 04/06/2026, totale 12.864,63; test `le_operazioni_sono_ordinate_e_sommate` |
| Verifica allocazione attività | chiuso | quota di ogni tipo sul valore del portafoglio; nel guscio un solo tipo, 100,00%; test `l_allocazione_e_la_quota_di_ogni_tipo` |
| Riepilogo investimenti | chiuso | una riga per posizione con costo, valore e guadagno; nel guscio costo 12.864,63, valore 17.386,36, guadagno 4.521,73; test `il_riepilogo_somma_costo_valore_e_guadagno` |
| Rendimento obbligazioni | chiuso | foglio del gruppo filtrato per tipo obbligazionario; l'archivio certificato non ha obbligazioni, quindi la pagina apre la sola intestazione; test `le_obbligazioni_sono_solo_i_titoli_obbligazionari` |

### Imposte — 6 voci

Tutte **chiuse** (03/11/2026). L'originale le rende come riepilogo HTML con
Tahoma 41 (37 px d'inchiostro, misurati sulla cattura): intervallo a 233,
intestazioni a 389, filetto a 428, «Totale generale» a 493, margine a 68. La
misura è un parametro del foglio (`Misure::testata`, `Misure::corpo`,
`Misure::margine`, `Misure::filetto_sinistra`), non una seconda copia del
disegno; `rendiconti/imposte.rs` fornisce solo colonne e righe.

| Voce | Fonte |
|---|---|
| Operazioni inerenti le imposte | operazioni del periodo nel ramo di categorie «Imposte», con numero, data, beneficiario, nota e importo |
| Guadagni da capitale | plusvalenze realizzate nel periodo da `investments::book`, con titolo, quote, ricavo, costo e guadagno |
| Interesse prestito rateale | quote interessi delle rate scadute nel periodo da `Db::loan_plan` |
| Rendiconto fiscale | le stesse quote fiscali raggruppate per categoria, con il numero di operazioni |
| Imposta valore aggiunto per aliquota | `invoices::vat_rows`: aliquota, registro (vendite/acquisti), imponibile e IVA, note di credito in storno |
| Imposta valore aggiunto per categoria | `invoices::vat_by_party`: imponibile e IVA per cliente o fornitore (la nostra fattura non ha una categoria di riga; il soggetto è l'unica dimensione che l'archivio porta, ed è dichiarata nell'intestazione) |

L'archivio certificato non ha operazioni nel ramo Imposte, plusvalenze nel
2026, prestiti né fatture: tutte e sei le voci aprono intestazione, intervallo
e «Totale generale» 0,00 senza righe inventate. Il calcolo è bloccato dai test
con dati costruiti (7 test, più 2 del motore IVA).

### Rendiconti mensili — 32 voci

Tutte **chiuse**: ogni voce apre il conto economico del suo mese, con il
periodo di `gruppi::intervallo_mese` e i totali dell'originale (sezione
«Rendiconti mensili chiusi»). Nessuna ha una riga di parity: la cattura del
29/10 chiamata «mensile» riprende invece «Operazioni inerenti le imposte»,
quindi non è un riferimento valido.

### Preferiti — nessuna voce

Elenco vuoto, dipinto come nella cattura: riga `rendiconti_preferiti` 0,14%.

### Conto

Sei voci misurate, sessanta chiuse, **zero bloccate su 66**: nessuna voce del
selettore apre più l'avviso «non riprodotto». Le sei righe di parity sono
`rendiconto_destinazioni`, `rendiconto_categorie`, `rendiconto_patrimonio`,
`rendiconto_saldo`, `rendiconto_scadenzario`, `rendiconto_investimenti`; le
altre sessanta sono chiuse dal foglio del gruppo, con la prova nel test o
nella cattura indicata.

## Impegni e Investimenti chiusi (03/11/2026)

Dodici voci che aprivano l'avviso ora disegnano il rendiconto vero, tutte sullo
stesso foglio di `rendiconti/tabella.rs` e sulle fonti che il progetto già
possiede: il portafoglio (`portfolio_view::groups`, `HoldingView`), i movimenti
di `Db::investment_transactions`, il patrimonio di `reports::net_worth_at`, le
scadenze di `Shell::scheduled` e i prestiti di `Db::loan_terms` / `loan_plan`.
Nessun calcolo è stato riscritto nella pagina; nessuna quota nuova: le voci
senza cattura usano la banda della famiglia (data a 124, testata a 181, filetto
a 192, prima riga a 209) e le loro colonne.

Cosa mostra il guscio sull'archivio certificato (importazione fresca, clic
reali, catture in [screenshots/shell/rendiconti_investimenti](screenshots/shell/rendiconti_investimenti)
e [screenshots/shell/rendiconti_impegni](screenshots/shell/rendiconti_impegni)):

| Voce | Righe dal guscio |
|---|---|
| Valore portaf. per tipo | 16.387,14 + 999,22 = 17.386,36 |
| Rendimento per conto / tipo | 17.386,36 / 4.521,73 / 35,15% |
| Andamento storico del prezzo | carichi 542,14 e 13,02; ultimi 744,870 e 13,878 |
| Operazioni di investimento | 5 righe, totale 12.864,63 |
| Verifica allocazione | 100,00% su un solo tipo |
| Riepilogo investimenti | costo 12.864,63, valore 17.386,36, guadagno 4.521,73 |
| Scadenze del mese / Carte / Condizioni prestiti / Rateizzazione | nessuna riga: l'archivio non ha scadenze, carte né prestiti (0 nei tre archivi) |

Le quattro voci di «Impegni» restano quindi verificate come pagina, non come
numeri: la fonte è vuota e il guscio non inventa righe. Il calcolo delle righe è
bloccato dai test con dati costruiti (scadenze, carta, prestito con piano di
12 rate).

```bash
cargo test --lib                      # 303 passati, 1 ignorato
cargo test --all-targets              # verde, 2 test d'integrazione
python tools/parity.py --no-report    # exit 1: nessuna pagina misurata cambia
```

Il percorso nel guscio, con le catture a ogni passo:

```bash
rm -rf target-gnu/imp_home && mkdir -p target-gnu/imp_home
MONEY2000RUST_HOME="$PWD/target-gnu/imp_home" \
  target-gnu/debug/microsoft-money-rust.exe --import-mny .parity/reference.mny
python tools/shell_pages.py --home=target-gnu/imp_home \
  --out=screenshots/shell/rendiconti_impegni cmd:4211 wait:1.2 click:70,123 \
  click:250,106 click:208,708 cap:02_scadenzario click:1283,43 \
  click:250,146 click:208,708 cap:03_scadenze_mese click:1283,43 \
  click:250,186 click:208,708 cap:04_carte click:1283,43 \
  click:250,226 click:208,708 cap:05_condizioni_prestiti click:1283,43 \
  click:250,266 click:208,708 cap:06_rateizzazione
python tools/shell_pages.py --home=target-gnu/imp_home \
  --out=screenshots/shell/rendiconti_investimenti cmd:4211 wait:1.2 click:70,144 \
  click:250,106 click:208,708 cap:02_valore_per_conto click:1283,43 \
  click:250,146 click:208,708 cap:03_valore_per_tipo click:1283,43 \
  click:250,186 click:208,708 cap:04_rendimento_conto click:1283,43 \
  click:250,226 click:208,708 cap:05_rendimento_tipo click:1283,43 \
  click:250,266 click:208,708 cap:06_andamento_prezzo click:1283,43 \
  click:250,306 click:208,708 cap:07_operazioni click:1283,43 \
  click:250,346 click:208,708 cap:08_allocazione click:1283,43 \
  click:250,386 click:208,708 cap:09_riepilogo click:1283,43 \
  click:250,426 click:208,708 cap:10_obbligazioni
```

`cmd:4211` va seguito da un'attesa prima del primo clic: se il guscio sta ancora
caricando l'archivio il clic si perde e la cattura riprende la pagina
precedente (è successo al primo tentativo di questo passaggio; le catture sono
state rifatte, non corrette a mano).

## Imposte chiuse: zero voci bloccate (03/11/2026)

Le ultime sei voci aprono ora un rendiconto vero. Il selettore non ha più
nessuna voce che mostri l'avviso «non riprodotto»: **6 misurate, 60 chiuse, 0
bloccate su 66**.

La tipografia non è stata inventata: sulla cattura
`orig_r_imposte_operazioni-2026_07_personalizzato.png` la riga dell'intervallo
ha l'inchiostro fra 233 e 269 (37 px), largo da 70 a 622; le intestazioni
stanno a 389, il filetto a 428, «Totale generale» a 493. Con Tahoma 41 (cella
da 41 px, inchiostro 37) il guscio cade sulle stesse tre bande — 233–269,
389–427, 493–531 — e la riga dell'intervallo misura 71–623. La nota precedente
diceva «28 px»: era la misura sbagliata, corretta confrontando l'inchiostro,
non l'occhio.

La misura vive nel foglio condiviso: `Misure` ha `testata`, `corpo`,
`margine` e `filetto_sinistra`; `rendiconti/imposte.rs` fornisce soltanto
colonne e righe. Nessun secondo disegno, nessuna pagina copiata.

Il confronto al pixel di questa voce resta **31.694 px (3,214%)**: tutte le
bande cadono dove cadono nell'originale, ma i glifi sono composti da IE e la
data finale è oggi (03/11/2026) invece del 29/10 della cattura. Non è un numero
di parity: la pagina non è nella registrazione di `tools/parity.py`.

Sull'archivio certificato la fonte è vuota — 0 operazioni nel ramo Imposte, 0
plusvalenze 2026, 0 prestiti, 0 fatture — quindi le sei voci mostrano
intestazione, intervallo e «Totale generale» 0,00, come la cattura. I test con
dati costruiti bloccano il calcolo:

* `le_operazioni_fiscali_sono_solo_il_ramo_imposte` (ramo, frazionamenti, fuori periodo);
* `il_rendiconto_fiscale_raggruppa_per_categoria`;
* `i_guadagni_da_capitale_sono_quelli_del_periodo`;
* `gli_interessi_dei_prestiti_sono_quelli_del_periodo`;
* `l_iva_per_aliquota_separa_vendite_e_acquisti` (nota di credito in storno);
* `l_iva_per_soggetto_somma_per_cliente_o_fornitore`;
* `senza_dati_resta_il_solo_totale_a_zero`;
* nel motore, `riepilogo_iva_per_aliquota_e_registro` e `riepilogo_iva_per_soggetto`.

Percorso nel guscio su importazione fresca (`.parity/reference.mny`),
catture in [screenshots/shell/rendiconti_imposte](screenshots/shell/rendiconti_imposte):

| Passo | Cattura |
|---|---|
| Gruppo «Imposte» nel selettore | [01_selettore_imposte](screenshots/shell/rendiconti_imposte/01_selettore_imposte.png) |
| Operazioni inerenti le imposte | [02_operazioni_imposte](screenshots/shell/rendiconti_imposte/02_operazioni_imposte.png) |
| Guadagni da capitale | [03_guadagni_capitale](screenshots/shell/rendiconti_imposte/03_guadagni_capitale.png) |
| Interesse prestito rateale | [04_interesse_prestito](screenshots/shell/rendiconti_imposte/04_interesse_prestito.png) |
| Rendiconto fiscale | [05_rendiconto_fiscale](screenshots/shell/rendiconti_imposte/05_rendiconto_fiscale.png) |
| Imposta valore aggiunto per aliquota | [06_iva_aliquota](screenshots/shell/rendiconti_imposte/06_iva_aliquota.png) |
| Imposta valore aggiunto per categoria | [07_iva_categoria](screenshots/shell/rendiconti_imposte/07_iva_categoria.png) |

Le catture 01, 02 e 04–07 sono del 03/11/2026; la 03 è stata rifatta il
04/11/2026, dopo aver corretto le due intestazioni che si sovrapponevano
(`Titolo` a 291, `Quote` a 491). Le quote del foglio sono ora 291/560/780/960/1224.

```bash
python tools/shell_pages.py --home=target-gnu/imp_home \
  --out=screenshots/shell/rendiconti_imposte cmd:4211 wait:1.2 click:70,165 wait:0.6 \
  click:250,106 click:208,708 wait:0.9 cap:02_operazioni_imposte click:1283,43 wait:0.6 \
  click:250,146 click:208,708 wait:0.9 cap:03_guadagni_capitale click:1283,43 wait:0.6 \
  click:250,186 click:208,708 wait:0.9 cap:04_interesse_prestito click:1283,43 wait:0.6 \
  click:250,226 click:208,708 wait:0.9 cap:05_rendiconto_fiscale click:1283,43 wait:0.6 \
  click:250,266 click:208,708 wait:0.9 cap:06_iva_aliquota click:1283,43 wait:0.6 \
  click:250,306 click:208,708 wait:0.9 cap:07_iva_categoria
```

Verifiche di questo passaggio: `cargo test --lib` 312 passati, 1 ignorato;
`cargo test --all-targets` verde (2 d'integrazione); `python tools/parity.py
--no-report` esce 1 con le stesse righe di prima (Scadenzario 984, Valore
portaf. per conto 1.275, Fatturazione 22.101), perché nessuna pagina misurata
è stata toccata.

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
