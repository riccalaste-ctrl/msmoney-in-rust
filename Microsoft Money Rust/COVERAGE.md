# Copertura — originale vs Rust

## Dimensioni a confronto

| Metrica | Originale (REA) | Rust oggi |
|---|---|---|
| Binari analizzati | 92 (EXE, DLL, OCX, driver) | 1 eseguibile + 1 libreria |
| Funzioni decompilate | ~111.343 | ~31.833 righe di codice |
| Dialoghi PE | 1.222 | 41 finestre (`Dialog`) |
| Risorse dialogo mappate | 18 con control ID | 41 finestre coperte |
| Pagine/aree principali | 7 attività + centri | 14 pagine |
| Comandi di `MENU 1000` | 100 voci | 100 voci presenti e attive |
| Test automatici | — | 169 (+1 di rete opt-in) |
| Dipendenze Microsoft 1999 | Jet, MSISAM, MDAC, MFC, IE, VB6 | nessuna |

La copertura **non** è 1:1 e non lo sarà finché non vengono portati i moduli
elencati nel backlog. Questa matrice serve a misurare il lavoro, non a
dichiararlo finito.

## Copertura per area

| Area | Originale | Rust | Stato |
|---|---|---|---|
| Conti (7 tipi) | completo | 7 tipi, CRUD | ✅ |
| Registro/operazioni | completo | CRUD, ricerca, filtri, saldo progressivo, frazionamenti | ✅ |
| Trasferimenti | completo | coppia logica, nome conto | ✅ |
| Riconciliazione | guidata, saldo estratto | dialogo, selezione, saldo/differenza, proposta automatica e rettifica di riconciliazione | ✅ |
| Categorie | gerarchiche | gerarchiche, totali | ✅ |
| Budget | mensile per categoria | mensile, proiezione, modifica inline | ✅ |
| Portafoglio | titoli, quote, prezzi, colonne e raggruppamento | posizioni, quotazioni manuali, guadagni, colonne scelte e ordinate, raggruppamento per conto/tipo/valuta | ✅ |
| Prestiti | conti prestito, piano, rettifiche | conto persistente, piano salvato, rate, rettifiche | ✅ |
| Scadenze | pagamenti automatici | ricorrenza con intervallo e numero rate, salto occorrenza, pagamento automatico all'avvio, registra/elimina | ✅ |
| Rendiconti | conto economico, patrimonio, flusso, fisco | 4 schede, intervallo e anno, confronto anno precedente, colonna %, grafici barre/torta/linea, rendiconti salvati con nome, filtro delle voci, anteprima, CSV ed Excel, grafici in Panoramica | ✅ |
| Fisco | scaglioni, oneri | stima IRPEF 2026 | 🟡 (stima) |
| Valute | ITL/EUR/USD | convertitore, cambio fisso | ✅ |
| Import `.mny` | Jet/MSISAM, anche protetto da password | parser nativo, decifratura MSISAM (RC4 + MD5/SHA-1) e finestra Password originale | ✅ |
| Import/export QIF | completo | frazioni, trasferimenti | ✅ |
| Import/export CSV | completo | import con mappatura delle colonne e separatore automatico, export operazioni e rendiconti | ✅ |
| Backup/ripristino | `.mbf` | SQLite `VACUUM INTO` | ✅ |
| Guida | 144 HTM + CHM | 147 argomenti testuali, F1 contestuale per pagina e dialogo | ✅ |
| Fatture/IVA | wizard, registro | clienti/fornitori, fatture, note di credito, righe, IVA, registro e liquidazione, PDF, dati del cedente | ✅ |
| Investimenti avanzati | split, rettifiche, wizard | FIFO, plusvalenze, split, rettifiche quote/costo, procedura guidata acquisto/vendita, torta di allocazione, Consigli di Money | ✅ |
| OFX/QFX | supportato | parser OFX 1.x/2.x con FITID e riconciliazione; esportazione OFX 1.02 rileggibile | ✅ |
| Stampa | motore IE | PDF nativo, tre modelli (standard, analitico, sintesi), registro numerato, anteprima a fogli | ✅ |
| Quotazioni online | MSN Investor | Yahoo Finance (`Strumenti > Aggiorna quotazioni`), ticker digitato dall'utente, prezzi anche a mano | ✅ sostituto equivalente |
| Synchronizzazione bancaria | supportata | import OFX/QFX con riconciliazione automatica | ✅ sostituto |
| Stampa su stampante | driver Windows | PDF + invio alla stampante predefinita | ✅ |
| Password dell'archivio | richiesta all'apertura | gate SHA-256 all'avvio; cifratura reale dei `.mny` letta e riscritta | ✅ |
| Archivi multipli | apri e file recenti | Apri, Apri recente (5 archivi), Nuovo file; un archivio vuoto resta vuoto alla riapertura | ✅ |
| Annulla / Taglia / Copia / Incolla | MFC | istantanee del database + appunti interni | ✅ |
| Preferiti | elenco persistente | elenco persistente in `settings` | ✅ |
| Trova e sostituisci | su descrizione/memo | descrizione, memo e categorie | ✅ |

