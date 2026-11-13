# Audit funzioni — Microsoft Money 2000 (replica Rust)

Data: 4 novembre 2026. Riferimento: `money aggiornato` e catture certificate in
`screenshots/orig/`. Questo foglio segue l'ordine in cui l'utente incontra le
funzioni: menu, aree, linguette, link, pulsanti e moduli.

Legenda: **OK** = comportamento verificato nella replica; **Corretto** = era
sbagliato o inerte ed è stato sistemato in questa passata; **Offline** = il
servizio originale non esiste più e la replica lo dice esplicitamente, senza
un clic muto; **n/d** = dato non disponibile, mostrato come tale.

## Icona e distribuzione

| Punto | Riferimento | Replica | Stato |
|---|---|---|---|
| Icona della finestra | Icona Money nel gruppo risorse di `msmoney.exe` | `assets/money.ico` estratto dal gruppo originale, incorporato da `build.rs` in shell e setup | Corretto |
| Icona dell'installer | Icona Money | `Setup.exe` e installer finale con la stessa risorsa | Corretto |
| Collegamenti | Icona dell'eseguibile | I collegamenti puntano a `MSMONEY.EXE`, che porta la risorsa | Corretto |

## Menu File

| Voce | Riferimento | Replica | Stato |
|---|---|---|---|
| Nuovo conto | Apre la creazione conto | `FormKind::AccountNew` | OK |
| Nuovo file | Crea un archivio vuoto | `FormKind::NewFile` | OK |
| Apri | Apre `.mny`/`.db` | `Act::OpenArchive` | OK |
| Password | Imposta o toglie la protezione | `FormKind::Password` | OK |
| Backup | Salva una copia | `Act::Backup` | OK |
| Ripristina backup | Ripristina un backup scelto | `Act::RestoreBackup` → `app.restore_from` | Corretto |
| Archivia | Archivia le operazioni | `Act::Archive` → `db.archive` | Corretto |
| Importa | Importa QIF/MNY | `Act::ImportQif` / `Act::OpenArchive` | OK |
| Esporta rendiconto fiscale | CSV fiscale | `Act::ExportTax` → `app.export_tax` | Corretto |
| Imposta grafici e rendiconti | Modulo stampa | `FormKind::Printer` | OK |
| Stampa | Anteprima/PDF | `Act::PrintPage` | OK |
| Esci | Chiede conferma | `WM_CLOSE` | OK |

## Menu Modifica, Vai a, Preferiti

| Voce | Riferimento | Replica | Stato |
|---|---|---|---|
| Annulla | Ripristina l'ultima eliminazione | `Act::Undo` | OK |
| Taglia / Copia / Incolla | Appunti interni | `Act::TxCut/Copy/Paste` | OK |
| Indietro / Avanti | Cronologia pagine | `Act::Back/Forward` | OK |
| Schermata principale, Conti, Pagamenti, Fatturazione, Investimenti, Pianificazione, Categorie, Rendiconti | Aprono l'area | `Act::Go(Page::…)` | OK |
| Aggiungi ai preferiti | Aggiunge la pagina | `Act::Favorites` | OK |
| Scegli conti preferiti | Sceglie fino a tre conti della schermata | `Act::FavoriteChoose` → `FormKind::FavoriteAccount` | Corretto |

## Menu Strumenti

| Voce | Riferimento | Replica | Stato |
|---|---|---|---|
| Trova e sostituisci | Cerca e sostituisce nei testi | `FormKind::Find` | OK |
| Calcolatrice | Calcola | `FormKind::Calculator` | OK |
| Creazione fatture | Apre Fatturazione | `Act::Go(Page::Invoices)` | OK |
| Gestione contatti | Servizio chiuso | `Act::OnlineService` con messaggio | Offline |
| Connetti / Disconnetti | Servizio chiuso | `Act::OnlineService` | Offline |
| Accedi ai dati sul Web / opzioni Internet | Servizio chiuso | `Act::OnlineService` | Offline |
| Aggiorna informazioni via Internet | Scarica quotazioni | `Act::UpdateQuotes` | OK |
| Personalizza Consigli di Money | Modulo consigli | `FormKind::Advice` | OK |
| Opzioni | Valuta e archivio | `FormKind::Options` | OK |

## Menu ?

| Voce | Riferimento | Replica | Stato |
|---|---|---|---|
| Guida in linea | Apre la Guida | `Act::Help` (F1) | OK |
| Informazioni per l'acquisto | Argomento locale | `Act::HelpTopic` | Corretto |
| Microsoft sul Web | Servizio chiuso | `Act::OnlineService` | Offline |
| Video introduttivi | Argomento locale | `Act::HelpTopic` | Corretto |
| Informazioni su Microsoft Money | Finestra versione/archivio | `Act::About` | OK |

