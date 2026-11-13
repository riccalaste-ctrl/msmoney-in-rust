# Analisi scadenze: sorgenti, Canon, legacy, dipendenze e test di parità

> **Stato:** analisi del 11/11/2026. Nessuna modifica al codice in questo
> documento. La migrazione delle scadenze non è stata avviata.

## 1. Tabelle originali che contengono le scadenze

Nel modello attuale la tabella che porta la **serie ricorrente** è `htrn`.

| Tabella | Ruolo | Campi rilevanti |
|---|---|---|
| `htrn` | serie, occorrenze non registrate e operazioni | `htrn`, `hacct`, `hcat`, `hpay`, `hsec`, `dt`, `amt`, `frq`, `cFrqInst`, `cpmtsRemaining`, `grftt`, `htrnSrc`, `grfstem`, memo/comment |
| `hacct` | conto della serie | `hacct` |
| `hcat` | categoria della serie | `hcat` |
| `hpay` | anagrafica del beneficiario | `hpay`, `szFull` |
| `hsec` | titolo, per le serie di investimento | `hsec` |
| `htrn_5` | eventuali righe di frazionamento | `htrn`, `htrnParent`, `iSplit` |

Non risulta una tabella separata dedicata alle bollette nel campione: la
scansione di `assets/sample.mny` mostra `htrn` con 701 righe e 47 colonne, ma
nessuna tabella `hbill`. La distinzione tra serie, occorrenza e operazione è
quindi affidata ai flag della riga `htrn`, non a una tabella diversa.

**Regole di selezione già usate dal Canon:**

- serie: `htrn` con `frq` valorizzato e **senza** `hsec`;
- occorrenza non registrata: `htrn` con `grftt & 0x1000`;
- operazione normale: le altre righe `htrn`;
- serie di investimento: una riga con `frq` e `hsec` resta un movimento di
  investimento; il Canon non la mette in `scheduled`.

Nel campione:

| Misura | Valore |
|---|---:|
| Righe `htrn` | 701 |
| Serie `frq` senza `hsec` | 18 |
| Occorrenze `grftt & 0x1000` | 18 |
| Operazioni | 665 |
| Righe `htrn_5` | 0 |
| Serie nel riferimento | 0 |

## 2. Entità Canon che rappresentano le scadenze

Il Canon ha due entità distinte:

### `Scheduled`

Campi modellati:

- `id` (`EntityRef` con l’id `htrn` originale);
- `account_id`;
- `date`;
- `amount` (`Money` esatto, non centesimi arrotondati);
- `payee` (`EntityRef` per nome, non id numerico);
- `category_id`;
- `recurrence` (`weekly`, `monthly`, `quarterly`, `yearly`);
- `every`;
- `remaining`;
- `memo`;
- `extra`, che trasporta le colonne `htrn` non modellate.

### `ScheduledOccurrence`

Campi modellati:

- `id`;
- `series_id` (opzionale, ricavato da `htrnSrc` o dalla gamba opposta con la
  stessa `grfstem`);
- `account_id`;
- `date`;
- `amount`;
- `payee`;
- `category_id`;
- `registered` (nel mapping `.mny` è `false` per le occorrenze non registrate);
- `memo`;
- `extra`.

`from_mny` costruisce entrambe le entità da `htrn`. `from_db` le ricostruisce
da `scheduled` e `scheduled_occurrences`; per `scheduled` legge `amount_x4`
quando la colonna esiste, altrimenti `amount * 100`.

**Cosa il Canon non rappresenta oggi:**

- `anchor_day` della serie;
- `auto` e `notice`;
- le righe di `scheduled_splits`;
- il collegamento esplicito tra una serie e un’eventuale riga `htrn_5`.

Questi campi sono presenti nel modello SQLite/UI, non nel modello Canon. Il
confronto `scheduled` di `diff` considera id, conto, data, importo, beneficiario,
categoria, ricorrenza, `every`, `remaining` e memo; non considera `auto`,
`notice`, `anchor_day` o le frazioni della scadenza.

