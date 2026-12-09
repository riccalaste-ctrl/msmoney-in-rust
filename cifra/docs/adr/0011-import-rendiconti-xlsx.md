# 0011 — Import dei rendiconti mensili `.xlsx`

**Stato:** accettato (2026-12-05)

## Contesto

I rendiconti personali degli ultimi anni sono fogli di calcolo con una sezione
`contabilità` divisa per mese, conto e direzione (entrate/uscite). Servono in
Cifra come movimenti normali, non come una tabella separata: solo così il
Registro, i saldi, i rendiconti mensili e le categorie restano coerenti.

## Decisione

`cifra-api` legge il foglio in memoria con `calamine` (MIT) e traduce le righe
in scritture normali. Il formato atteso è quello dei rendiconti dell'utente:
dodici blocchi mensili da 157 righe, sei sezioni da sette colonne (data,
categoria, sotto categoria, note, beneficiario, importo) per `FINECO`,
`POSTEPAY` e `REVOLUT`. Il file di origine non viene mai scritto.

I giroconti opposti tra due conti, con stesso importo e data entro tre giorni,
diventano un trasferimento unico. Le altre righe diventano movimenti di
entrata/uscita con categoria; i duplicati sono riconosciuti per conto, data e
importo rispetto alle scritture già presenti e per l'impronta delle righe di
import già confermate. Quest'ultima evita che una modifica manuale dell'importo
faccia riapparire come nuova la riga originale al reimport. L'import è un batch
annullabile.

## Alternative scartate

- **CSV per conto:** perdeva la categoria e richiedeva tre import distinti, con
  rischio di doppio conteggio dei giroconti.
- **Import come tabella separata:** non sarebbe stato modificabile con il CRUD
  esistente e non avrebbe alimentato i rendiconti.
- **Parser ZIP/XML proprio:** avrebbe duplicato un formato complesso senza un
  vantaggio rispetto a una dipendenza MIT già matura.

## Conseguenze

- Nuova dipendenza `calamine` 0.35 (MIT), solo in `cifra-api`, con lettura da
  memoria e limite di 64 MiB.
- Il layout del foglio è riconosciuto per posizione, non per formule: se il
  foglio cambia struttura l'anteprima lo segnala invece di indovinare.
- Gli account e le categorie creati restano entità normali; l'undo rimuove le
  scritture del batch, non le anagrafiche eventualmente create.