## Area Investimenti

| Punto | Riferimento | Replica | Stato |
|---|---|---|---|
| Scheda Portafoglio | Tabella del portafoglio | `InvestTab::Portfolio` | OK |
| Visualizza intero portafoglio | Tabella Portafoglio | `Act::InvestTab(0)` | Corretto |
| Analizza portafoglio | «Verifica portafoglio» con due torte e rendimento | `Act::PortfolioAnalysis` | Corretto |
| Scheda Conti | Elenco conti investimenti | `InvestTab::Accounts` | OK |
| Visualizza i conti investimenti | Pagina Conti | `Act::InvestTab(1)` | Corretto |
| Scheda Ricerca | Ricerca titoli | `InvestTab::Search` con pagina vera | Corretto (deviazione voluta: l'originale lasciava la scheda inerte) |
| Ricerca Yahoo | Simbolo, nome, mercato, tipo | `quotes::search_securities` in thread, `WM_SECURITY_SEARCH` | OK |
| Clic su un risultato | Pagina Yahoo del titolo | `quotes::quote_url` + browser | Corretto |
| Cerca sul Web | Ricerca Yahoo | `quotes::lookup_url` + browser | Corretto |
| Utilizza investimenti | Pagina Conti | `Act::InvestTab(1)` | Corretto |
| Aggiorna prezzi | Quotazioni in linea | `Act::UpdateQuotes` | OK |
| Aggiungi investimento | Acquisto/vendita | `FormKind::TradeNew` | OK |
| Visualizza | Colonne e raggruppamento | `FormKind::PortfolioView` | OK |
| Servizi in linea (In linea) | Servizio chiuso | `Act::Info` con spiegazione | Offline |
| Verifica: totale e cinque categorie | Investimenti, Prestiti, Debiti, Contanti, Altri investimenti | `engine::portfolio_analysis` | Corretto |
| Verifica: tipi di titolo | Seconda tabella e seconda torta | `Analysis.types` | Corretto |
| Verifica: rendimento | Anno corrente e ultimi 12 mesi | XIRR sui flussi, `n/d` se insufficienti | Corretto |
| Preferenze portafoglio | Conti inclusi, ordine, raggruppamento, colonne | `settings` | OK |

## Fatturazione e prodotti

| Punto | Riferimento | Replica | Stato |
|---|---|---|---|
| Nuova fattura | Crea una fattura | `FormKind::InvoiceNew` | OK |
| Nuovo soggetto | Rubrica clienti/fornitori | `FormKind::PartyNew` | OK |
| Segna pagata / riaperta | Cambia lo stato | `Act::InvoicePay` | OK |
| Elimina fattura | Elimina il documento | `Act::InvoiceDelete` | OK |
| Prodotti e servizi | Catalogo usabile | `InvoiceTab(3)` + `ProductEdit` | Corretto |
| Nuovo/modifica prodotto | Nome, unità, prezzo, IVA | `engine::products`, persistito in `settings` | Corretto |
| Scelta prodotto in fattura | Precompila descrizione, prezzo e IVA | Campo «Prodotto» di `InvoiceNew` | Corretto |
| Elimina prodotto | Toglie la voce dal catalogo | `Act::ProductDelete` | Corretto |
| Aliquote IVA | Registro per aliquota | Scheda Registro IVA | OK |

## Pianificazione

| Punto | Riferimento | Replica | Stato |
|---|---|---|---|
| Crea piano finanziario | Obiettivo, importo, data | `Act::PlanNew` → `FormKind::FinancialPlan` | Corretto |
| Piani salvati | Elenco nella pagina | `engine::planning`, persistito in `settings` | Corretto |
| Proiezione | Data prevista al ritmo mensile | `Plan::projected_date`, `n/d` senza versamenti | Corretto |
| Fabbisogno | Versamento necessario alla data | `Plan::required_monthly` | Corretto |
| Modifica / elimina piano | Riapre o rimuove l'obiettivo | `Act::PlanEdit` / `PlanDelete` | Corretto |
| Crea budget | Apre il budget | `Act::Go(Page::Budget)` | OK |
| Scadenze e debiti | Pagine esistenti | `Scheduled`, `Loans` | OK |

## Verifica

- `cargo test` della libreria: esito riportato in `.superpowers/sdd/parita-funzionale/progress.md`.
- Build `shell_native` e `setup`: esito nel ledger.
- Icona dei tre eseguibili: `tools/verify_icon.py`.
- Catture delle pagine: `tools/shell_pages.py` su Portafoglio, Verifica e Ricerca.