## 3. Percorsi legacy

### Import `.mny` → SQLite

In `mny.rs`:

1. `htrn` viene letto con `read_table` (valori arrotondati ai centesimi).
2. Ogni riga con `frq` produce una `Scheduled` legacy, **anche se ha `hsec`**.
3. La serie viene inserita in `scheduled` con:
   - `due_date`;
   - `amount` in centesimi;
   - `payee` risolto dalla mappa Canon dei beneficiari (FASE 2);
   - `category_id`, se la categoria esiste;
   - `recurrence` e `every`;
   - `anchor_day = giorno della data`;
   - `remaining` da `cpmtsRemaining`;
   - `auto = false`, `notice = 0`;
   - memo;
   - `splits` vuoto.
4. Le serie senza `hsec` vengono saltate dal registro come operazioni.
5. Le occorrenze con `grftt & 0x1000` vengono saltate dal registro.
6. Le serie con `hsec` restano anche movimenti di investimento.

La tabella `scheduled` è quindi ancora scritta dal percorso legacy. Il Canon
non ha un ciclo di `INSERT`/`UPDATE` per `scheduled`: viene usato solo per
`payees`, per le altre sovrapposizioni e per `scheduled_occurrences`.

### Canon → SQLite

`from_mny` produce `scheduled` e `scheduled_occurrences`; `scheduled` viene
confrontato da `--canon-diff`, mentre `scheduled_occurrences` viene anche
inserito in SQLite dal Canon, con controllo che la serie esista. Se la serie
manca, l’occorrenza viene saltata.

### Replica SQLite → Canon

`from_db` legge `scheduled` e `scheduled_occurrences`. Non legge
`scheduled_splits` e non ricostruisce `anchor_day`, `auto` o `notice`.

## 4. Dipendenze

### Beneficiari

`htrn.hpay` punta a `hpay`. Il nome mostrato in `scheduled.payee` viene dalla
mappa Canon dei beneficiari; la FASE 2 ha già eliminato la lettura legacy
diretta di `hpay`. La migrazione delle scadenze non deve reintrodurre nomi
sintetici per `hpay` nullo o inesistente.

### Operazioni ricorrenti e pagamenti programmati

- Una riga di serie non è un’operazione: importarla come operazione duplica il
  movimento rispetto all’occorrenza.
- Un’occorrenza non registrata non entra nel saldo, ma deve restare collegata
  alla serie e conservata come fatto della serie. La pagina Scadenze legge
  `scheduled`, non `scheduled_occurrences`: la visualizzazione delle occorrenze
  non è oggi un percorso UI separato.
- La registrazione manuale (`register_scheduled`) crea una transazione, copia
  beneficiario, categoria/memo e frazioni, poi avanza o elimina la serie.
- “Salta” (`skip_scheduled`) avanza la serie senza creare transazioni.
- Il pagamento automatico (`run_autopay`) dipende da `auto`, data e ricorrenza.
- Gli importi dipendono da `amount` in centesimi e, per il confronto esatto, da
  `amount_x4`.
- Le date dipendono da `due_date`, `recurrence`, `every`, `anchor_day` e
  `remaining`.

### UI e rendiconti

La tabella `scheduled` è letta da:

- pagina “Scadenze e pagamenti” (`views_more.rs`);
- Home e calendario;
- maschere e comandi del guscio;
- rendiconto impegni;
- report e pianificazione.

La tabella `scheduled_occurrences` è usata dal confronto e dal percorso dati;
le occorrenze non registrate non sono conti o transazioni artificiali.

### Prestiti e investimenti

- Le rate dei prestiti possono essere rappresentate da serie `htrn`; le
  condizioni del prestito sono in `loan_terms` e la pagina Prestiti dipende da
  entrambe.
- Le serie con `hsec` sono anche movimenti di investimento. Il percorso legacy
  le inserisce in `scheduled`; il Canon le esclude da `scheduled`. È una
  differenza da chiarire prima della sostituzione.

### Ciclo di vita del database

