# Fixture originali per GAP-004, GAP-009 e GAP-010

Queste fixture servono a verificare il comportamento dell'originale, non a
simularlo. Vanno create con Microsoft Money 2000 originale, salvate in `.mny`
e tenute **fuori dal repository pubblico**: possono contenere nomi, conti e
movimenti personali.

Il repository usa per la CI solo `assets/sample.mny`, che è già il campione
certificato del progetto. `.parity/` è materiale locale di lavoro e non va
caricato come artefatto.

## Materiale già presente sul computer

`.parity/loan_session3.mny` è un archivio generato dall'originale e contiene
già due casi utili:

| Evidenza | Valore osservato |
|---|---|
| conto prestito | `hacct = 12`, `szFull = "Prestito Test"` |
| condizioni | `fDebtPlan = 1`, `rateUser = 5.0`, `iPmtMax = 60`, `frq = 3`, `cFrqInst = 1.0` |
| importi | `amtOpen = -10.000.000,00`, `amtPI = -188.712,34`, `amtBalloon = 0.0` |
| categoria interessi | `hcatInterest = 212` |
| frazioni | `htrn_5` = 28 righe, con `htrnParent` e `iSplit` |
| cambi | `hcrncFrom` = 11 righe (`rate`, `dt`, `fReversed`) |

Questo archivio è una prova **locale**: non va copiato in `assets/` né
pubblicato. La sua presenza non è garantita in CI, quindi i test che lo usano
devono dichiarare esplicitamente quando la fixture manca.

## Esito sul materiale locale (11/11/2026)

Il test `canon::tests::fixture_originale_con_frazioni_non_perde_htrn_5` usa
l'archivio locale e non passa silenziosamente se manca.

| Caso | Evidenza |
|---|---|
| GAP-004, X | 28 frazioni lette da `htrn_5`, tutte con padre e importo dalla riga figlia |
| GAP-004, SQLite | 28 frazioni conservate: 22 in `tx_splits` e 6 in `tx_split_orphans`, la tabella senza FK per i padri sintetici senza conto; `Split.orphan` le distingue dopo `from_db` |
| GAP-004, integrità | `PRAGMA foreign_key_check` vuoto; 0 id duplicati; 12 conti, nessun conto artificiale |
| GAP-004, copie | backup/ripristino, reset al seed, sostituzione archivio e copia via `restore_from` conservano le 28 frazioni |
| GAP-010, X | 1 prestito: conto 12, capitale 10.000.000,00 ITL, tasso 5%, 60 rate, rata 188.712,34 ITL |
| GAP-010, SQLite | 1 riga `loan_terms` e la stessa lettura da `from_db` |
| GAP-009 | **CHIUSO il 12/11/2026**: fixture originale con conto EUR e movimento in euro (vedi sotto) |

## Esito GAP-009 (12/11/2026)

La fixture `fixtures/valuta_estera.mny` è stata creata con Microsoft Money 2000
originale a partire da `assets/sample.mny` (copia di lavoro, archivio personale
non toccato). Contiene:

| Evidenza | Valore osservato |
|---|---|
| conto estero | `hacct = 12`, `szFull = "Corrente"`, `hcrnc = 43` (`EUR`) |
| valuta base | `ITL` (`hcrnc = 24`) |
| movimento | `htrn = 2725`, `amt = -1000.0`, `lHcrncUser = 43`, data `2026-11-12` |
| cambio | `hcrncFrom`: 43 → 24, `rate = 1936.27`, `dt = 2000-01-16` |
| rendiconto patrimonio | saldo EUR -1.000,00 → **-1.936.270 ITL** |
| rendiconto flussi per conto | uscita EUR 1.000,00 → **1.936.270 ITL** |

Il test `storage::tests::fixture_originale_con_conto_estero_converte_i_rendiconti`
importa la fixture, verifica `accounts.currency`, `hcrncFrom` e i due
rendiconti. Il test salta con un messaggio esplicito se la fixture locale non
è presente.

## Consolidamento GAP-004

Oltre al test del mappatore, la suite copre:

- `canon::tests::fixture_originale_con_frazioni_non_perde_htrn_5`:
  28 in X, 22 normali + 6 orfane in SQLite, 28 da `from_db`, controllo FK e
  duplicati, sostituzione con `assets/sample.mny` senza accumulo;
- `ui::app::tests::ripristino_conserva_le_suddivisioni_delle_operazioni`:
  backup e ripristino di `tx_splits` e `tx_split_orphans`;
- `ui::app::tests::ripristino_copia_tx_split_orphans_senza_perdite_ne_duplicazioni`:
  copia via `restore_from`, senza perdite né duplicazioni;
- `canon::tests::fixture_sostituzione_archivio_ricostruisce_le_frazioni`:
  sostituzione dell'archivio: 28 frazioni del nuovo file, 0 residue;
- `storage::tests::il_reset_rimuove_anche_le_frazioni_orfane`: reset al seed
  senza residui.

