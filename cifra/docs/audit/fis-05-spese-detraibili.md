# FIS-5 — Spese detraibili e deducibili

Data: 2026-12-10. Divisione **Fisco**, prima leaf della divisione (davanti a *Scadenze fiscali*).
Template: **T2 `Registro`**, `embedded`. Milestone: **M5-15**.

## Cosa fa la pagina

«Spese detraibili e deducibili» risponde a «Sto tenendo traccia di ciò che posso detrarre?». Ogni
movimento dell'anno d'imposta porta un **tag** (uno solo) scelto da un elenco chiuso: spese
sanitarie, interessi del mutuo prima casa, premi assicurativi, previdenza complementare, altro onere
da verificare. Da quei tag il motore costruisce il **prospetto di supporto alla dichiarazione**:
speso per voce, importo ammesso, importo riconosciuto, regola applicata, rigo e fonte.

La pagina **non inventa aliquote**: usa solo le regole di *Regole in vigore* (FIS-7). La voce «Altro
onere da verificare» mostra la spesa e **nessun** importo riconosciuto. La previdenza complementare
è una **deduzione**, non una detrazione: il prospetto dice l'importo deducibile e non calcola il
risparmio, che dipende dall'aliquota marginale.

## Schema, migrazione v22

```sql
CREATE TABLE entry_deductible_tag (
    entry_id    TEXT PRIMARY KEY REFERENCES journal_entry(id) ON DELETE CASCADE,
    tag         TEXT NOT NULL CHECK (tag IN ('health','mortgage_interest','insurance','pension','other')),
    note        TEXT NOT NULL DEFAULT '',
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);
CREATE INDEX idx_deductible_tag ON entry_deductible_tag (tag);
```

Un tag per movimento: la chiave primaria è il movimento, quindi riassegnare sostituisce. Cancellare
il movimento cancella il tag (`ON DELETE CASCADE`). Ogni assegnazione e ogni rimozione scrive una
riga nel registro delle modifiche (`entity = deductible_tag`, `op = insert` / `update` / `delete`).

## Regole applicate (dal catalogo verificato di FIS-7)

| Tag | Tipo | Regola | Fonte |
|---|---|---|---|
| Spese sanitarie | detrazione | 19% oltre 129,11 €, nessun tetto | TUIR art. 15, c. 1, lett. c) |
| Interessi mutuo prima casa | detrazione | 19% su 4.000 € | TUIR art. 15, c. 1, lett. b); 730/2026 rigo E7 |
| Premi assicurativi | detrazione | 19% su 530 € | TUIR art. 15, c. 1, lett. f) |
| Previdenza complementare | deduzione | fino a 5.164,57 € | TUIR art. 10, c. 1, lett. e-bis); 730/2026 rigo E27 |
| Altro onere da verificare | non verificata | nessun importo | — |

## Comandi ed esito

| Comando | Esito |
|---|---|
| `cargo test --workspace` | **673 pass / 0 fail / 4 ignorati** (`cifra-store` +2, `cifra-plan` +3, `cifra-api` +2) |
| `cargo fmt --all --check` / `cargo clippy -D warnings` | 0 / 0 |
| `tsc -b` | 0 errori |
| `bun test src` | **280 pass / 0 fail / 1891 expect** (3 nuovi in `Deductible.test.tsx`) |
| `bun run build` | build Vite completata |
| `playwright test --project=deductible` | **2/2** contro il motore vero: tag scritto in pagina, prospetto riletto dall'API, tag tolto |
| `playwright test --project=a11y -g "schermate--spese-detraibili"` | **6/6** (tastiera, screenreader, reflow 200 %, axe chiaro e scuro su pagina e due storie) |

## Migrazione provata da zero e riapplicata

`Store::in_memory` applica tutte le migrazioni da zero a ogni test (anche in CI), quindi la v22 gira
su un archivio vuoto; `Store::migrate` registra la versione in `schema_migration` e rieseguire è un
no-op. I test del magazzino e dell'API aprono archivi nuovi e usano il tag subito.

## Screenshot

Matrice `schermate--spese-detraibili` a 1366×768 e 1920×1080, chiaro e scuro. I file `-win32` sono
stati rimossi: i riferimenti committati sono `-chromium-linux` e li genera la CI. Le storie su
fixture restano fuori dalla matrice (non vivono nella shell e non hanno barra di stato): le copre axe.

## Non fatto

- Nessuna importazione automatica di scontrini o fatture: il tag si sceglie a mano.
- Nessun controllo dei massimali familiari o delle riduzioni per redditi alti: lo dichiara la pagina.
- Nessuna esportazione del prospetto in PDF: la pagina si legge.
- Prove umane M5-04.
