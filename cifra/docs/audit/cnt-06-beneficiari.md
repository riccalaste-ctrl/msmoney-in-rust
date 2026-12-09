# CNT-6 — Beneficiari (T2)

Stato: **chiusa** il 2026-12-06. Pagina a registro (`Registro` del design system, `embedded`) con l'anagrafica dei beneficiari, i totali del periodo e l'unione dei duplicati; totali, conteggi e suggerimenti arrivano da comandi del motore.

## La pagina

- Titolo «Beneficiari», domanda «Con chi ho a che fare?» (la domanda della scheda CNT-6 in `SITEMAP.md` §3.2).
- Fascia dei filtri: ricerca libera sul nome (solo filtro di lettura) e riquadro **Possibili duplicati**: per ogni coppia suggerita dal motore, motivo (`nome normalizzato uguale: «esselunga»`), movimenti coinvolti e due azioni — «Tieni «A» e unisci» e «Tieni «B» e unisci» — così la scelta di chi resta è esplicita. Esito dell'unione («Uniti: 1 movimenti spostati») ed errore in linea.
- Griglia: beneficiario, movimenti, **speso**, **incassato**, ultimo movimento. I beneficiari senza movimenti nel periodo restano in anagrafica con totali a zero.
- Barra di stato: nota «Speso e incassato sono del periodo del motore, in valuta base» e conteggi di beneficiari e possibili duplicati.
- Voce «Beneficiari» nella divisione *Quotidiano*, dopo Regole; la shell non rende il proprio `h1` per questa pagina.

## Dati e calcoli

- Nuovi comandi del motore:
  - `payees` (`PayeesRequest { start, end }` → `PayeesDto { rows, duplicates }`) con, per beneficiario, movimenti, speso, incassato e ultimo movimento del periodo, convertiti in valuta base con i cambi del giorno della scrittura (`engine::to_base`), e l'elenco dei duplicati suggeriti;
  - `payee_merge` (`PayeeMergeRequest { keep_id, merge_id, start, end }` → `PayeeMergeDto { moved, payees }`) che sposta le scritture e cancella il beneficiario assorbito.
  - Comandi Tauri `payees` e `payee_merge`, rotte `POST /api/payees` e `POST /api/payees/merge`.
- In `cifra-store` l'unione è una transazione (`merge_payee`): o si spostano tutte le scritture o nessuna; il beneficiario assorbito viene eliminato solo dopo lo spostamento.
- Suggerimento duplicati deterministico: nomi normalizzati (minuscole, solo lettere e cifre) uguali — «Energia S.p.A.» e «energia spa» sono lo stesso nome. Nessuna euristica nascosta, nessuna similarità fuzzy.
- L'unione passa da `snapshot_command`: è atomica e registrata nella storia delle modifiche, come le altre scritture.
- Speso e incassato sono mostrati in positivo, come li restituisce il motore; la pagina non somma, non converte e non arrotonda nulla. Privacy Mode: gli importi passano da `Money`.
- Nomi accessibili espliciti su ricerca e regione della tabella; la regione scorrevole è raggiungibile da tastiera (`tabIndex`), come richiesto da axe.

## Difetti trovati e corretti

1. **Regione scorrevole non raggiungibile da tastiera.** La griglia con `overflow-auto` non aveva contenuto focalizzabile: axe segnalava `scrollable-region-focusable` (serious). Aggiunti `role="region"`, `aria-label` e `tabIndex={0}`.
2. **Copia inutile su `Money`.** Clippy (`clone_on_copy`) sui totali: rimosso il `clone`, il tipo è `Copy`.
3. **Pagina senza attesa del motore.** Come per le Regole, la matrice visiva poteva fotografare l'anagrafica vuota prima della risposta: aggiunto `data-payees-ready`, atteso dalla matrice.

## Verificato come

| Comando | Esito |
| --- | --- |
| `cargo test -p cifra-api` | 87 pass, 3 ignorati (di cui `payees_totals_and_merge_are_computed_by_the_engine`) |
| `cargo fmt --all -- --check` | 0 |
| `cargo clippy -p cifra-api -p cifra-store --all-targets -- -D warnings` | 0 (anche `cifra-desktop`) |
| `bun x tsc -b` | 0 |
| `bun test src` | 125 pass, 637 expect |
| `bun run build` | 0 |
| `bun x playwright test --project=mutations` | 5/5 |
| `bun x playwright test --project=payees` | 1/1 (`CNT-6: anagrafica, duplicati e unione coincidono con il motore`) |
| `--project=a11y --grep 'schermate--beneficiari\|copertura axe'` | 5/5 |
| matrice visiva cancellata e rigenerata da zero | `schermate` 15/15 (240 PNG), editoriale 12/12 (96 PNG) |

Il test e2e confronta con la risposta diretta del motore l'elenco dei beneficiari, i movimenti e i testi di speso/incassato di ogni riga; importa poi un movimento con il beneficiario «Esselunga.» (nome che il motore normalizza come «Esselunga»), verifica che il duplicato venga suggerito, esegue l'unione dalla pagina, ricontrolla tutto col motore (riga unica, movimenti e totale aumentati di 12,34 €), annulla l'import e verifica il ritorno esatto allo stato iniziale.

## Non fatto

- Le regole e l'unione non toccano i nomi già scritti: non c'è rinomina del beneficiario né fusione multipla in un solo passaggio (annotato in `BACKLOG.md`).
- I beneficiari non hanno scheda propria con storico e categorie preferite: resta la sola anagrafica del periodo.
- Prove umane Narrator/NVDA e scala Windows 150% (M5-04): richiedono una persona.

## Prossima voce della §7

`CNT-7 | **Categorie e tag** | "Come classifico?" | albero categorie, essenziale/discrezionale, tag (es. deducibile, casa, viaggio) | T2 | ●` — voce **●**, costruibile senza OK scritto.
