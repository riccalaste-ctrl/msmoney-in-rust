# Parità funzionale — Money 2000 originale → Rust

## Criterio

La parità è misurata su ciò che l'utente vede e fa: dati, struttura, menu,
terminologia, calcoli e flussi. Non è una traduzione binaria delle 135.000
funzioni del corpus (135.002 righe, di cui 2 non-funzioni): è una riscrittura
Rust verificata sui dati reali di
`sample.mny`, sulle risorse PE (menu/dialoghi) e su test ripetibili.

## Dati

| Entità | Originale (`sample.mny`) | Rust | Verifica |
|---|---|---|---|
| Conti | 11 | 11 | `--self-check`, test `seed_completo` |
| Operazioni | 701 | 701 | conteggio DB e `legge_conteggi_reali` |
| Categorie | 106 | 106 | `seed_completo` |
| Titoli | 62 | 62 | `seed_completo` |
| Posizioni | 5 | 5 | `--self-check` |
| Saldo patrimonio | L. 565.600.000 | L. 565.600.000 | schermata Panoramica |

Il seed è congelato in `assets/seed.json`; `assets/sample.mny` resta come
riferimento e per i test del parser.

## Interfaccia

| Area originale | Rust | Stato |
|---|---|---|
| Barra menu File/Modifica/Vai a/Preferiti/Strumenti/? | `ui/app.rs::menu_bar` | completo |
| Barra strumenti (Nuovo, Salva, Stampa, Preferiti, Guida) | `toolbar` | completo |
| Navigazione sinistra (Attività, 7 voci + Guida) | `Page::NAV` (11 voci) | completo |
| Registro con saldo progressivo | `views::register` | completo |
| Nuova operazione (conto, data, descrizione, importo, categoria, trasferimento, assegno, memo, riconciliata) | `TxForm` | completo |
| Operazioni frazionate (più categorie per movimento) | `SplitForm` + `tx_splits` | completo |
| Fattura PDF con cedente/destinatario, righe IVA e totali | `invoice_pdf` | completo |
| Elenco conti raggruppato con subtotali | `views::accounts` | completo |
| Categorie gerarchiche | `views::categories` | completo |
| Budget mensile con proiezione | `views_more::budget` | completo |
| Portafoglio e quotazioni | `views_more::portfolio` | completo (colonne scelte e ordinate, raggruppamento per conto/tipo/valuta, cambio quote 25615 con frazionamento persistente) |
| Prestiti e ammortamento | `views_more::loans` | completo |
| Rettifica di una posizione | `InvestForm` (tipo «Rettifica») | completo |
| Procedura guidata acquisto/vendita | `InvestWizardForm` | completo |
| Import CSV | `csv::import` | completo |
| Export OFX | `ofx::export` | completo |
| Imposta fattura (dati del cedente) | `Dialog::InvoiceSetup` | completo |
| Apri e archivi recenti | `MoneyApp::open_archive` | completo |
| Grafici della Panoramica | `views::home` | completo |
| Rendiconti (conto economico, patrimonio, flusso, fisco) | `views_more::reports` | completo (confronto anno, grafico categorie, rendiconti salvati, filtro voci) |
| Scadenze/pagamenti programmati | `views_more::scheduled` | completo (intervallo, rate, salto, auto) |
| Convertitore valute | `views_more::tools` | completo |
| Guida offline (F1) | `views_more::help` | completo (147 argomenti) |
| Informazioni su Money | `Dialog::About` | completo |
| Catalogo finestre originali | `ui::dialogs_catalog` | 676 template, 238 voci, 6.806 controlli: anteprima interattiva; colonne, raggruppamento e cambio quote del portafoglio già cablati |

## Comandi e formati

| Funzione | Originale | Rust |
|---|---|---|
| Apertura `.mny` | Jet/MSISAM | parser nativo `mny.rs` (conti, titoli, giacenze e movimenti investimento, offline) |
| Backup `.mbf` | copia archivio | `VACUUM INTO` su SQLite |
| Import QIF | supportato | `qif::import` (frazioni, trasferimenti) |
| Export QIF | supportato | `qif::export` |
| Export CSV | supportato | `Db::export_csv` |
| Report CSV | stampa/IE | `export_current_report` |
| Import CSV | supportato | `csv::import` (colonne IT/EN, separatore automatico) |
| Export OFX | supportato | `ofx::export` (OFX 1.02, rileggibile dal parser) |
| Ricorrenze | pagamenti automatici | `Scheduled`: intervallo, numero rate, salto, pagamento automatico all'avvio |
| Riconciliazione | sì | dialogo con saldo estratto, selezione e differenza |
| Valute | ITL/EUR/USD | `engine/currency.rs` |

## Calcoli verificati

- **Ammortamento**: somma quote capitale == capitale finanziato; residuo finale
  zero; francese/italiano/scalare; estinzione anticipata con risparmio interessi.
