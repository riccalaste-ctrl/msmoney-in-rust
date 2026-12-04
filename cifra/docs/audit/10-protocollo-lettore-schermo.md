# Protocollo M5-04 — prova manuale con Narrator o NVDA

Stato: **M5-04 resta `[~]`** finché questo protocollo non è stato eseguito e
registrato. L'audit automatico in `09-accessibilita-completa.md` verifica
l'albero accessibile, ma non sostituisce l'ascolto reale di un lettore di
schermo.

## 1. Scopo e criterio di chiusura

Verificare con un lettore di schermo reale che le 11 schermate siano
comprensibili e utilizzabili: landmark, titoli, nomi dei controlli, tabelle,
stati dinamici, Privacy Mode e messaggi di errore.

M5-04 può tornare `[x]` solo quando:

- tutte le 11 schermate sono state provate con **Narrator oppure NVDA**;
- non restano difetti bloccanti o maggiori aperti;
- i risultati sono registrati nella sezione «Esito esecuzione» di questo file,
  con commit, browser, lettore e versione;
- i difetti minori residui sono elencati come follow-up, non nascosti.

Una prova con entrambi i lettori è consigliata prima del Gate L, ma M5-04
richiede almeno uno dei due.

## 2. Ambiente e dati

- Windows 11, browser Edge o Chrome aggiornato, estensioni disabilitate.
- Narrator integrato in Windows oppure NVDA installato.
- Finestra a 1366×768 o 1920×1080, zoom browser 100%; la verifica del 200% è
  già coperta dai test automatici.
- Solo archivio dimostrativo: nessun dato personale o reale.
- Data fissata al **2026-12-03** e archivio azzerato per rendere stabili i
  giorni di ritardo delle fatture.
- Annotare commit, sistema operativo, browser, lettore e versione.

## 3. Avvio riproducibile

Dalla root `cifra/`, in PowerShell:

```powershell
git rev-parse --short HEAD
Remove-Item -Recurse -Force target/cifra-screenreader -ErrorAction SilentlyContinue
$env:CIFRA_DEV_DIR = "target/cifra-screenreader"
$env:CIFRA_DEV_TODAY = "2026-12-03"
cargo run -p cifra-api --bin dev_server
```

In un secondo terminale:

```powershell
cd apps/cifra-desktop
bun install
bun x ladle serve --port 61000
```

Controllare che `http://127.0.0.1:8787/api/health` risponda con `"ok":true`.
Se una porta è occupata, fermare il processo precedente prima di iniziare.

Le schermate si aprono con lo stesso motore Rust della preview:

```text
http://127.0.0.1:61000/?mode=preview&story=schermate--accesso--base&theme=light&density=comfortable
http://127.0.0.1:61000/?mode=preview&story=schermate--panoramica&theme=light&density=comfortable
http://127.0.0.1:61000/?mode=preview&story=schermate--importazione&theme=light&density=comfortable
http://127.0.0.1:61000/?mode=preview&story=schermate--registro&theme=light&density=comfortable
http://127.0.0.1:61000/?mode=preview&story=schermate--fatturazione&theme=light&density=comfortable
http://127.0.0.1:61000/?mode=preview&story=schermate--portafoglio&theme=light&density=comfortable
http://127.0.0.1:61000/?mode=preview&story=schermate--patrimonio&theme=light&density=comfortable
http://127.0.0.1:61000/?mode=preview&story=schermate--rendiconti&theme=light&density=comfortable
http://127.0.0.1:61000/?mode=preview&story=schermate--analisi&theme=light&density=comfortable
http://127.0.0.1:61000/?mode=preview&story=schermate--pianificazione&theme=light&density=comfortable
http://127.0.0.1:61000/?mode=preview&story=schermate--impostazioni&theme=light&density=comfortable
```

## 4. Comandi di navigazione

Attivare il lettore **prima** del browser.

**Narrator**

- Avvio/arresto: `Win+Ctrl+Invio`.
- Modalità scansione: `Caps Lock+Spazio`.
- In scansione: `H` titoli, `D` landmark, `T` tabelle, `B` pulsanti, `F` campi
  modulo. `Esc` esce dalla scansione.
- Per leggere il controllo focalizzato usare la lettura del focus del lettore;
  non serve memorizzare altri comandi.

**NVDA**

- Avvio: `Ctrl+Alt+N` (o collegamento installato).
- Modalità navigazione: `H` titoli, `D` landmark, `T` tabelle, `B` pulsanti,
  `F` campi modulo.
- Passaggio modalità focus/navigazione: `NVDA+Spazio`; uscita: `NVDA+Q`.

Se un comando non funziona nella versione installata, usare il menu del
lettore per la stessa funzione e annotare la versione.

## 5. Procedura per ogni schermata

Aprire l'URL, attendere il caricamento e svolgere sempre questi passi:

1. **Prima lettura:** il lettore annuncia un titolo principale coerente con la
   schermata e il contenuto principale; non legge il rumore della shell prima
   del contenuto.
