# ARCHITECTURE.md — Cifra

Stato: v1.0 (bozza approvata dal proprietario). Ogni scostamento richiede un ADR.

## 1. Principi
1. **Local-first**: i dati vivono sul dispositivo, cifrati. La rete è opzionale e opt-in.
2. **Il core non sa nulla dell'interfaccia.** Un solo strato (`cifra-api`) espone comandi tipizzati ai front-end.
3. **Il libro contabile è la verità**; ogni report (rendiconti, Sankey, patrimonio) è derivato e deve quadrare al centesimo.
4. **Calcoli deterministici e verificabili**: aritmetica esatta, golden test indipendenti.
5. **Sync-ready senza sync**: ID, change log e cifratura lato client progettati ora; trasporto deciso dopo.
6. **Strangler**: il vecchio sistema si assottiglia dall'interno; il nuovo cresce a fianco.

## 2. Struttura del repository (target)

```
cifra/
├─ Cargo.toml                  # workspace
├─ AGENTS.md
├─ crates/
│  ├─ cifra-money/             # Money, Currency, Decimal, RoundingPolicy
│  ├─ cifra-domain/            # entità, invarianti partita doppia, regole pure
│  ├─ cifra-crypto/            # Argon2id, KEK/DEK, cifratura backup, keychain OS
│  ├─ cifra-store/             # SQLCipher, migrazioni, repository, change_log
│  ├─ cifra-engine/            # saldi, rendiconti, flussi Sankey, stato patrimoniale, budget
│  ├─ cifra-invest/            # lotti, XIRR/TWR, attribuzione, rischio, ribilanciamento, fiscalità
│  ├─ cifra-plan/              # obiettivi, Monte Carlo, FIRE, mutui, fondo emergenza
│  ├─ cifra-import/            # CSV/OFX/QIF/CAMT.053, profili banca, dedup, riconciliazione, regole
│  ├─ cifra-market/            # provider quotazioni/cambi, cache offline, consenso rete
│  ├─ cifra-report/            # PDF ed Excel
│  └─ cifra-api/               # comandi, DTO, errori, generazione tipi TypeScript
├─ apps/
│  ├─ cifra-desktop/           # Tauri v2 + React + TS + Tailwind
│  └─ legacy-win32/            # guscio GDI esistente (CONGELATO)
├─ legacy/                     # QUARANTENA: translated, egui-reference, mny*, tools python
├─ rules/                      # regole fiscali per anno (dati, con fonte e data verifica)
├─ fixtures/                   # dataset sintetici (conti, banche, titoli)
├─ golden/                     # valori attesi calcolati in modo indipendente + script
└─ docs/                       # ARCHITECTURE, DESIGN_SYSTEM, DOMAIN, ROADMAP, adr/
```

