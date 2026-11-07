# Parità funzionale Money 2000 — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: use `executing-plans` and implement task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. No commits in this run: the user has not authorized them.

**Goal:** Rendere il guscio nativo coerente con «Money aggiornato»: icona, navigazione distinta Portafoglio/Verifica, ricerca Yahoo, menu nativo attivo, prodotti e piano finanziario.

**Architecture:** Il prodotto è `src/bin/shell_native.rs` con UI GDI in `src/ui/shell/`. Le pagine dichiarano `Act`; `Shell::activate` è l'unico punto che li esegue. I calcoli nuovi vanno in `src/engine/` e sono testabili senza finestra. La ricerca usa il pattern esistente `std::thread` + `mpsc` + `WM_QUOTES`.

**Tech Stack:** Rust 2021, Win32/GDI, SQLite (`rusqlite`), `ureq`, `serde_json`, toolchain GNU, `windres`.

**Spec:** `docs/superpowers/specs/2026-11-04-moduli-locali.md`; riferimento funzionale `money aggiornato/docs/verifica-portafoglio.md` e `money aggiornato/work/analizza-portafoglio.png`.

## Global Constraints

- Non modificare l'app egui se non per compilare: il prodotto è il guscio nativo.
- Nessuna installazione reale, nessun commit/push.
- Ogni nuova funzione deve avere un test puro quando il calcolo vive fuori dalla UI.
- Le voci online chiuse devono dare un messaggio esplicito, mai un clic muto.
- La valuta mostrata segue `MoneyApp::settings_currency`.

## Review Focus

- Archivio senza posizioni: la Verifica non deve dividere per zero né disegnare torte vuote.
- Query Yahoo con spazi/caratteri speciali: URL codificato una sola volta.
- Menu con archivio bloccato: i nuovi comandi non devono leggere dati prima della password.
- Icona assente su build non-Windows: il build non deve fallire per una risorsa Windows.
- Prodotto/piano con importi non numerici: il form deve rifiutare, non salvare zeri silenziosi.

---

### Task 1: Icona e risorse

**Files:**
- Create: `assets/money.ico`, `assets/money.rc`, `build.rs`, `tools/extract_money_icon.py`
- Modify: `src/ui/shell/window.rs`, `src/bin/setup/window.rs`, `src/ui/shell/win32.rs`
- Test: `tools/verify_icon.py` (controllo PE) + build

- [ ] Estrai il gruppo `RT_GROUP_ICON` con più immagini da `money aggiornato/work/payload/System/msmoney.exe`.
- [ ] Scrivi un ICO valido con le 4 immagini e collegalo con `windres` in `build.rs`.
- [ ] Imposta `hIcon`/`hIconSm` nelle due finestre.
- [ ] Verifica che i tre EXE contengano `RT_GROUP_ICON` e che `ExtractAssociatedIcon` restituisca un'icona non vuota.

### Task 2: Routing Investimenti

**Files:**
- Modify: `src/ui/shell/investimenti.rs`, `src/ui/shell/commands.rs`
- Test: test interno `ui::shell::investimenti`

- [ ] Aggiungi `Tab::Analysis`, titolo «Verifica portafoglio», `slot() = Some(0)`.
- [ ] Aggiungi `Act::PortfolioAnalysis`; `activate` imposta `page = Investments`, `invest_tab = Analysis`.
- [ ] `Visualizza intero portafoglio` → `InvestTab(0)`; `Analizza portafoglio` → `PortfolioAnalysis`; `Utilizza investimenti` → `InvestTab(1)`; Ricerca → `InvestTab(2)`.
- [ ] Test: le azioni sono diverse e i titoli pure.

### Task 3: Motore Verifica portafoglio

**Files:**
- Create: `src/engine/portfolio_analysis.rs`
- Modify: `src/engine/mod.rs`
- Test: `src/engine/portfolio_analysis.rs` (unit test)