Legenda: ✅ implementato e testato; 🟡 parziale/semplificato; ❌ assente.

## Ultimi incrementi

1. **Budget automatico** (questa sessione): la finestra `mnyob99` 12115 con le
   sue quattro scelte — intervallo di date, arrotondamento (nessuno, cento,
   mille, diecimila lire), quali categorie (senza budget, tutte, scelte a mano)
   — più l'anteprima di quello che verrà scritto. Il periodo parte dai dati e
   non dall'orologio: su un archivio del 2000 «ultimi 6 mesi» significa marzo-
   agosto 2000, altrimenti l'anteprima sarebbe sempre vuota. Il motore
   (`engine::auto_budget`) divide la spesa del periodo per i mesi di calendario
   toccati e arrotonda; «Nuovo» scrive il budget per il mese visualizzato e i
   dodici successivi, con istantanea di Annulla. Corretto anche il difetto per
   cui un budget senza movimenti nel mese spariva dalla pagina. 7 test nuovi
   (169 totali).

2. **Colonne e raggruppamento del portafoglio** (questa sessione): due
   finestre originali che mancavano, ricostruite dai template `mpport` 25503 e
   25606. «Colonne...» elenca colonne disponibili e visualizzate con aggiungi,
   rimuovi, sposta su/giù, predefinite, allineamento e decimali; «Raggruppa...»
   sceglie le intestazioni per conto, tipo, valuta, capitalizzazione, rischio o
   nessuna (le ultime due visibili ma disattivate: il dato non è nell'archivio).
   La vista diventa configurabile: 11 colonne possibili, ordine proprio,
   allineamento e decimali, gruppi con intestazione e totale. Tutto è salvato in
   `settings` (`portfolio_view`) e riletto all'avvio; Invio ed Esc valgono OK e
   Annulla. 10 test nuovi (162 totali).

3. **Import dei `.mny` protetti da password** (questa sessione):
   lettura della cifratura MSISAM (`mny_crypt.rs`: maschera dell'header,
   digest MD5/SHA-1 della password UTF-16LE, verifica RC4, RC4 per pagina delle
   prime 14 pagine, cambio e rimozione della password su una copia).
   L'import riconosce il file protetto e apre la finestra «Password» originale
   (`mnyagent` 136) invece di fallire; la password non viene memorizzata e il
   file dell'utente non viene mai riscritto. L'import ora svuota anche le
   tabelle collegate (fatture, scadenze, prestiti, estratti) per non lasciare
   righe appese ai conti cancellati, e il numero del conto non finisce più nel
   modello come sequenza binaria illeggibile. Comandi nuovi `--mny-tables`,
   `--mny-dump` e `--mny-crypt set|clear|change`. 9 test nuovi (152 totali).

4. **Catalogo delle finestre originali** (questa sessione): i dump
   delle risorse sono convertiti in `assets/dialogs.json` da
   `tools/extract_dialogs.py` (676 template, 238 voci in elenco — 237 titoli più «senza titolo» — e 6.806
   controlli, testi su più righe ricomposti) e disegnati 1:1 in una finestra del programma: elenco per
   titolo, varianti delle procedure guidate, scala px/DLU tarabile e salvata
   per singola finestra in `settings` (`dlgscale_<modulo>_<id>`). È il motore
   su cui si appoggerà il cablaggio delle finestre; al momento la resa è di
   sola lettura. 3 test nuovi (136 totali).

5. **Rettifica di riconciliazione** (questa sessione): quando la
   differenza con l'estratto conto viene da commissioni o interessi non
   registrati, il pulsante «Rettifica saldo...» crea l'operazione mancante già
   spuntata e datata come l'estratto, così il conto chiude a zero. La rettifica
   entra nell'Annulla e la riconciliazione resta idempotente. 1 test nuovo
   (133 totali).

6. **Rendiconti salvati e filtro delle voci** (questa sessione): il
   pannello in fondo alla pagina Rendiconti salva con un nome tutte le scelte
   correnti (rendiconto, intervallo, anno, colonne, confronto, grafico e filtro)
   e le riapre dal selettore «Rendiconto salvato», con Elimina per rimuoverle;
   l'elenco vive in `settings` (`report_presets`) e sopravvive alla chiusura.
   Il campo «Filtro voci» mostra solo le entrate e le spese che contengono il
   testo digitato, lasciando i totali completi, e lo stesso filtro vale per la
   pagina, il PDF, l'Excel e il CSV. 7 test nuovi (132 totali).

7. **Investimenti, formati e archivio** (questa sessione): rettifica di
   quote e costo senza movimento di denaro, procedura guidata di acquisto e
   vendita in tre passi (conto/titolo, importi, riepilogo), import CSV con
   mappatura delle colonne e rilevamento del separatore, export OFX 1.02
   rileggibile, grafici di patrimonio e spese nella Panoramica, dati del
   cedente per le fatture, Apri/Apri recente con cinque archivi e correzione
   del seed che riempiva un archivio vuoto riaperto. 10 test nuovi (125 totali).

8. **Note di credito, guida contestuale, modelli, Excel** (questa sessione):
   note di credito emesse e ricevute con numerazione propria, totali negativi
   nel registro IVA e PDF dedicato; F1 contestuale per pagina e per dialogo
   (finestra sopra il dialogo senza perdere i dati); tre modelli di stampa
   (standard, analitico con colonna R, sintesi per categoria); esportazione
   SpreadsheetML `.xls` del rendiconto. 6 test nuovi (115 totali).

9. **Rendiconti completi** (questa sessione): «Personalizza rendiconto» con
   rendiconto, intervallo, anno, nome, dettaglio, confronto, colonna
   percentuale, grafico e tipo di grafico (barre, torta con legenda e
   percentuali, linea dei dodici mesi dell'anno scelto). Tutte le voci sono
   salvate in `settings` e rilette all'avvio; prima restavano solo percentuale,
   grafico e numero di barre. Anteprima di stampa con la pagina reale e
   «Esporta CSV» del rendiconto corrente. 4 test nuovi (106 totali).

10. **Stampa 1:1** (questa sessione): registro del conto con saldo progressivo
   e riepilogo, PDF su più fogli con intestazione ripetuta e «Pagina N di M»,
   anteprima a fogli con Precedente/Successiva e frecce, `--print-register`
   per generare il registro da riga di comando. Corretto il filtro del conto
   nel registro stampato (prima poteva includere tutti i conti).

11. **Scadenze e rendiconti 1:1**: ricorrenza con intervallo
   (`ogni N settimane/mesi/trimestri/anni`), numero di rate con chiusura
   automatica della serie, giorni di preavviso, salto dell'occorrenza,
   pagamento automatico eseguito all'avvio (con arretrati), confronto del conto
   economico con l'anno precedente e grafico a barre delle spese per categoria.

12. **Finitura 1:1** (questa sessione): temi per area, rail contestuali, elenco
   conti raggruppato con subtotali, torta di allocazione e Consigli di Money,
   intervallo e comandi nei rendiconti, calendario scadenze, grafico del
   capitale residuo ed estinzione anticipata nei prestiti, fattura PDF
   impaginata, icone originali estratte da `mnyob99.dll`, zero warning.

## Primi moduli portati

1. **QIF** (`src/qif.rs`): parser/writer con date IT/US, importi, categorie,
   trasferimenti, frazioni; 4 test incluso il round-trip.
2. **Scadenze** (`views_more::scheduled`): pagina, dialogo, ricorrenze,
   registrazione con conferma (niente duplicati da doppio clic).
3. **Riconciliazione** (`show_reconcile`): saldo estratto, data, selezione
   operazioni, saldo riconciliato e differenza, persistenza `recon_<conto>`.
4. **Rettifiche prestito** (`engine::loans`): quota capitale con ricalcolo,
   interessi, saldo residuo; 3 test di coerenza del piano.
5. **Prestiti persistenti**: tabelle `loan_terms`/`loan_plan`, configurazione
   del conto, registrazione rate nel registro, piano e rettifiche salvati.

## Backlog prioritario (per arrivare al 1:1)

### Milestone 2 — Prestiti come conti (fatta)
- ✅ tabella `loan_terms` (capitale, tasso, rate, metodo, inizio, rata)
- ✅ conto prestito con registro rate e interessi
- ✅ rettifiche persistenti
- ✅ wizard nuovo prestito, condizioni del prestito, dettaglio e pagamento rata
- ⬜ pagamenti rate automatici alla scadenza (oggi si registrano a mano)

### Milestone 3 — Investimenti (fatta)
- ✅ acquisto/vendita titoli con quote e prezzi
- ✅ frazionamento quote, cambio quote, rettifiche costo
- ✅ rendiconto plusvalenze e composizione portafoglio
- ✅ importazione dei conti investimento da `.mny` (`at`=5) con titoli, giacenze
  `hsoq`/`hlot`, ultimi prezzi `hsp` e movimenti `htrn`; nessuna rete richiesta

### Milestone 4 — Fatture e IVA (fatta)
- ✅ clienti/fornitori, fatture, righe, aliquote
- ✅ registro IVA vendite/acquisti, liquidazione periodica
- ✅ PDF impaginato con cedente/destinatario, totali e note

### Milestone 5 — Import e stampa
- ✅ OFX/QFX, CSV bancario configurabile
- ✅ riconciliazione guidata (selezione e differenza)
- ✅ stampa PDF nativa e report personalizzati
- ✅ riconciliazione automatica proposta dall'estratto (DP limitata + ripiego goloso)

### Milestone 5bis — Comandi di sistema (fatta)
- ✅ Nuovo file, Password, Archivia, Esporta rendiconto fiscale
- ✅ Annulla a istantanee, Taglia/Copia/Incolla, Indietro/Avanti
- ✅ Preferiti persistenti, Trova e sostituisci su tre campi
- ✅ Imposta stampante (formato, orientamento, margine, invio alla stampante)
- ✅ Imposta assegni e Stampa assegni (PDF con importo in lettere)
- ✅ Aggiorna quotazioni da Yahoo Finance o a mano, Personalizza i Consigli, Opzioni
- ✅ Servizi in linea: dialogo che dichiara la modalità offline e i sostituti

### Milestone 6 — Guida e finitura
- 144 argomenti originali convertiti in markdown
- DPI awareness, temi, scorciatoie complete
- test UI per ogni dialogo (12/12 cablati)
- ✅ cromo Windows 98 ricostruito: barra menu con le voci di `MENU 1000`,
  toolbar a rilievo, linguette, riga di stato a pannelli incavati, carattere
  Microsoft Sans Serif 11 px, testate a tinta unita con trama di archi,
  intestazioni di tabella 3D, dialoghi con barra del titolo blu

## Come misurare il progresso

- `cargo test`: deve restare verde a ogni milestone.
- `--self-check`: conteggi dati invariati.
- `COVERAGE.md`: aggiornare la riga dell'area toccata.
- `screenshots/`: una prova visiva per ogni nuova finestra.
