import type { CounterpartiesOverviewDto } from "../bindings.specta";

/** ATT-3 — Fixture generate da `att03_fixture_emit.py` (golden §15.3). */
export const COUNTERPARTIES_GOLDEN_A: CounterpartiesOverviewDto = {
  "as_of": "30/11/2026",
  "base": "EUR",
  "totals": {
    "issued": {
      "minor": 919000,
      "currency": "EUR",
      "text": "9.190,00 €"
    },
    "paid": {
      "minor": 390000,
      "currency": "EUR",
      "text": "3.900,00 €"
    },
    "outstanding": {
      "minor": 529000,
      "currency": "EUR",
      "text": "5.290,00 €"
    },
    "overdue": {
      "minor": 185000,
      "currency": "EUR",
      "text": "1.850,00 €"
    },
    "due_30": {
      "minor": 246000,
      "currency": "EUR",
      "text": "2.460,00 €"
    },
    "beyond_30": {
      "minor": 98000,
      "currency": "EUR",
      "text": "980,00 €"
    },
    "count_total": 7,
    "count_open": 5,
    "count_overdue": 1,
    "count_paid": 2,
    "count_due_30": 3,
    "count_beyond_30": 1
  },
  "activity_totals": {
    "issued": {
      "minor": 869000,
      "currency": "EUR",
      "text": "8.690,00 €"
    },
    "paid": {
      "minor": 390000,
      "currency": "EUR",
      "text": "3.900,00 €"
    },
    "outstanding": {
      "minor": 479000,
      "currency": "EUR",
      "text": "4.790,00 €"
    },
    "overdue": {
      "minor": 185000,
      "currency": "EUR",
      "text": "1.850,00 €"
    },
    "due_30": {
      "minor": 196000,
      "currency": "EUR",
      "text": "1.960,00 €"
    },
    "beyond_30": {
      "minor": 98000,
      "currency": "EUR",
      "text": "980,00 €"
    },
    "count_total": 6,
    "count_open": 4,
    "count_overdue": 1,
    "count_paid": 2,
    "count_due_30": 2,
    "count_beyond_30": 1
  },
  "suppliers": {
    "issued": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "paid": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "outstanding": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "overdue": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "due_30": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "beyond_30": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "count_total": 0,
    "count_open": 0,
    "count_overdue": 0,
    "count_paid": 0,
    "count_due_30": 0,
    "count_beyond_30": 0
  },
  "rows": [
    {
    "id": "cliente-ditta-azzurra",
    "kind": "customer",
    "name": "Ditta Azzurra",
    "count": 1,
    "count_paid": 0,
    "count_open": 1,
    "count_overdue": 0,
    "issued": {
      "minor": 98000,
      "currency": "EUR",
      "text": "980,00 €"
    },
    "paid": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "outstanding": {
      "minor": 98000,
      "currency": "EUR",
      "text": "980,00 €"
    },
    "overdue": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "due_30": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "beyond_30": {
      "minor": 98000,
      "currency": "EUR",
      "text": "980,00 €"
    },
    "share_outstanding": "18.53",
    "last_issued": "20/11/2026",
    "max_days_overdue": 0,
    "activity": true,
    "history": [
      {
      "id": "fattura-2026-0014",
      "number": "2026-0014",
      "customer": "Ditta Azzurra",
      "description": "Lavori edili",
      "issued_on": "20/11/2026",
      "due_on": "15/01/2027",
      "amount": {
      "minor": 98000,
      "currency": "EUR",
      "text": "980,00 €"
    },
      "paid_on": null,
      "status": "open",
      "overdue": false,
      "days_overdue": 0,
      "paid_amount": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
      "residual": {
      "minor": 98000,
      "currency": "EUR",
      "text": "980,00 €"
    },
      "category_id": "cat-fatturato",
      "activity": true,
      "entry_id": null
    }
    ]
  },
    {
    "id": "cliente-rossi-costruzioni",
    "kind": "customer",
    "name": "Rossi Costruzioni",
    "count": 3,
    "count_paid": 2,
    "count_open": 1,
    "count_overdue": 1,
    "issued": {
      "minor": 575000,
      "currency": "EUR",
      "text": "5.750,00 €"
    },
    "paid": {
      "minor": 390000,
      "currency": "EUR",
      "text": "3.900,00 €"
    },
    "outstanding": {
      "minor": 185000,
      "currency": "EUR",
      "text": "1.850,00 €"
    },
    "overdue": {
      "minor": 185000,
      "currency": "EUR",
      "text": "1.850,00 €"
    },
    "due_30": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "beyond_30": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "share_outstanding": "34.97",
    "last_issued": "20/10/2026",
    "max_days_overdue": 5,
    "activity": true,
    "history": [
      {
      "id": "fattura-2026-0011",
      "number": "2026-0011",
      "customer": "Rossi Costruzioni",
      "description": "Lavori edili",
      "issued_on": "20/10/2026",
      "due_on": "25/11/2026",
      "amount": {
      "minor": 185000,
      "currency": "EUR",
      "text": "1.850,00 €"
    },
      "paid_on": null,
      "status": "overdue",
      "overdue": true,
      "days_overdue": 5,
      "paid_amount": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
      "residual": {
      "minor": 185000,
      "currency": "EUR",
      "text": "1.850,00 €"
    },
      "category_id": "cat-fatturato",
      "activity": true,
      "entry_id": null
    },
      {
      "id": "fattura-2026-0008",
      "number": "2026-0008",
      "customer": "Rossi Costruzioni",
      "description": "Lavori edili",
      "issued_on": "20/09/2026",
      "due_on": "10/10/2026",
      "amount": {
      "minor": 150000,
      "currency": "EUR",
      "text": "1.500,00 €"
    },
      "paid_on": "15/10/2026",
      "status": "paid",
      "overdue": false,
      "days_overdue": 0,
      "paid_amount": {
      "minor": 150000,
      "currency": "EUR",
      "text": "1.500,00 €"
    },
      "residual": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
      "category_id": "cat-fatturato",
      "activity": true,
      "entry_id": null
    },
      {
      "id": "fattura-2026-0009",
      "number": "2026-0009",
      "customer": "Rossi Costruzioni",
      "description": "Consulenza",
      "issued_on": "01/10/2026",
      "due_on": "31/10/2026",
      "amount": {
      "minor": 240000,
      "currency": "EUR",
      "text": "2.400,00 €"
    },
      "paid_on": "03/11/2026",
      "status": "paid",
      "overdue": false,
      "days_overdue": 0,
      "paid_amount": {
      "minor": 240000,
      "currency": "EUR",
      "text": "2.400,00 €"
    },
      "residual": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
      "category_id": "cat-fatturato",
      "activity": true,
      "entry_id": null
    }
    ]
  },
    {
    "id": "cliente-studio-bianchi",
    "kind": "customer",
    "name": "Studio Bianchi",
    "count": 1,
    "count_paid": 0,
    "count_open": 1,
    "count_overdue": 0,
    "issued": {
      "minor": 72000,
      "currency": "EUR",
      "text": "720,00 €"
    },
    "paid": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "outstanding": {
      "minor": 72000,
      "currency": "EUR",
      "text": "720,00 €"
    },
    "overdue": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "due_30": {
      "minor": 72000,
      "currency": "EUR",
      "text": "720,00 €"
    },
    "beyond_30": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "share_outstanding": "13.61",
    "last_issued": "10/11/2026",
    "max_days_overdue": 0,
    "activity": true,
    "history": [
      {
      "id": "fattura-2026-0012",
      "number": "2026-0012",
      "customer": "Studio Bianchi",
      "description": "Consulenza ottobre",
      "issued_on": "10/11/2026",
      "due_on": "06/12/2026",
      "amount": {
      "minor": 72000,
      "currency": "EUR",
      "text": "720,00 €"
    },
      "paid_on": null,
      "status": "open",
      "overdue": false,
      "days_overdue": 0,
      "paid_amount": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
      "residual": {
      "minor": 72000,
      "currency": "EUR",
      "text": "720,00 €"
    },
      "category_id": "cat-fatturato",
      "activity": true,
      "entry_id": null
    }
    ]
  },
    {
    "id": "cliente-studio-neri",
    "kind": "customer",
    "name": "Studio Neri",
    "count": 0,
    "count_paid": 0,
    "count_open": 0,
    "count_overdue": 0,
    "issued": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "paid": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "outstanding": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "overdue": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "due_30": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "beyond_30": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "share_outstanding": "0.00",
    "last_issued": null,
    "max_days_overdue": 0,
    "activity": false,
    "history": []
  },
    {
    "id": "cliente-vendita-usato",
    "kind": "customer",
    "name": "Vendita usato",
    "count": 1,
    "count_paid": 0,
    "count_open": 1,
    "count_overdue": 0,
    "issued": {
      "minor": 50000,
      "currency": "EUR",
      "text": "500,00 €"
    },
    "paid": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "outstanding": {
      "minor": 50000,
      "currency": "EUR",
      "text": "500,00 €"
    },
    "overdue": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "due_30": {
      "minor": 50000,
      "currency": "EUR",
      "text": "500,00 €"
    },
    "beyond_30": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "share_outstanding": "9.45",
    "last_issued": "05/11/2026",
    "max_days_overdue": 0,
    "activity": false,
    "history": [
      {
      "id": "fattura-2026-0015",
      "number": "2026-0015",
      "customer": "Vendita usato",
      "description": "Vendita usato",
      "issued_on": "05/11/2026",
      "due_on": "10/12/2026",
      "amount": {
      "minor": 50000,
      "currency": "EUR",
      "text": "500,00 €"
    },
      "paid_on": null,
      "status": "open",
      "overdue": false,
      "days_overdue": 0,
      "paid_amount": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
      "residual": {
      "minor": 50000,
      "currency": "EUR",
      "text": "500,00 €"
    },
      "category_id": "cat-casa",
      "activity": false,
      "entry_id": null
    }
    ]
  },
    {
    "id": "cliente-verdi-impianti",
    "kind": "customer",
    "name": "Verdi Impianti",
    "count": 1,
    "count_paid": 0,
    "count_open": 1,
    "count_overdue": 0,
    "issued": {
      "minor": 124000,
      "currency": "EUR",
      "text": "1.240,00 €"
    },
    "paid": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "outstanding": {
      "minor": 124000,
      "currency": "EUR",
      "text": "1.240,00 €"
    },
    "overdue": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "due_30": {
      "minor": 124000,
      "currency": "EUR",
      "text": "1.240,00 €"
    },
    "beyond_30": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "share_outstanding": "23.44",
    "last_issued": "18/11/2026",
    "max_days_overdue": 0,
    "activity": true,
    "history": [
      {
      "id": "fattura-2026-0013",
      "number": "2026-0013",
      "customer": "Verdi Impianti",
      "description": "Impianto elettrico",
      "issued_on": "18/11/2026",
      "due_on": "20/12/2026",
      "amount": {
      "minor": 124000,
      "currency": "EUR",
      "text": "1.240,00 €"
    },
      "paid_on": null,
      "status": "open",
      "overdue": false,
      "days_overdue": 0,
      "paid_amount": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
      "residual": {
      "minor": 124000,
      "currency": "EUR",
      "text": "1.240,00 €"
    },
      "category_id": "cat-fatturato",
      "activity": true,
      "entry_id": null
    }
    ]
  }
  ],
  "month": {
    "month": "01/11/2026",
    "issued": {
      "minor": 344000,
      "currency": "EUR",
      "text": "3.440,00 €"
    },
    "issued_count": 4,
    "collected": {
      "minor": 240000,
      "currency": "EUR",
      "text": "2.400,00 €"
    },
    "collected_count": 1
  },
  "rule": "Il registro mostra tutte le controparti registrate, con e senza documenti, alla data di riferimento: una controparte senza documenti ha tutti i totali a zero. Il residuo di una controparte è la somma dei residui delle sue fatture aperte; una fattura è scaduta quando la scadenza è precedente alla data di riferimento e il residuo è maggiore di zero. Le fatture emesse dopo la data di riferimento non sono in questo registro. Da incassare (clienti) e da pagare (fornitori) sono due totali separati e non si compensano. Lo storico di una controparte elenca i suoi documenti e i pagamenti collegati, non i movimenti generici. Non è uno strumento di fatturazione elettronica né di conservazione a norma; niente IVA e niente imponibile in questa pagina.",
  "missing": [
    "Categorie taggate `attività`: Fatturato.",
    "Nessun fornitore registrato: in questa versione il prodotto registra solo clienti.",
    "Nessuna fattura ricevuta registrata: in questa versione il prodotto registra solo documenti emessi.",
    "Niente IVA e niente imponibile in questa pagina.",
    "Anagrafica nome-solo in questa versione: niente partita IVA né contatti."
  ],
  "empty": false,
  "count_customers": 6,
  "count_with_documents": 5,
  "count_with_open": 5,
  "count_overdue": 1
};

