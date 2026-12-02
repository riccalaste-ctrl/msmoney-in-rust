# Documentazione Cifra

Questa cartella descrive il prodotto **Cifra** e il percorso di migrazione dal
laboratorio legacy. Le regole vincolanti per gli agenti sono in
[`../AGENTS.md`](../AGENTS.md).

| File | Contenuto |
|---|---|
| [ARCHITECTURE.md](ARCHITECTURE.md) | principi, crate, schema dati v2, sicurezza, API, prestazioni |
| [DOMAIN.md](DOMAIN.md) | glossario, formule, golden test e regole fiscali come dati |
| [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md) | direzione visiva, token, componenti, accessibilità |
| [ROADMAP.md](ROADMAP.md) | milestone M0–M5, task, criteri di completamento |
| [BACKLOG.md](BACKLOG.md) | idee fuori dal perimetro della fase corrente |
| [DEPENDENCIES.md](DEPENDENCIES.md) | dipendenze ammesse, licenze, alternative scartate |
| [PROMPT_MASTER.md](PROMPT_MASTER.md) | prompt di avvio per un agente che lavora sul piano |
| [adr/](adr/) | registro delle decisioni di architettura (0001–0008) |

## Ordine di lettura

1. `AGENTS.md` (root)
2. `docs/ARCHITECTURE.md`
3. `docs/DOMAIN.md`
4. `docs/DESIGN_SYSTEM.md`
5. `docs/ROADMAP.md`
6. `docs/adr/`

## Precedenza

ADR accettati → `AGENTS.md` → `ARCHITECTURE.md` → `DOMAIN.md` →
`DESIGN_SYSTEM.md` → `ROADMAP.md` → `PROMPT_MASTER.md`.

Una contraddizione non si risolve in silenzio: si ferma il lavoro, si segnala e
si propone un nuovo ADR che sostituisce il precedente.

## Stato

Il repository contiene ancora il laboratorio legacy (`src/translated`,
`src/ui/shell`, `src/ui`, `tools/`, binari diagnostici). Il prodotto descritto
qui è il bersaglio della migrazione, non lo stato attuale del codice.
