# ROADMAP.md — Cifra (fase Desktop Windows)

Legenda: `[ ]` da fare · `[~]` in corso · `[x]` fatto · **[CONFERMA]** = l'agente si ferma e attende l'OK del proprietario prima di procedere.
Regola: un task = una sessione. Ogni task ha un "Fatto quando" verificabile. Niente date: conta l'ordine e i criteri.
Taglie: S (poche ore) · M (una sessione piena) · L (da spezzare in più task prima di iniziare).

**Gate L (legale/distribuzione):** nulla viene distribuito, pubblicato o venduto prima del completamento di M5-06. Fino ad allora il progetto resta ad uso personale e il repo privato.

**Binario parallelo (umano, non agente):** validazione delle regole fiscali con il commercialista (alimenta M3-06/07) e parere legale su import `.mny` e marchio (alimenta M1-14 e M5-06).

---

## M0 — Fondamenta, sicurezza, quarantena del legacy

- [ ] **M0-01 (S) Visibilità del repo remoto.** Verifica se `github.com/riccalaste-ctrl/msmoney-in-rust` è pubblico; elenca cosa espone (translated, .chm, template, asset). *Fatto quando:* report con esito e proposta (renderlo privato; valutare se serve ripulire la cronologia). **[CONFERMA]**
- [ ] **M0-02 (M) Inventario e grafo dipendenze.** Moduli, dipendenze interne (`cargo modules`/`cargo tree`), copertura reale di `translated` con `pcode_coverage` e `translated_probe`. *Fatto quando:* `docs/audit/inventario.md` con grafo e funzioni di `translated` effettivamente raggiunte.
- [ ] **M0-03 (M) Classificazione A/B/C.** Per ogni modulo: **A** originale · **B** derivato da translated · **C** translated. *Fatto quando:* tabella con motivazione e decisione (tenere / riscrivere da specifica / eliminare). **[CONFERMA]**
- [ ] **M0-04 (M) Rete di sicurezza.** Baseline: 908 test verdi; test di caratterizzazione (golden master) per `engine` e `storage` sui comportamenti che si vogliono preservare. *Fatto quando:* suite verde e riproducibile da CI locale.
- [ ] **M0-05 (M) Workspace Cargo.** Crea i crate vuoti, sposta `canon`/`model` in `cifra-domain`/`cifra-money` senza cambiare comportamento. *Fatto quando:* tutto compila, test verdi, nessun cambio di output.
- [ ] **M0-06 (M) Quarantena.** Sposta translated, egui, mny*, bin diagnostici e tools in `legacy/`; `apps/legacy-win32` congelato. *Fatto quando:* build legacy ancora funzionante; check CI "nessun `cifra-*` dipende da legacy" verde (e rosso se lo si viola, provato).
- [ ] **M0-07 (S) Rinomina e pulizia.** Crate `microsoft-money-rust` → `cifra-*`; rimozione di marchi di terzi da nomi, metadati, stringhe del nuovo codice; README e `LICENSE` provvisoria ("tutti i diritti riservati, uso personale"). *Fatto quando:* `rg -i` sui nomi vietati nel nuovo codice = 0.
- [ ] **M0-08 (S) CI locale/remota.** fmt, clippy `-D warnings`, nextest, deny, audit, controllo grafo. *Fatto quando:* un solo comando (`just ci` o `cargo xtask ci`) esegue tutto.
- [ ] **M0-09 (M) `cifra-money`.** `Money`, `Currency`, `RoundingPolicy`, parsing/formattazione italiana. *Fatto quando:* proptest su somma/ripartizione senza perdita di centesimi; esempi di DOMAIN §2.
- [ ] **M0-10 (L→M) `cifra-crypto` + SQLCipher.** Argon2id, DEK/KEK, recovery key, apertura/creazione DB cifrato, `zeroize`. *Fatto quando:* test di apertura con password giusta/sbagliata, cambio password che ri-cifra solo la DEK, recovery key funzionante; verifica che il file su disco non contenga testo in chiaro. **[CONFERMA]** parametri Argon2id.
- [ ] **M0-11 (M) `cifra-store` base.** Framework di migrazioni numerate, `app_meta`, `change_log` append-only, backup cifrato `.cifrabak` + restore. *Fatto quando:* round-trip backup→restore identico (hash), migrazioni idempotenti.
- [ ] **M0-12 (M) Scaffold Tauri v2.** Finestra, CSP rigorosa, capabilities minime, `tauri-specta`, schermata di sblocco. *Fatto quando:* l'app si avvia, nessuna richiesta di rete (verificato), binding TS generati in CI.
- [ ] **M0-13 (S) ADR e dipendenze.** Pubblica gli ADR 0001–0008 (già in bozza) e `DEPENDENCIES.md` iniziale. *Fatto quando:* ogni dipendenza ha scopo e licenza.
- [ ] **M0-14 (M) Spike design.** Font locali (Instrument Sans, Newsreader, fallback IBM Plex Mono), **prova cifre tabellari**, palette categorie `--cat-1…8` con simulazione daltonismo, token CSS, pipeline Storybook/Ladle + Playwright + axe + script contrasti. *Fatto quando:* una pagina di prova passa tutti i controlli in light/dark × 2 densità.
- [ ] **M0-15 (S) Baseline prestazioni.** Misura RAM (core + WebView2) e tempo di avvio dello scaffold; fissa le soglie reali in `ARCHITECTURE.md` §6bis. *Fatto quando:* numeri in tabella.
- [ ] **M0-16 (M) Piano di migrazione dati.** Progetta la migrazione del DB legacy (~30 tabelle) verso lo schema v2: mappa tabella→tabella, perdite note, dry-run. *Fatto quando:* documento + prototipo di dry-run su dataset sintetico. **[CONFERMA]**

