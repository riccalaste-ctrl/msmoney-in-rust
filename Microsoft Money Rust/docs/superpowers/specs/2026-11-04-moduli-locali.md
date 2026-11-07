# Moduli locali: Prodotti e servizi, Piano finanziario

## Prodotti e servizi

**Problema:** la voce della barra laterale Fatturazione è morta; il riferimento
`MoneyFatture` usa un catalogo di prodotti (descrizione, unità, prezzo, IVA) per
non riscrivere le righe di fattura.

**Opzioni:**
1. Catalogo persistente in `settings` come JSON + form nativo + scelta nella
   fattura. Nessuna migrazione SQLite, round-trip semplice, stesso comportamento
   del riferimento.
2. Tabella SQLite dedicata + pagina CRUD completa. Più lavoro e più superficie
   senza un vantaggio per un archivio personale.

**Scelta:** opzione 1. `engine::catalog::Catalog` carica/salva la chiave
`products`; `Product { description, unit, price, vat }`. La pagina Fatturazione
mostra i prodotti e apre `FormKind::ProductEdit`; il form fattura può aggiungere
una riga da un prodotto scelto.

## Piano finanziario

**Problema:** la voce «Creare un piano finanziario…» è morta; il riferimento
originale usa un planner lifetime che non ha una schermata replicabile.

**Opzioni:**
1. Procedura guidata locale: obiettivo, importo target, data, risparmio attuale,
   versamento mensile; calcolo del fabbisogno mensile e della data prevista;
   piani salvati in `settings` e mostrati in Pianificazione.
2. Calcolatrice una tantum che non salva nulla. Meno utile e non persistente.

**Scelta:** opzione 1. `engine::planning::Plan` e `project(plan, today)` con
`Result<Projection, String>`; importi non validi rifiutati. La pagina
Pianificazione elenca i piani e permette di aprirne uno.