**Regola di dipendenza** (verificata in CI con `cargo metadata` + script):
`money → domain → store → engine/invest/plan/import/market/report → api → desktop`.
Nessuna freccia all'indietro. Nessun `cifra-*` verso `legacy/*`. L'unica eccezione prevista è un crate
`cifra-mny-import` (opzionale, feature `legacy-mny-import`, **disattivata nelle build distribuibili** finché non c'è parere legale — Gate L).

## 3. Mappa dal codice esistente al nuovo

| Esistente | Destino | Note |
|---|---|---|
| `src/canon` | `cifra-domain` (contratto) | Congelare l'API come punto di separazione dati/UI. |
| `src/storage.rs` (~30 tabelle) | `cifra-store` | Schema v2 con migrazione dal vecchio; SQLCipher. |
| `src/engine` (prestiti, rendiconti, valute, fatture) | `cifra-plan` / `cifra-engine` | Solo se classe A. Se B/C: riscrittura da specifica. |
| `src/ui/shell` (GDI) | `apps/legacy-win32` | Congelato. Usa `cifra-api` solo se serve per il periodo transitorio. |
| `src/ui` (egui) | `legacy/egui-reference` | Congelato, poi eliminato. |
| `src/translated` | `legacy/translated` | Quarantena. Misurare copertura (`pcode_coverage`, `translated_probe`). |
| `mny.rs`, `mny_crypt.rs` | `legacy/cifra-mny-import` | Sola LETTURA/import. Feature spenta di default. |
| `mny_write.rs` | **non migrato** | Scrivere .mny non serve al prodotto. |
| `src/bin/*` (diagnostici) | `legacy/bin` o `xtask` | Tenere solo ciò che serve a CI/QA. |
| `tools/*.py` (154) | `legacy/tools` | Archiviare; riusare solo per generare fixture. |
| `tools/make_installer.py` | sostituito dal bundler Tauri (NSIS, per-utente) | Firma Authenticode a Gate L. |

## 4. Modello dati (schema v2, concettuale)

**Partita doppia interna, interfaccia a registro semplice.** L'utente vede "da/a, importo, categoria"; sotto, ogni
operazione è una `journal_entry` bilanciata.

- `account(id, parent_id, kind[asset|liability|income|expense|equity|security_holding], name, currency, opened_on, closed_on, meta)`
- `journal_entry(id, booked_on, value_on, payee_id, memo, status[pending|cleared|reconciled], source[manual|import|rule|system], import_batch_id)`
- `posting(id, entry_id, account_id, amount_minor, currency, quantity, unit_price, fx_rate_id, lot_id)`
- **Invarianti** (test property-based obbligatorio): per ogni `journal_entry` e per ogni valuta, Σ `amount_minor` = 0; i cambi passano da conti di conversione (modello a conti, stile Beancount/GnuCash); le differenze di arrotondamento vanno nel conto tecnico `Equity:Arrotondamenti` con soglia massima.
- `security(id, isin, ticker, name, kind[stock|etf|bond|fund|crypto|other], currency, ter, domicile, meta)`
- `lot(id, security_id, account_id, opened_entry_id, qty_open, unit_cost, cost_currency, acquired_on)` e `lot_disposal(lot_id, entry_id, qty, proceeds_minor, method)`
- `price(security_id, on, value, currency, source, fetched_at)` · `fx_rate(on, base, quote, value, source)` (ultimo giorno BCE e serie storiche Yahoo Finance opt-in)
- `budget`, `scheduled_item` (scadenze/ricorrenze), `loan`, `goal`, `allocation_target`, `invoice` (gestionale, non fiscale), `payee`, `category_rule`, `import_batch`, `import_row` (con hash per deduplica)
- `asset_valuation(id, kind[property|vehicle|pension|tfr|receivable|other], valued_on, value_minor, currency, source)` per lo stato patrimoniale non transazionale.
- `change_log(id UUIDv7, device_id, hlc, entity, entity_id, op[insert|update|delete], payload, schema_version)` — **append-only**, nella stessa transazione della modifica.
- `app_meta(schema_version, created_by_version, key_check, …)`

**Importi:** `amount_minor` come `INTEGER` (unità minori della valuta; es. centesimi) → somme in SQL esatte e veloci.
`quantity`, `unit_price`, `fx_rate`: `TEXT` con decimale canonico (parsato in `Decimal`). Cripto e quote frazionarie: quantità con fino a 18 decimali.

**Migrazioni:** file SQL numerati e immutabili; migrazione dal DB legacy in un comando dedicato con *dry-run*, report di differenze e backup automatico pre-migrazione.

## 5. Strato API (`cifra-api`)
- Comandi sincroni/asincroni tipizzati, DTO senza logica, errori con codice stabile (`ErrorCode`) + messaggio localizzabile.
- Tipi TypeScript generati con `tauri-specta` in CI; il commit fallisce se i binding non sono aggiornati.
- Operazioni lunghe (import, Monte Carlo, report): job con progresso e annullamento, mai sul thread UI.
- **Query di lettura** per le viste (Panoramica, registro, Sankey) con paginazione/virtualizzazione lato Rust.

## 6. Sicurezza
- **Cifratura a riposo:** SQLCipher (`rusqlite` con `bundled-sqlcipher-vendored-openssl`).
- **Gerarchia chiavi:** password → Argon2id (parametri calibrati sul dispositivo, salvati) → KEK → decifra la **DEK** casuale a 256 bit → apre il DB. Cambiare password = ri-cifrare solo la DEK.
- **Chiave di recupero** (generata all'inizio, mostrata una volta, stampabile) che decifra la stessa DEK.
- **Keychain OS** (Windows Credential Manager/DPAPI) opzionale per "ricorda su questo dispositivo".
- `zeroize`/`secrecy` per le chiavi in memoria. Blocco automatico per inattività e alla sospensione. Privacy Mode.
- **Backup:** `.cifrabak` = contenitore versionato, cifrato con AEAD (XChaCha20-Poly1305), chiave derivata da password/recovery key; verifica di integrità e *restore test* automatico.
- **Tauri:** CSP `default-src 'self'`; nessun contenuto remoto; capabilities minime; navigazione esterna bloccata; IPC solo verso i comandi `cifra-api`.
- **Supply chain:** `cargo deny`, `cargo audit`, `npm audit`, lockfile obbligatori, SBOM (CycloneDX) a ogni release, aggiornamenti **firmati**.
- **Rete (opt-in):** richiedere quotazioni rivela quali titoli possiedi. Modalità predefinita = *solo manuale/CSV*. Se attivata: richieste raggruppate, nessun identificativo utente, elenco dei simboli mostrato prima del consenso, registro visibile delle chiamate effettuate.

## 6bis. Prestazioni (budget misurati in CI/benchmark)
| Metrica | Obiettivo |
|---|---|
| Avvio scaffold fino alla finestra di sblocco (release, WebView2) | 55,3 ms di mediana misurata il 2026-12-03 su HP 250 G7 (i5-8265U, 16 GB, Windows 11): primo avvio 78,9 ms, range 50,0–78,9 ms; budget < 2,0 s. Build `tauri build --no-bundle`; la misura con `cargo build --release` era invalida perché lasciava `devUrl`. |
| Avvio a freddo fino a Panoramica (hardware medio, 100k movimenti) | < 2,0 s; non ancora misurato (la baseline M0-15 misura solo la finestra di sblocco) |
| Query Panoramica (500k posting) | < 150 ms |
| Scroll registro 100k righe | 60 fps, nessun jank > 50 ms |
| XIRR su 10k flussi | < 50 ms |
| Monte Carlo 10k scenari × 40 anni | < 3 s (rayon) |
| RAM a riposo (processo core + WebView2) | **357,3 MiB** di mediana misurata su 5 avvii (range 352,4–357,5 MiB, tree di 7 processi); budget **≤ 400 MB**. Il preliminare < 250 MB non è rispettato: era una stima non misurata. |

Dal 2026-12-03 la CI blocca la query Panoramica con 500.000 posting (< 150 ms) e lo scroll del registro con 100.000 righe (mediana ≤ 17,5 ms, p95 ≤ 34 ms), su runner separati per non falsare i frame. Le altre soglie restano misure locali finché non esiste un harness equivalente.

Indici e aggregati materializzati (saldi giornalieri per conto) nello schema v2; invalidazione tramite `change_log`.

## 7. Dati di mercato e cambi
- Trait `QuoteProvider` / `FxProvider`; implementazioni: **Manuale**, **Import CSV**, **Tassi di riferimento BCE** (feed ufficiale) e **Yahoo Finance** per le serie storiche di cambio, dietro consenso esplicito e senza chiave API. Yahoo usa l'endpoint pubblico `chart` (JSON), non scraping HTML; ogni provider aggiuntivo richiede una scelta esplicita del proprietario e la verifica di licenza e termini d'uso.
- Cache offline sempre disponibile; ogni prezzo ha `source` e `fetched_at`; la UI segnala dati vecchi.
- Look-through ETF (composizione per area/settore): solo da dati importati o forniti dall'utente; se mancano, l'analisi lo dichiara.

## 8. Fiscalità come dati
- `rules/IT/AAAA.toml`: aliquote, esenzioni, regole di bollo/IVAFE/IVIE, metodo di calcolo del costo per strumento/regime, regole minusvalenze (scadenze, compensazioni), con campi `fonte`, `valido_dal`, `valido_al`, `verificato_da`, `verificato_il`.
- Il motore carica le regole per **anno d'imposta**; senza regola verificata mostra "non disponibile", mai un valore plausibile.
- La UI etichetta ogni output fiscale come **stima di supporto**, non sostitutiva del commercialista né della dichiarazione.
- Fatturazione: gestionale interno **non fiscale** (niente SdI/FatturaPA/conservazione a norma in questa fase). Mai presentarla come strumento fiscale.

## 9. Pronto per sync/cloud/mobile (senza implementarli ora)
- UUIDv7 ovunque; `device_id` e *hybrid logical clock* nel `change_log`; tombstone per le cancellazioni.
- Il `change_log` è il futuro "flusso di eventi" sincronizzabile; il payload è già serializzabile e cifrabile lato client.
- Opzioni da valutare dopo (ADR futuro): cartella cifrata sincronizzata · sync su rete locale · server zero-knowledge. Il motore non cambia.
- `cifra-core` non dipende da Tauri né da WebView: lo stesso core si compila per iOS/Android quando si deciderà.
- Se si introduce cloud/sync: DPIA, informative, accordi con i fornitori, threat model aggiornato.

## 10. Undo/redo e audit
Undo/redo globale per sessione basato su operazioni inverse nel `change_log`; audit trail consultabile per ogni movimento ("chi/quando/cosa/da dove": manuale, import, regola).
La pagina **Cronologia modifiche** (ARC-4, divisione Archivio) legge direttamente `change_log` e non ha tabelle proprie: entità, operazione, oggetto, data e `device_id` vengono dal registro, la migrazione v21 aggiunge solo l'indice `idx_change_log_created` usato dal filtro di periodo. Il `payload` non viene mai mostrato per intero: la pagina ne estrae solo una descrizione breve (`memo`, `name`, `title`, `label`, `file_name`, `insurer`, `description`) o l'`entity_id` troncato.

La pagina **Ricerca globale** (GLO-8, divisione Quotidiano) legge le tabelle esistenti con un solo testo: movimenti (nota, beneficiario, categoria), beneficiari, titoli (nome, ticker, ISIN), documenti della cassaforte e scadenze. Nessuna tabella nuova: `%` e `_` sono protetti, ogni gruppo mostra al massimo 20 righe e dichiara il totale vero.

La pagina **Regole in vigore** (FIS-7, divisione Fisco) mostra il catalogo compilato in `cifra-plan::tax_rules`: dieci regole, quattro aree, fonte e data accanto a ogni numero. Non legge l'archivio e non calcola imposte: è una costante del motore esposta dall'API.

La pagina **Scadenze fiscali** (FIS-6, divisione Fisco) mostra il calendario 2026 compilato in `cifra-plan::tax_calendar`: sei date con fonte, stato (`future`/`today`/`past`) e giorni mancanti rispetto alla data della pagina. Non legge l'archivio e non calcola importi.

La pagina **Spese detraibili e deducibili** (FIS-5, divisione Fisco) scrive un tag per movimento nella tabella `entry_deductible_tag` (schema v22, scritture nel `change_log`) e legge il prospetto dell'anno da `cifra-plan::deductible`, che applica solo le regole verificate di `cifra-plan::tax_rules`. L'importo economico di un movimento è la somma delle scritture sui conti di spesa.

La pagina **Prova sulla storia** (PIA-4a, divisione Pianificazione) non legge l'archivio: `cifra-plan::backtest` calcola il portafoglio dichiarato sui rendimenti annuali compilati (S&P 500 e Treasury da Damodaran, MSCI World in una costante con fonte e licenza) e l'API li espone con `POST /api/plan/backtest`. Nessuna richiesta di rete in pagina, nei test o nella build: il dataset è versionato nel repository.

La sezione **Valute e cambi** (IMP-3, divisione Impostazioni) non legge `fx_rate`: converte le posizioni estere di titoli e conti con le medie annuali 2000-2025 compilate in `cifra-plan::currency` (Eurostat, dataset `ert_bil_eur_a`) e le espone con `POST /api/settings/currency`. L'effetto cambio è ricavato dal rapporto fra rendimento in valuta e rendimento in valuta base; i tassi manuali salvati restano ciò che usano le conversioni dell'app.
La sezione **Rete e provider** (IMP-4, divisione Impostazioni) legge i consensi per scopo da `app_meta` e il registro `network_call` (schema v23, sola aggiunta) e non chiama nessun provider: `POST /api/settings/network` elenca i simboli che una richiesta chiederebbe — dedotti dai titoli aperti, dalle valute estere, dagli indici e dagli ISIN — e `POST /api/settings/network/consent` salva il consenso di un singolo scopo. I comandi che possono uscire in rete (cambi Yahoo, serie per simbolo, serie di un indice, scaletta BTP) scrivono la riga di registro prima della risposta, comprese le negazioni, che sopravvivono al rollback dello snapshot.

## 11. Import
Pipeline: file → **profilo banca** (mappatura colonne, formati data/importo, segni) → normalizzazione → **deduplica** (hash su data+importo+descrizione normalizzata+conto, finestra tollerante) → **proposte di categorizzazione** (regole utente, deterministiche, spiegabili) → anteprima → conferma → `import_batch` annullabile come blocco. Riconciliazione con estratto conto (stato `reconciled`).

## 11bis. Preferenze di lettura e distinta dei componenti
Tema, densità, dimensione del testo, formato di date e numeri e tasti delle scorciatoie sono **preferenze del dispositivo**: stanno in `localStorage` con il prefisso `cifra.` (mai nell'archivio cifrato) e i moduli `src/lib/preferences.ts` e `src/lib/shortcuts.ts` sono l'unico punto che le legge, le valida e le salva. `formatDate`/`formatNumber` consultano la preferenza, quindi ogni pagina segue la scelta senza cablare formati. L'ora dell'ultimo sblocco è un fatto dell'archivio: `Api::note_unlock` la scrive in `meta` (fuori dall'undo) e ogni percorso che apre l'archivio la chiama — guscio Tauri e server di anteprima — mentre `SecurityStateDto.last_unlock_at` la porta in pagina. La distinta dei componenti (`src/generated/sbom.json`) si rigenera dai file del progetto con `bun run sbom` (`scripts/generate-sbom.mjs`: `Cargo.lock`, `package.json`, licenze dalla cache Cargo): nessun elenco scritto a mano, nessuna rete, e i componenti senza licenza nella cache sono dichiarati come tali.

## 12. Qualità e CI
`fmt` · `clippy -D warnings` · `nextest` · `cargo deny` · `cargo audit` · controllo grafo dipendenze (no `legacy`) · binding TypeScript aggiornati · `vitest` · Playwright (visivo + a11y) · benchmark con soglie bloccanti (`benchmark-core`, `benchmark-ui`) · build installer firmato (a Gate L).