**Uscita M0:** repo pulito, quarantena attiva, DB cifrato, scaffold sicuro, pipeline di qualità funzionante, report di audit approvato.

## M1 — Conti, registro, import

- [ ] **M1-01 (M) Schema v2 completo** (account, journal_entry, posting, payee, categorie, regole) + invarianti partita doppia in proptest. *Fatto quando:* nessuna scrittura sbilanciata è possibile da API.
- [ ] **M1-02 (M) Migrazione dati legacy → v2** con dry-run, report differenze e backup pre-migrazione. *Fatto quando:* su dataset sintetico i saldi per conto coincidono al centesimo.
- [ ] **M1-03 (M) Engine saldi** con saldi giornalieri materializzati e invalidazione da `change_log`. *Fatto quando:* benchmark entro soglia; test di coerenza saldi = Σ posting.
- [ ] **M1-04 (M) API comandi** conti/movimenti CRUD + **undo/redo globale**. *Fatto quando:* sequenza casuale di operazioni+undo riporta allo stato iniziale (proptest).
- [ ] **M1-05 (M) Shell UI:** barra superiore, sidebar contestuale, tema light/dark, densità, scheletro Command Palette, barra di stato. *Fatto quando:* visual QA (DESIGN_SYSTEM §11) verde.
- [ ] **M1-06 (L→2×M) Registro:** griglia virtualizzata, modifica in linea, mappa tastiera completa. *Fatto quando:* 100k righe a 60 fps; test Playwright da sola tastiera.
- [ ] **M1-07 (M) Split, autocompletamento, calcolo in linea, filtri salvabili.**
- [ ] **M1-08 (M) Import CSV** con profili banca, mappatura, anteprima, annullamento per batch.
- [ ] **M1-09 (M) Import OFX, QIF, CAMT.053.** *Fatto quando:* fixture per ogni formato; fuzzing dei parser senza panic.
- [ ] **M1-10 (M) Deduplica, riconciliazione, regole di categorizzazione** (spiegabili, deterministiche).
- [ ] **M1-11 (M) Multi-valuta base:** `fx_rate`, provider BCE opt-in, conti in valuta, conversioni a conti di conversione.
- [ ] **M1-12 (M) Sicurezza utente:** sblocco, cambio password, recovery key (UI), blocco automatico, Privacy Mode.
- [ ] **M1-13 (S) Backup/restore cifrato da UI** con test di ripristino automatico.
- [ ] **M1-14 (M) Importer `.mny` opzionale** dietro feature `legacy-mny-import` (solo lettura, **spenta** nelle build distribuibili). **[CONFERMA]** (parere legale pendente)
- [ ] **M1-15 (S) i18n e formati italiani** (nessuna stringa nel JSX; `Intl`).

## M2 — Panoramica, Sankey, budget, rendiconti

- [ ] **M2-01 (M) Rendiconti engine:** entrate/uscite per categoria/periodo/beneficiario; coerenza con saldi.
- [ ] **M2-02 (M) Dati Sankey** con invarianti Σin=Σout, nodo "Dal patrimonio" per disavanzo, aggregazione "Altro", confronto periodi.
- [ ] **M2-03 (L→2×M) `SankeyChart` UI:** drill-down, filtro al clic, tooltip, tastiera, tabella alternativa. *Fatto quando:* totale Sankey = totale rendiconto (test); a11y verde.
- [ ] **M2-04 (M) Panoramica Bento** come da DESIGN_SYSTEM §5; ogni card apre il dettaglio.
- [ ] **M2-05 (M) Budget:** per categoria, mensile/annuale, riporto, avanzamento, avvisi.
- [ ] **M2-06 (M) Scadenze e ricorrenze** (riuso `engine` se classe A, altrimenti riscrittura da DOMAIN).
- [ ] **M2-07 (M) Fatturazione gestionale** con banner "non fiscale".
- [ ] **M2-08 (M) Rendiconti UI:** per categoria, beneficiario, conto, confronto tra periodi.
- [ ] **M2-09 (M) Insight v1:** abbonamenti ricorrenti, anomalie di spesa (con spiegazione e silenziamento).
- [ ] **M2-10 (S) Revisione visiva e di prestazioni della Panoramica** (query < soglia, screenshot di riferimento).

## M3 — Investimenti

