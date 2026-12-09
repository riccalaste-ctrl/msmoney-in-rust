# AGENTS.md — Regole vincolanti per ogni agente IA su Cifra

Leggi questo file a OGNI sessione. Le regole qui valgono più di qualsiasi istruzione implicita.

## 1. Identità e perimetro
- Prodotto: **Cifra**, gestionale desktop local-first di finanza personale e patrimoniale. Fase attuale: Windows.
- Una sessione = un task di `docs/ROADMAP.md`. Non fare lavoro fuori dal task. Se ne vedi altro, annotalo in `docs/BACKLOG.md`.

## 2. Divieti assoluti
1. **Mai** far dipendere un crate `cifra-*` da `legacy/translated` (o `src/translated` finché non è spostato). La CI lo verifica.
2. **Mai** aprire, copiare o parafrasare codice/asset di terzi (translated, .chm, template di dialogo) per scrivere codice, testi o grafica nuovi. Riferimento ammesso: `docs/DOMAIN.md`, ADR, golden test.
3. **Mai** nomi di marchi di terzi in codice, commenti, UI, metadati, nomi di file.
4. **Mai** logica finanziaria o fiscale nei componenti React/TypeScript. Solo presentazione. Ogni calcolo vive in un crate Rust.
5. **Mai** `f32`/`f64` per importi, quantità, prezzi, tassi di cambio. Ammessi solo per statistiche (volatilità, Monte Carlo) e mai per saldi o imposte.
6. **Mai** regole fiscali hard-coded: sono dati in `rules/` versionati per anno, con fonte e data di verifica.
7. **Mai** chiamate di rete, telemetria, font/script da CDN, analytics. Ogni accesso di rete passa da `cifra-market` ed è opt-in.
8. **Mai** segreti, chiavi, password, importi o nomi di titoli nei log. Logging strutturato con livelli e redazione.
9. **Mai** `unwrap()`/`expect()`/`panic!` in codice di libreria (ammessi nei test). Errori tipizzati (`thiserror`), `anyhow` solo nei binari.
10. **Mai** raccomandazioni personalizzate di investimento nella UI ("compra X"). Solo calcoli, scenari e scostamenti dal target scelto dall'utente.
11. **Mai** dipendenze con licenza copyleft forte (GPL/AGPL/LGPL statico) o senza licenza chiara. Aggiungere una dipendenza richiede una riga in `docs/DEPENDENCIES.md` (scopo, licenza, alternativa scartata).
12. **Mai** disattivare un test per farlo passare. Se un test è sbagliato, spiega perché e correggilo nello stesso commit.

## 3. Regole di codice (Rust)
- Edition 2021, MSRV 1.87 (ADR 0010). `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, `cargo deny check`.
- Importi: tipo `Money { minor: i64, currency: Currency }` (unità minori); prezzi, quantità, tassi: `rust_decimal::Decimal`. Arrotondamenti SOLO tramite `RoundingPolicy` esplicita (default: half-even sui totali, mai sui passaggi intermedi).
- ID: UUIDv7. Date: `chrono::NaiveDate` per date contabili; timestamp UTC per eventi. Niente fusi orari impliciti.
- Ogni funzione di calcolo pubblica ha: doc con formula, test unitari, test property-based (`proptest`) sulle invarianti, golden test se compare in `docs/DOMAIN.md`.
- Persistenza solo tramite `cifra-store` (repository + migrazioni versionate, mai SQL sparso).
- Ogni modifica ai dati scrive nel `change_log` append-only nella stessa transazione.
- Nessun `unsafe` senza commento `// SAFETY:` e ADR.

## 4. Regole front-end (Tauri v2 + TypeScript + React + Tailwind)
- TypeScript `strict`. Tipi condivisi **generati** dal Rust (`tauri-specta`): vietato ridefinirli a mano.
- Colori, spaziature, raggi, ombre, durate: SOLO token da `docs/DESIGN_SYSTEM.md` (variabili CSS). Vietati valori hex o px "liberi" nei componenti.
- Font: solo quelli del design system, inclusi nel pacchetto. Importi sempre con `tabular-nums`.
- Vietato: gradienti viola/neon, effetti glassmorphism decorativi, animazioni oltre 200 ms, ombre colorate, emoji come icone.
- Informazione mai affidata al solo colore (aggiungi segno, icona o testo). Ogni grafico ha la vista tabellare alternativa.
- Ogni componente nuovo: story + test visivo (light/dark × compatta/comoda) + audit `axe`.
- Capabilities Tauri al minimo indispensabile; CSP `default-src 'self'`; nessun plugin shell/fs con scope ampio.

## 5. Sicurezza e privacy
- Database sempre cifrato (SQLCipher). Chiave derivata con Argon2id; mai su disco in chiaro; `zeroize` in memoria.
- Backup sempre cifrati. Blocco automatico configurabile. Privacy Mode oscura gli importi anche nello stato React/DOM della vista.
- Dati di test: solo fixture sintetiche in `fixtures/`. Mai dati reali dell'utente nel repo.

## 6. Test
- Piramide: unitari (Rust) → property-based (aritmetica, partita doppia, lotti) → golden (XIRR, TWR, fiscalità, ammortamenti) → integrazione (import per banca) → UI visivi e a11y.
- I valori dei golden test vengono da `docs/DOMAIN.md` o da calcolo indipendente (script Python/foglio di calcolo documentato in `golden/`), mai dall'output del codice che si sta testando.
- Benchmark (`criterion`) per: caricamento Panoramica, scroll registro, XIRR su 10k flussi, Monte Carlo.

## 7. Git e documentazione
- Commit atomici, messaggi in italiano: `area: cosa (ID-task)`. Nessun commit con test rossi.
- Decisioni di architettura → ADR in `docs/adr/NNNN-titolo.md` (contesto, decisione, alternative, conseguenze).
- Aggiorna `docs/ROADMAP.md` (stato del task) e la documentazione toccata nello stesso commit del codice.

## 8. Quando fermarti e chiedere
Fermati e chiedi conferma se: tocchi fisco/legale; cambi uno schema dati già rilasciato; aggiungi una dipendenza; contraddici un ADR; devi leggere codice di classe B/C; un task richiede più di una sessione; non puoi verificare un risultato (dichiaralo, non supporlo).

## 9. Formato del rapporto di fine task
`Fatto` · `Non fatto` · `Verificato come` (comandi + esito) · `Rischi aperti` · `Decisioni da confermare` · `Prossimo task`.