- **Patrimonio**: attività − passività == patrimonio netto; conti + portafoglio.
- **Conto economico**: entrate − spese == risultato; categorie di trasferimento
  escluse dai totali.
- **IRPEF**: scaglioni 2026 applicati al reddito in euro; oneri deducibili dalle
  categorie sanitarie/previdenziali/assicurative/mutuo.
- **Cambio lira/euro**: 1 EUR = 1936,27 ITL (irrevocabile).

## Differenze dichiarate

1. **Look**: la palette, i riquadri e i menu riprendono l'originale, ma il
   rendering è egui: non è un pixel-perfect clone dello stile Windows 98.
2. **Guida**: 147 argomenti testuali incorporati, senza motore HTML/IE (le
   pagine HTM originali non vengono renderizzate).
3. **Stampa**: PDF nativo e CSV, non il motore di stampa IE5.
4. **Online**: le quotazioni si scaricano davvero, da Yahoo Finance (HTTPS),
   con il ticker digitato dall'utente e la conversione nella valuta base; in
   alternativa il prezzo si scrive a mano nella stessa finestra. Non esiste
   più nulla che parli con i server Microsoft: la sincronizzazione bancaria
   resta l'import OFX/QFX con riconciliazione.
5. **Funzioni chiuse in questa sessione**: riconciliazione automatica proposta
   dall'estratto, pagamento automatico delle rate del prestito, tutti i comandi
   di `MENU 1000` (vedi sotto). Restano fuori solo i servizi in linea, morti
   insieme ai server Microsoft del 2000, e l'import DOCN.

## Evidenze

- `cargo test`: 401 test, 0 falliti, 1 di rete ignorato (408 verdi con integrazioni, binari e doc-test).
- `--self-check`: JSON con `ok:true` e conteggi.
- `screenshots/page_*.png`: 11 pagine renderizzate.
- `screenshots/v4_new_scheduled.png`: dialogo scadenza con intervallo, rate,
  preavviso, pagamento automatico e anteprima delle prossime date.
- `screenshots/v4_scheduled_final.png`: lista con ricorrenza, rate residue e
  stato automatico; `v4_scheduled_menu.png`: salto/eliminazione.
- `screenshots/v4_reports_seed_compare.png`: conto economico con confronto
  sull'anno precedente e variazione; `v4_reports_chart2.png`: grafico delle
  spese per categoria.
- Test UI: operazione salvata (702ª) e poi rimossa; scadenza creata, registrata
  e avanzata al mese successivo; pagamento automatico eseguito all'avvio
  (`1 pagamenti automatici registrati all'avvio`).

## Finitura visiva 1:1 (2026-10-18)

Ricostruita dalle risorse originali, non a occhio:

- **Menu**: le sei voci di `MENU 1000` di `mnyob99.dll` (File, Modifica, Vai a,
  Preferiti, Strumenti, ?) con le etichette, l'ordine e le scorciatoie
  originali; le voci che richiedono Internet o componenti non reimplementati
  restano visibili ma disattivate.
- **Cromo**: faccia `#D4D0C8`, luci `#FFFFFF`, ombre `#808080`/`#404040`, blu di
  selezione `#000080`, nessun angolo arrotondato.
- **Testate**: tinte piatte della tavolozza web-safe di Money (`#336633` conti,
  `#003366` pagamenti, `#336666` fatturazione) con la trama di archi
  concentrici al posto delle sfumature moderne.
- **Tabelle**: intestazioni su banda grigia con righe 3D, righe bianche senza
  banding, importi neri in entrata e rossi in uscita.
- **Dialoghi**: barra del titolo blu con testo bianco in grassetto e pulsante
  di chiusura a rilievo, etichette allineate a destra, campi bianchi incavati.
- **Carattere**: Microsoft Sans Serif 11 px (fallback Tahoma), il più vicino a
  MS Sans Serif 8 pt del 1999.
- **Barra del titolo**: disegnata dall'app (decorazione di sistema disattivata)
  con gradiente `#000080` → `#1084D0`, testo bianco in grassetto, trascinamento,
  doppio clic per ingrandire e pulsanti riduci/ingrandisci/chiudi a rilievo.
  La finestra resta ridimensionabile (stile `WS_THICKFRAME` verificato).
- **Linguette interne**: anche Fatture, Rendiconti e Scadenze usano linguette 3D
  (attiva bianca, inattive a rilievo) invece delle etichette piatte.

Prove: `screenshots/v11_title.png`, `v11_max.png`, `v11_restored.png`,
`v12_invoices.png`, `v12_scheduled.png`, `v10_dialog.png`, `v10_vaia_sub.png`,
`v9_home.png`, `v9_reports.png`, `v8_register.png`.

## Ultimo blocco (2026-10-19)