L’import sostituisce l’intero archivio: elimina `scheduled_occurrences`,
`scheduled_splits` e `scheduled` prima di riscrivere. Backup, ripristino,
reset al seed e sostituzione dell’archivio devono continuare a conservare o
ricostruire le scadenze senza righe orfane e senza violare le FK.

## 5. Rischi di una sostituzione del mapping

| Rischio | Effetto | Precondizione per eliminare il legacy |
|---|---|---|
| `scheduled` legacy usa `read_table` arrotondato; Canon usa `Money` esatto | importi diversi tra X e UI, drift di centesimi | confronto `amount`/`amount_x4` su tutti gli archivi e round-trip |
| Canon non ha `anchor_day` | avanzamento della serie con giorno sbagliato | derivarlo dalla data o aggiungerlo al modello prima della migrazione |
| Canon non ha `auto`/`notice` | autopay e evidenza delle scadenze cambiano comportamento | preservare i valori legacy (`false`/`0`) o definirne la fonte |
| Canon non ha `splits`/`scheduled_splits` | una serie frazionata perde le righe | fixture reale con serie frazionata e mapping dedicato, oppure dichiarare il limite |
| Legacy include le serie `hsec` in `scheduled`; Canon le esclude | conteggio e pagina Scadenze diversi | decidere la regola e testare il caso con una fixture |
| `htrn_5` non è collegata a `scheduled_splits` | frazioni della serie non conservate | mappatura esplicita e test; il campione non contiene il caso |
| occorrenza senza `series_id` o serie assente | riga saltata o FK non valida | test su `htrnSrc`/`grfstem` e controllo preventivo della serie |
| `payee` Canon è un `EntityRef` per nome, SQLite è testo | nomi vuoti, sintetici o disallineati | usare la fonte unica beneficiari e testare `hpay` nullo/inesistente |
| date/importi passano da scale e formati diversi | differenze nel registro, nel calendario e nei report | test di precisione e normalizzazione dichiarata |
| eliminazione e reimport | serie/occorrenze vecchie residue o FK violate | test di sostituzione, reset, backup e `PRAGMA foreign_key_check` |
| il confronto `scheduled` non include `extra` | colonne non modellate sembrano verdi | copertura esplicita o stato `partial`; non dichiarare verificato l’extra |
| la UI legge più campi di quelli confrontati | dati corretti in X ma pagina Scadenze diversa | test funzionale dopo la parità dei dati |

## 6. Test di parità necessari

Nessun test è stato aggiunto in questa analisi. Prima di autorizzare la
migrazione devono esistere, come minimo:

1. **Conteggi e identità**
   - 18 serie e 18 occorrenze nel campione, 0 nel riferimento;
   - 665 operazioni, senza duplicare serie o occorrenze;
   - stessi id `htrn` tra legacy e Canon;
   - nessuna riga in `unmapped_rows` per le scadenze.

2. **Confronto campo per campo**
   - `id`, `account_id`, `date`, `amount` (centesimi e x4), `payee`,
     `category_id`, `recurrence`, `every`, `remaining`, `memo`;
   - `missing=extra=changed=0` tra `scheduled` legacy e Canon;
   - stato `same`/`normalized`/`partial`, senza GAP-008.

3. **Occorrenze**
   - `id`, `series_id`, `account_id`, `date`, `amount`, `payee`,
     `category_id`, `registered`, `memo`;
   - tutte le occorrenze collegate;
   - casi noti 618→255 e 1440→1189;
   - nessuna occorrenza orfana e FK valide.

4. **Ricorrenza**
   - matrice `frq` 1–5 e `cFrqInst` 0,5 / 1 / 2;
   - `every`, `anchor_day`, `remaining`;
   - avanzamento e fine serie senza salti di data.

5. **Serie di investimento**
   - una riga `frq` con `hsec` deve avere un esito esplicito e identico tra
     legacy e Canon: movimento di investimento, serie, o entrambi secondo la
     regola scelta.

6. **Beneficiari**
   - `hpay` nullo, vuoto e inesistente;
   - nessun nome sintetico;
   - payee Canon e testo SQLite coerenti.