Le 6 orfane non hanno un padre importabile e non vengono mostrate nel registro:
la visualizzazione UI resta un requisito separato. Non viene creato alcun conto
né transazione artificiale; la tabella orfana conserva l'id del padre originale.
Gli export CSV, QIF e OFX non includono le frazioni, quindi non esiste un
percorso di export/import delle stesse da verificare.

## GAP-004 — operazione frazionata

1. Aprire Microsoft Money 2000 originale su un file nuovo.
2. Creare un conto bancario e almeno tre categorie di spesa.
3. Registrare un'operazione di importo noto e scegliere **Dividi** /
   **Fraziona**.
4. Inserire almeno tre righe con categorie e importi diversi; la somma deve
   essere esattamente l'importo dell'operazione.
5. Salvare come `fixtures/frazioni.mny` e chiudere l'originale.

Verifica:

```bash
BIN=target/debug/microsoft-money-rust.exe
$BIN --mny-dump fixtures/frazioni.mny htrn_5 20
$BIN --canon fixtures/frazioni.mny .tmp/frazioni.canon.json
```

L'evidenza minima è: righe `htrn_5` con `htrnParent`, `iSplit`, categorie
distinte e somma degli importi uguale al padre. Il conteggio atteso dipende
dall'operazione creata: va letto dal dump, non inventato.

## GAP-009 — conto in valuta estera

1. Creare un file nuovo nell'originale.
2. Aggiungere un conto con valuta diversa dalla valuta base (per esempio USD
   accanto a ITL/EUR).
3. Registrare almeno un movimento in valuta estera e una conversione.
4. Salvare come `fixtures/valuta_estera.mny`.

Verifica:

```bash
$BIN --mny-dump fixtures/valuta_estera.mny hacct 20
$BIN --mny-dump fixtures/valuta_estera.mny hcrncFrom 20
$BIN --mny-dump fixtures/valuta_estera.mny hcrnc 50
```

L'evidenza minima è: almeno un `hacct.hcrnc` diverso dal codice base, una riga
`hcrncFrom` con `rate`/`dt`/`fReversed`, e un movimento che usa quel cambio.
La fixture è stata eseguita e verificata: il conto 12 è in EUR, il movimento
`htrn = 2725` vale -1.000,00 EUR e i rendiconti lo convertono a -1.936.270 ITL
con il cambio 1936,27 del 16/01/2000.

## GAP-010 — prestito

1. Creare un conto di tipo prestito nell'originale.
2. Impostare capitale, tasso, numero rate, periodicità e data della prima
   rata; salvare il piano.
3. Registrare almeno una rata.
4. Salvare come `fixtures/prestito.mny`.

Verifica:

```bash
$BIN --mny-dump fixtures/prestito.mny hacct 30
$BIN --mny-dump fixtures/prestito.mny htrn 1000
$BIN --canon fixtures/prestito.mny .tmp/prestito.canon.json
```

L'evidenza minima è un `hacct` con le colonne prestito valorizzate
(`dIntRate`/`rateUser`, `frq`, `cFrqInst`, `amtPI`, `amtPayment`, `iPmtMax`,
`amtBalloon`, categorie interessi/principale) e almeno una rata collegata.
Il valore di `.parity/loan_session3.mny` è già una prova locale di questa
forma, ma non sostituisce una fixture rigenerabile e non pubblicata.

## Eccezioni del gate CI

`tools/canon_gate.py <canon-diff.json> <exit-code>` ammette **solo**:

| Entità | Stato | Conteggi richiesti | Motivo |
|---|---|---|---|
| `splits` | `blocked` | `missing=0`, `extra=0`, `changed=0` | `assets/sample.mny` non contiene `htrn_5` (GAP-004) |
| `raw_tables` | `not_covered` | `missing=0`, `extra=0`, `changed=0` | la replica non conserva le tabelle Jet non modellate |

L'exit code deve essere coerente: `2` solo con almeno un'eccezione ammessa,
`0` solo senza. Qualsiasi altro nome o stato, un conteggio non nullo, un exit
diverso da 0/2, un exit 0 con eccezione o un exit 2 senza eccezione fa fallire
il gate. Le verifiche negative dell'11/11/2026 hanno prodotto exit 1 per
`splits` con `changed=1`, `raw_tables` con `extra=1`, `accounts` con
`missing=1`, per un exit 0 con un'eccezione ammessa e per un exit 2 senza
eccezioni; il campione reale produce exit 2 e gate 0.

## Regole per la CI

- La CI usa solo `assets/sample.mny`, già versionato e non personale.
- Non caricare `.parity/`, `fixtures/` o il database SQLite come artefatti.
- Il report `canon-diff.json` prodotto dalla CI contiene solo il campione e
  può essere pubblicato come artefatto tecnico.
- Un test su una fixture locale deve saltare con un messaggio esplicito se il
  file non c'è, mai passare silenziosamente come se avesse verificato il dato.