export const COUNTERPARTIES_VUOTO: CounterpartiesOverviewDto = {
  "as_of": "30/11/2026",
  "base": "EUR",
  "totals": {
    "issued": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "paid": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "outstanding": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "overdue": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "due_30": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "beyond_30": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "count_total": 0,
    "count_open": 0,
    "count_overdue": 0,
    "count_paid": 0,
    "count_due_30": 0,
    "count_beyond_30": 0
  },
  "activity_totals": {
    "issued": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "paid": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "outstanding": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "overdue": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "due_30": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "beyond_30": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "count_total": 0,
    "count_open": 0,
    "count_overdue": 0,
    "count_paid": 0,
    "count_due_30": 0,
    "count_beyond_30": 0
  },
  "suppliers": {
    "issued": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "paid": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "outstanding": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "overdue": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "due_30": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "beyond_30": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "count_total": 0,
    "count_open": 0,
    "count_overdue": 0,
    "count_paid": 0,
    "count_due_30": 0,
    "count_beyond_30": 0
  },
  "rows": [],
  "month": {
    "month": "01/11/2026",
    "issued": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "issued_count": 0,
    "collected": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "collected_count": 0
  },
  "rule": "Il registro mostra tutte le controparti registrate, con e senza documenti, alla data di riferimento: una controparte senza documenti ha tutti i totali a zero. Il residuo di una controparte è la somma dei residui delle sue fatture aperte; una fattura è scaduta quando la scadenza è precedente alla data di riferimento e il residuo è maggiore di zero. Le fatture emesse dopo la data di riferimento non sono in questo registro. Da incassare (clienti) e da pagare (fornitori) sono due totali separati e non si compensano. Lo storico di una controparte elenca i suoi documenti e i pagamenti collegati, non i movimenti generici. Non è uno strumento di fatturazione elettronica né di conservazione a norma; niente IVA e niente imponibile in questa pagina.",
  "missing": [
    "Nessuna categoria taggata `attività`: i subtotali di attività sono vuoti.",
    "Nessun fornitore registrato: in questa versione il prodotto registra solo clienti.",
    "Nessuna fattura ricevuta registrata: in questa versione il prodotto registra solo documenti emessi.",
    "Niente IVA e niente imponibile in questa pagina.",
    "Anagrafica nome-solo in questa versione: niente partita IVA né contatti.",
    "Nessuna controparte in anagrafica fino al 30/11/2026."
  ],
  "empty": true,
  "count_customers": 0,
  "count_with_documents": 0,
  "count_with_open": 0,
  "count_overdue": 0
};