7. **Precisione**
   - confronto tra `amount` in centesimi e `amount_x4`;
   - round-trip `.mny → Canon → SQLite → Canon`;
   - nessun drift nei report e nella pagina Scadenze.

8. **Sostituzione e ciclo di vita**
   - reimport di un archivio senza scadenze: le vecchie serie spariscono;
   - reimport dell’archivio con scadenze: 18 serie e 18 occorrenze ricostruite;
   - backup, ripristino, reset al seed e copia via `restore_from`;
   - `PRAGMA foreign_key_check` vuoto, zero duplicati.

9. **Frazioni della scadenza**
   - solo se esiste una fixture originale con una serie frazionata;
   - senza fixture, il caso resta **non coperto** e la migrazione non può
     dichiararlo verificato.

10. **Test funzionale**
    - pagina Scadenze: numero, date, importi, beneficiario, categoria,
      ricorrenza e calendario;
    - registra, salta e autopay;
    - nessuna modifica alla UI durante la migrazione dei dati.

11. **Test negativi**
    - una serie mancante, un’occorrenza mancante, una data o un importo
      cambiato, un collegamento errato e un duplicato devono produrre
    `missing`, `extra` o `changed` e far fallire il confronto;
    - il gate CI non deve assorbire queste differenze.

## 7. Raccomandazione

La migrazione delle scadenze non è ancora autorizzabile come semplice
sostituzione di `INSERT`. Il Canon copre il nucleo modellato, ma non copre
`anchor_day`, `auto`, `notice`, `scheduled_splits` e la politica delle serie
`hsec`; inoltre il campione non contiene una serie frazionata.

Prima di rimuovere il percorso legacy serve una decisione esplicita su questi
punti e una prova comparativa completa su campione, riferimento e fixture
locale disponibile. Fino ad allora il percorso legacy delle scadenze resta
attivo e protetto dai test esistenti.

## 8. Stato complessivo del progetto

- **FASE 2 beneficiari:** completata; il Canon è la fonte unica di id, nome,
  `extra` e riferimenti; il percorso legacy `hpay` è stato rimosso dopo la
  parità.
- **GAP-004:** chiuso sul percorso dati; 28 frazioni conservate (22 normali + 6
  orfane), backup/ripristino e sostituzione archivio verificati.
- **GAP-008:** chiuso; 18 serie e 18 occorrenze nel campione.
- **GAP-010:** la fixture locale importata carica nella shell capitale,
  tasso e 60 rate. Un test disegna la pagina in memoria e attiva il controllo
  del campo data per aprire il modulo condizioni, senza modificare i valori
  importati (`fixture_importata_prestito_carica_condizioni_nella_shell`).
  Restano da verificare l'interazione nella finestra reale e il confronto
  grafico con l'originale: il GAP non è chiuso.
- **GAP-009:** chiuso; la fixture originale `fixtures/valuta_estera.mny`
  contiene un conto EUR e un movimento convertito nei rendiconti con il
  cambio 1936,27 (test `fixture_originale_con_conto_estero_converte_i_rendiconti`).
- **GAP-011, GAP-012, GAP-013:** chiusi secondo la documentazione del progetto.
- **Ultima suite locale Windows GNU:** `cargo test` completato con 485 test
  di libreria, 6 test di binari/integrazione e un doc-test passati: 492
  passati, 0 falliti, 1 ignorato (rete). Non sostituisce il job CI Windows MSVC
  o quello Linux.
- **Gate CI locale:** campione con `canon-diff` exit 2 e gate exit 0; le
  eccezioni `splits=blocked` e `raw_tables=not_covered` sono vincolate a
  `missing=extra=changed=0` e alla coerenza dell’exit code.
- **CI remota:** non eseguita; nessun commit o push effettuato.
- **Prossime prove:** interazione e confronto grafico GAP-010 sulla pagina
  Prestiti; CI remota Windows/Linux; valutazione delle successive migrazioni
  Canon. La migrazione delle scadenze richiede un’autorizzazione separata.
