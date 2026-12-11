# Campioni di file bancari necessari

Richiesta al proprietario: file **reali anonimizzati**, uno per banca o carta.
Senza campioni veri i template non si possono costruire: ogni banca cambia
separatori, date, segni, colonne e codifica.

## Come preparare un campione

1. Scarica l'estratto conto dal sito o dall'app della banca.
2. Apri il file e sostituisci: nome e cognome, IBAN, numero carta, indirizzo,
   email, telefono, descrizioni personali (medico, avvocato, esercenti locali).
3. Mantieni intatte: intestazione, prime 5 righe di movimenti per ogni tipo
   (entrata, uscita, storno), righe di totale, valuta, formato numerico
   (virgola/punto), data (gg/mm/aaaa o aaaa-mm-gg), note tecniche della banca.
4. Salva con nome `<banca>-<prodotto>-<formato>-<mese>.estratto`.
5. Non allegare file con dati veri: l'anonimizzazione è a carico tuo, io non
   devo mai vedere dati personali reali.

## Elenco minimo (M4)

| # | Banca / carta | Prodotto | Formati richiesti |
|---|---|---|---|
| 1 | Intesa Sanpaolo | conto corrente | CSV, XLSX, PDF testuale |
| 2 | UniCredit | conto corrente | CSV, XLSX, PDF testuale |
| 3 | Fineco | conto corrente | CSV, XLSX |
| 4 | Banco BPM | conto corrente | CSV, PDF testuale |
| 5 | BPER | conto corrente | CSV, XLSX |
| 6 | Crédit Agricole Italia | conto corrente | CSV, PDF testuale |
| 7 | BancoPosta / Poste Italiane | conto e carta | CSV, PDF testuale |
| 8 | Revolut | conto e carta | CSV, PDF |
| 9 | N26 | conto | CSV |
| 10 | American Express | carta | CSV, XLSX, PDF |
| 11 | Carta Visa/Mastercard di istituto | carta | CSV, PDF |
| 12 | Banca estera (es. Wise, Bunq) | conto multivaluta | CSV |

## Formati tecnici (uno per tipo, anche da banche diverse)

| Formato | Serve per |
|---|---|
| CSV con separatore `;`, `,` e tab | test del rilevamento separatore e decimali |
| XLS e XLSX con più fogli | test della selezione foglio e intestazioni |
| OFX 1.x (SGML) e OFX 2.x (XML) | test parser e codifica caratteri |
| QIF | test dei formati legacy |
| CAMT.053 (XML) | test ISO 20022, namespace, blocchi `Ntry` |
| MT940 | test SWIFT, campi `:61:` e `:86:` |
| PDF testuale con tabella | test estrazione righe |
| PDF scansionato (immagine) | test OCR di riserva, solo per confronto |
| Estratto con valuta diversa dall'euro | test cambi e arrotondamenti |
| File rotto o troncato | test di rifiuto e messaggio d'errore |
| File con celle/formule strane (XLSX) | test anti-malware e limiti |

## Casi particolari da includere (se esistono nei tuoi estratti)

- storno e riaccredito della stessa operazione;
- preautorizzazione alberghiera o noleggio auto;
- pagamento in valuta estera con commissione separata;
- giroconto tra conti;
- addebito SEPA e addebito diretto con stesso importo mensile;
- commissioni e bolli;
- acquisto con carta contactless e rimborso parziale;
- stipendio con causale lunga e accenti.

## Cosa NON serve

- Credenziali, PIN, codici di accesso, token.
- Movimenti identificabili di terzi (pagamenti a persone fisiche non tue).
- Estratti completi: 5–20 righe rappresentative bastano.

## Domande da decidere

1. Le 12 banche/carte sopra sono tutte quelle che usi davvero? Se ne usi meno,
   il piano M4 parte da quelle e le altre restano "generiche CSV".
2. Ti serve anche l'import da **cartella osservata** sul PC (già previsto) o ti
   basta il selettore file su mobile?
3. Le carte sono intestate a te o anche a familiari (più profili di import)?