2. **Landmark e titoli:** un solo `main`, `nav` nominate, titoli in ordine
   logico; la navigazione per titoli non salta sezioni e non ripete titoli
   identici non distinguibili.
3. **Tastiera:** Tab attraversa i controlli nell'ordine visivo; ogni controllo
   viene annunciato con ruolo e nome; il focus è sempre visibile; non ci sono
   trappole e non si torna indietro senza motivo.
4. **Controlli:** pulsanti, link, select, checkbox e campi hanno nome, stato e
   valore annunciati; i pulsanti con sola icona hanno un nome comprensibile.
5. **Tabelle e regioni:** caption e intestazioni annunciate; una regione
   scrollabile è focalizzabile e ha un nome; non si perde il contesto
   scorrendo.
6. **Grafici:** hanno nome accessibile e una tabella o un testo alternativo
   raggiungibile; nessun dato è disponibile solo come colore.
7. **Stati dinamici:** dopo un'azione, il messaggio di successo o errore viene
   annunciato e non scompare senza lasciare traccia.
8. **Privacy Mode:** attivare `Ctrl+Shift+P`; gli importi vengono annunciati
   come mascherati e il valore originale non compare nella lettura o nel DOM.
   Disattivare e verificare il ripristino.
9. **Errori:** quando presente un percorso di errore (password errata,
   import non valido, campo mancante), il messaggio è annunciato come errore e
   spiega come correggerlo.

### 5.1 Controlli specifici

| Schermata | Verifiche aggiuntive |
|---|---|
| Accesso | Etichetta della password, pulsante mostra/nascondi, errore di password errata, recupero e anteprima raggiungibili. |
| Panoramica | KPI e insight leggibili come testo; grafico Sankey con nome e tabella alternativa; silenziamento con esito annunciato. |
| Importazione | Campo file e mappatura etichettati; anteprima e righe scartate in regioni nominate; totali e stato del commit annunciati. |
| Registro | Griglia raggiungibile da tastiera; intestazioni di colonna; modifica in linea con campi etichettati; annullamento annunciato. |
| Fatturazione | Tabella partite con caption e intestazioni; stato aperta/scaduta/incassata; «Registra incasso» con esito. |
| Portafoglio | Posizioni e P/L leggibili; selettore benchmark nominato; form operazioni con etichette e conferma. |
| Patrimonio | Valori e quote leggibili; tabelle alternative di composizione e storia raggiungibili; dati mancanti dichiarati. |
| Rendiconti | Selettore «Periodo del report» distinto dal periodo globale; tabelle con caption; export PDF/Excel con «File pronto» annunciato. |
| Analisi | Grafici con nome e tabella espandibile; categorie e variazioni comprensibili senza colore. |
| Pianificazione | Progressbar con valore e importi testuali; obiettivi e mutuo leggibili; Monte Carlo etichettato come simulazione. |
| Impostazioni | Regione tassi focalizzabile e nominata; soglia insight, regole, privacy, backup e lingua etichettati. |

## 6. Registrazione e gestione difetti

Per ogni schermata annotare: esito, difetto, punto esatto, comando usato,
comportamento atteso e udito. Registrare se il difetto è riproducibile e
allega una registrazione audio/video solo se non contiene dati reali.

Classificazione:

- **Bloccante:** contenuto primario irraggiungibile, controllo senza nome,
  trappola da tastiera, Privacy Mode che espone gli importi.
- **Maggiore:** ruolo o nome errato che cambia il significato, caption o
  intestazioni mancanti, stato dinamico non annunciato, errore non spiegato.
- **Minore:** ripetizione, verbosità o ordine migliorabile senza impedire il
  compito.

Qualsiasi bloccante o maggiore aperto mantiene M5-04 `[~]`. I minori possono
restare come follow-up espliciti, ma non vanno omessi.

## 7. Esito esecuzione

Compilare solo dopo la prova reale:

```text
Data:
Tester:
Commit:
Windows:
Browser e versione:
Lettore e versione:
Tema/densità:
Zoom/display:
```

| Schermata | Esito | Difetti | Note |
|---|---|---|---|
| Accesso |  |  |  |
| Panoramica |  |  |  |
| Importazione |  |  |  |
| Registro |  |  |  |
| Fatturazione |  |  |  |
| Portafoglio |  |  |  |
| Patrimonio |  |  |  |
| Rendiconti |  |  |  |
| Analisi |  |  |  |
| Pianificazione |  |  |  |
| Impostazioni |  |  |  |

Esito complessivo: **NON ESEGUITO** / **PASS** / **FAIL**.

Firma o riferimento alla revisione:

## 8. Pulizia

Fermare Ladle e il dev server con `Ctrl+C`. L'archivio
`target/cifra-screenreader` è dimostrativo e può essere eliminato. Non
committare registrazioni con dati personali né file audio di grandi dimensioni:
riportare in questo documento solo metadati e difetti.