- [ ] Definisci `Analysis`, `AllocationRow`, `TypeRow`, `analyze(accounts, holdings, txs, today)`.
- [ ] Categorie: Investimenti, Prestiti, Debiti, Contanti, Altri investimenti.
- [ ] Tipi: raggruppa `HoldingView.kind`.
- [ ] Rendimento XIRR per anno corrente e ultimi 12 mesi; `None` se i flussi non bastano.
- [ ] Test: totale = somma, percentuali 100, archivio vuoto, XIRR semplice.

### Task 4: Pagina Verifica portafoglio

**Files:**
- Modify: `src/ui/shell/investimenti.rs`, `src/ui/shell/paint.rs`
- Test: `tools/shell_pages.py` (cattura) + test di rendering puro se estraibile

- [ ] Disegna titolo, data, sezione «Allocazione portafoglio investimenti corrente», tabella e torta.
- [ ] Disegna «Il portafoglio è suddiviso nei seguenti tipi di investimento», tabella e torta.
- [ ] Disegna «Rendimento» con anno corrente e ultimi 12 mesi.
- [ ] Usa `format::money` e la palette della cattura; archivio vuoto: testo esplicito.

### Task 5: Ricerca Yahoo

**Files:**
- Modify: `src/engine/quotes.rs`, `src/ui/shell.rs`, `src/ui/shell/commands.rs`, `src/ui/shell/forms.rs`, `src/ui/shell/investimenti.rs`, `src/ui/shell/quotes_ui.rs`
- Test: `src/engine/quotes.rs` (URL), `src/ui/shell/investimenti.rs` (routing)

- [ ] Aggiungi `lookup_url(query)` e `quote_url(symbol)` pubblici e testati.
- [ ] Aggiungi stato `search_*` e `WM_SEARCH` alla shell.
- [ ] `FormKind::YahooSearch`: un campo query; su OK avvia `search_securities` in un thread.
- [ ] La pagina Ricerca mostra stato, risultati e link; clic su risultato apre il browser.
- [ ] Apri la ricerca Yahoo esterna con un pulsante.

### Task 6: Menu nativo e funzioni esistenti

**Files:**
- Modify: `src/ui/shell/window.rs`, `src/ui/shell/commands.rs`, `src/ui/shell/forms.rs`
- Test: `src/ui/shell/commands.rs` (mappatura), prova manuale `shell_pages.py`

- [ ] Attiva Ripristina backup, Archivia, Esporta rendiconto fiscale, Scegli conti preferiti.
- [ ] Attiva Connetti/Disconnetti, contatti, Web, video, acquisto, assegni con messaggi/help locali.
- [ ] Aggiungi gli ID liberi e i rami in `handle_menu`; nessun ID attivo senza handler.
- [ ] Test: ogni nuovo ID produce un `Act` o un messaggio.

### Task 7: Prodotti e Piano finanziario

**Files:**
- Create: `src/engine/catalog.rs`, `src/engine/planning.rs`
- Modify: `src/engine/mod.rs`, `src/ui/shell/attivita.rs`, `src/ui/shell/forms.rs`, `src/ui/shell/commands.rs`
- Test: unit test dei due motori

- [ ] Catalogo in `settings` (`products` JSON), CRUD, elenco in Fatturazione, scelta in fattura.
- [ ] Piano in `settings` (`financial_plans` JSON), form obiettivo/importo/data/risparmio/versamento, proiezione.
- [ ] Test: round-trip JSON, proiezione, validazione importi.

### Task 8: Verifica finale

- [ ] `cargo test` completo.
- [ ] `cargo build --release --bins`.
- [ ] `embed_help.py`, `make_installer.py`.
- [ ] Controllo icona dei tre EXE.
- [ ] `shell_pages.py` per Portafoglio, Verifica, Ricerca, menu.
- [ ] Aggiorna `AUDIT_FUNZIONI.md` con gli esiti.
