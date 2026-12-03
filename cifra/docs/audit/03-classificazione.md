# Audit 03 — Classificazione A / B / C (M0-03)

Legenda (ADR 0005):

- **A — originale**: scritto da noi, nessun legame con codice di terzi.
- **B — derivato**: ispirato al comportamento osservabile ma riscritto da
  specifica; richiede revisione e non può essere copiato.
- **C — derivato da `translated`**: contiene o dipende da codice decompilato.

## Tabella

| Modulo / area | Classe | Dimensione | Decisione | Motivo |
|---|---|---:|---|---|
| `src/translated/` | C | 153.500 righe | **Eliminare dal prodotto** | Derivato da decompilazione; vietato riscriverlo o parafrasarlo. Resta solo come materiale di riferimento in quarantena. |
| `src/ui/shell/` | B | 57.784 righe | **Riscrivere** | Guscio Win32 con terminologia e layout ereditati. Il nuovo front-end è Tauri/React con design system originale. |
| `src/ui/` (resto) | B | 22.510 righe | **Riscrivere** | Formattazione e form validano con `translated`; specifica ricavata da `DOMAIN.md`. |
| `src/engine/` | B | 6.137 righe | **Riscrivere da specifica** | Comportamento osservabile utile (interessi, rendimenti), ma il codice chiama `translated`. Golden ricalcolati in modo indipendente. |
| `src/canon/` | B | 4.754 righe | **Riscrivere** | Modello dati utile come specifica; implementato ex novo in `cifra-domain`. |
| `src/storage/` | B | 3.734 righe | **Riscrivere** | Schema SQLite osservabile; il nuovo schema v2 è indipendente e documentato. |
| `src/mny/` e `src/mny_write/` | C (potenziale) | 4.768 righe | **Non importare** | Formati proprietari; l'importer `.mny` è spento e richiede parere legale (M1-14). |
| `src/bin/` | B | 10.746 righe | **Non importare** | Strumenti diagnostici; sostituiti da `xtask` e dai bin del nuovo workspace. |
| `main.rs` | B | ~200 righe | **Riscrivere** | Bootstrap Win32; il nuovo entry point è il guscio Tauri. |
| Asset (guida `.chm`, template, icone) | C | — | **Non copiare** | Sostituiti da contenuti e icone originali (set SVG proprietario). |
| Test (`#[test]`) | B | 910 | **Riscrivere i golden utili** | I test di `translated` non si copiano; i golden di `DOMAIN.md` sono ricalcolati a mano e verificati. |

## Criteri usati

1. **Origine del codice**: un file che contiene o importa `translated` è C o B,
   mai A.
2. **Necessità nel prodotto**: se la funzione non serve al prodotto nuovo, non
   si riscrive (YAGNI).
3. **Verificabilità**: ciò che resta deve avere un test indipendente. I golden
   sono calcolati con formule chiuse o con calcolatrici esterne, non eseguendo
   il legacy.
4. **Rischio legale**: formati proprietari e asset restano fuori dal prodotto.

## Regole operative per gli agenti

- Non aprire file sotto `src/translated/`, i `.chm` o i template per scrivere
  codice nuovo. La consultazione è consentita solo per audit e per i report.
- Non citare nomi, stringhe o costanti del prodotto storico nel nuovo codice,
  nella UI, nei metadati o nei test.
- Un dubbio sulla classificazione si risolve con un ADR, non con una scelta
  implicita.

## Esito

Il nuovo workspace (`cifra/`) è interamente classe **A**: 32 file Rust per
21.512 righe, 228 test (inclusi quelli generati da proptest), nessuna dipendenza dal legacy (verificato da
`cargo xtask graph`). La quarantena è *logica*: il legacy non viene compilato
dal workspace nuovo e non è raggiungibile dalle sue dipendenze.