- [ ] **M3-01 (M) Schema e operazioni titoli:** acquisto, vendita, dividendo, cedola, split, commissioni, trasferimenti tra conti.
- [ ] **M3-02 (M) Provider dati:** manuale, CSV, tassi BCE; cache offline; UI di consenso rete con elenco dei simboli.
- [ ] **M3-03 (M) Lotti:** FIFO, LIFO, costo medio, lotto specifico. *Fatto quando:* golden 5.1 esatto.
- [ ] **M3-04 (M) XIRR, TWR, Modified Dietz.** *Fatto quando:* golden 4.1–4.3; proptest (XIRR di flussi con tasso noto ritrova il tasso).
- [ ] **M3-05 (M) Portafoglio UI:** posizioni, valore, P/L realizzato e latente, rendimento per periodo.
- [ ] **M3-06 (L→M) Regole fiscali come dati + simulatore "se vendo oggi" + minusvalenze.** *Fatto quando:* loader per anno; senza regola verificata la UI dice "non disponibile". **[CONFERMA]** (valori validati dal commercialista)
- [ ] **M3-07 (M) Bollo, IVAFE e report di supporto alla dichiarazione** con banner e fonti.
- [ ] **M3-08 (M) Attribuzione performance + benchmark.** *Fatto quando:* l'identità di DOMAIN §6 vale nei test.
- [ ] **M3-09 (M) Cripto:** quantità frazionarie, permute, regole dedicate.
- [ ] **M3-10 (M) Reddito passivo:** calendario dividendi/cedole/scadenze, yield on cost, previsione a 12 mesi.

## M4 — Analisi e pianificazione

- [ ] **M4-01 (M) Stato patrimoniale** con "macchina del tempo", valori reali al netto dell'inflazione, valutazioni datate di immobili/veicoli/TFR.
- [ ] **M4-02 (M) Asset allocation** per classe/area/valuta/settore, HHI, TER, look-through se dati presenti.
- [ ] **M4-03 (M) Rischio:** volatilità, max drawdown, Sharpe, correlazioni, stress test storici.
- [ ] **M4-04 (M) Ribilanciamento.** *Fatto quando:* golden 9.1.
- [ ] **M4-05 (M) Obiettivi, tasso di risparmio, fondo di emergenza.**
- [ ] **M4-06 (M) Monte Carlo e FIRE** con seme riproducibile e sensibilità.
- [ ] **M4-07 (M) Mutui:** ammortamento, estinzioni anticipate, tasso variabile. *Fatto quando:* golden 10.1.
- [ ] **M4-08 (S) Insight v2:** concentrazione e avvisi su soglie dell'utente.
- [ ] **M4-09 (L→2×M) UI di Analisi, Patrimonio e Pianificazione** con tabella alternativa per ogni grafico.

## M5 — Report, hardening, installer, Gate L

- [ ] **M5-01 (M) Report PDF/Excel** trimestrali e annuali (spike: libreria PDF Rust vs Typst; `rust_xlsxwriter`).
- [ ] **M5-02 (M) Hardening sicurezza:** threat model, fuzzing degli import, revisione della parte crittografica da parte di un terzo competente. **[CONFERMA]**
- [ ] **M5-03 (S) Benchmark con soglie bloccanti in CI.**
- [ ] **M5-04 (M) Audit di accessibilità completo** (tastiera, lettore di schermo, scalatura 200%).
- [ ] **M5-05 (M) Installer** NSIS per-utente (senza UAC) con bundler Tauri; aggiornamenti firmati; disinstallatore. Sostituisce `make_installer.py`.
- [ ] **M5-06 (L→più task) GATE L — Legale e distribuzione.**
  - rimozione/sostituzione di `translated` e `eulareg.rs` dal prodotto; rifacimento degli asset originali (guida, template, terminologia, icone);
  - ricerca di anteriorità del nome "Cifra" (UIBM, EUIPO, WIPO, app store, domini; classi 9 e 42) e decisione sul marchio;
  - parere legale sull'importer `.mny` e sul suo stato (attivo/disattivo);
  - EULA (legge italiana, diritti del consumatore, recesso, garanzia legale), informativa privacy, `THIRD_PARTY_LICENSES` (`cargo about`), SBOM;
  - certificato di firma codice (Authenticode) e firma con timestamp;
  - controllo requisiti Cyber Resilience Act (se vendi) e tutela del codice (marca temporale/deposito).
  **[CONFERMA]**
- [ ] **M5-07 (S) Rimozione del legacy dalla build di prodotto.**
- [ ] **M5-08 (M) Beta chiusa** con dati sintetici e checklist di release.

---

## Regole di avanzamento
- Un task chiuso ⇒ aggiornare lo stato qui, nello stesso commit.
- Se un task cresce oltre una sessione ⇒ spezzarlo (`M1-06a`, `M1-06b`) **prima** di continuare.
- Idee fuori ambito ⇒ `docs/BACKLOG.md`, mai nel task corrente.
- Fuori ambito di questa fase: mobile, tablet, cloud/sync, SdI/fatturazione elettronica, consulenza personalizzata.