- **Rettifica**: quote e costo si correggono senza denaro e senza plusvalenza
  (`InvestKind::Adjust`, test `rettifica_aggiunge_quote_e_costo` e
  `rettifica_di_solo_costo`).
- **Wizard**: acquisto/vendita in tre passi con riepilogo finale.
- **CSV**: import con mappatura delle colonne e separatore automatico
  (4 test); **OFX**: export 1.02 riletto dallo stesso parser (1 test).
- **Panoramica**: grafico patrimonio a dodici mesi e torta delle spese.
- **Imposta fattura**: dati del cedente persistiti e usati nel PDF
  (test `intestazione_fattura_dal_cedente`).
- **Archivi**: Apri, Apri recente (5), e correzione del seed che riempiva un
  archivio vuoto riaperto.

Prove: `cargo test` 125/125; catture `r50_home.png`, `r53`-`r55` (wizard),
`r56`/`r58` (rettifica), `r60`/`r61` (imposta fattura).

## Prossimi passi per aumentare la parità

1. Cattura di riferimento dell'originale in VM per misurare i pixel delle
   singole schermate (oggi il confronto è sulle risorse e sulle GIF della guida).
2. Dialoghi di investimento avanzato (rettifica interessi) con procedura
   guidata come l'originale; il cambio quote 25615 è ora cablato.

## Riferimento reale (2026-10-18)

L'originale parte su questa macchina da `Money2000_Portable\msmoney.exe`.
Confronto diretto su `screenshots/orig_home.png`, `orig_accounts3.png`,
`orig_invest.png`:

- fascia unica toolbar+linguette `#5B5B5B` con aree in bianco;
- pannello laterale nero/#373737, testata area, link bianchi;
- testate a gradiente bianco → colore area con trama bianca a destra;
- Panoramica a cinque colonne, finestra 1280×716.

Allineati il 2026-10-18: colonne uguali della Panoramica, barra del titolo
nativa (Aero Snap, doppio clic, trascinamento), riconciliazione automatica
proposta dall'estratto, pagamento automatico delle rate del prestito, arte
fotografica del pannello laterale e larghezze dei dialoghi ricavate dai
template `RT_DIALOG` (Riconcilia 408 px, Nuovo prestito 411, Condizioni 393,
Titolo 435, Informazioni 563, Budget 473, Fraziona 387).
Ancora da allineare: disposizione interna dei dialoghi controllo per controllo
e verifica visiva dell'ombra di sistema su Windows 11.

## Comandi di `MENU 1000`: 100% presenti e attivi (2026-10-18)

Confronto voce per voce con `..\..\microsoft money originale aggiornato\verifica-2026-10-18\ui\menus\mnyob99.txt`. Nessuna
voce resta disattivata: dove il servizio originale non esiste più il comando fa
la stessa cosa con mezzi locali, e lo dichiara.

| Voce originale | Cosa fa oggi |
|---|---|
| Nuovo file (Ctrl+N) | `Db::open_blank`: archivio vuoto, 0 conti |
| Password... | gate SHA-256 all'avvio, schermata di sblocco |
| Archivia... | istantanea etichettata delle operazioni in `archive` |
| Esporta nel Rendiconto fiscale... | CSV del riepilogo IRPEF |
| Imposta stampante | formato, orientamento, margine, invio alla stampante |
| Imposta assegni / Stampa assegni | libretto + PDF con importo in lettere |
| Stampa fattura | PDF della fattura più recente |
| Annulla (Ctrl+Z) | istantanea del database prima di ogni cancellazione |
| Taglia/Copia/Incolla | appunti interni sulle operazioni del registro |
| Indietro/Avanti (Alt+frecce) | cronologia di navigazione a 30 passi |
| Aggiungi/Scegli preferiti | elenco persistente in `settings`, ripopolato all'avvio |
| Trova e sostituisci | descrizione, memo e categorie, con parola intera |
| Sincronizza / Connetti / Disconnetti / Accesso Web / Connessione | dialogo "Servizi in linea" che spiega la modalità offline |
| Aggiorna informazioni via Internet | aggiornamento quotazioni da Yahoo Finance (HTTPS), oppure prezzo digitato nella stessa finestra |
| Personalizza i Consigli di Money | tre interruttori onorati dal Portafoglio |
| Opzioni | valuta, dettaglio pagine, stampa, password, percorso archivio |
| Microsoft sul Web / Video introduttivi | argomenti della guida locale pertinenti |
| Ordering Checks / Informazioni per l'acquisto | impostazioni assegni / stato offline |

Scorciatoie cablate: Ctrl+N, Ctrl+Shift+N, Ctrl+Z, Ctrl+X, Ctrl+C, Ctrl+V,
Ctrl+Shift+T, Ctrl+K, Ctrl+Shift+O/A/I/P/C/R, Alt+freccia, F1.
