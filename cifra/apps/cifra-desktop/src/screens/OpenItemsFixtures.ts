import type { OpenItemsOverviewDto } from "../bindings.specta";

/** ATT-4 — Fixture generate da `att04_fixture_emit.py` (golden §15.4). */
export const OPEN_ITEMS_GOLDEN_A: OpenItemsOverviewDto = {
  "as_of": "30/11/2026",
  "base": "EUR",
  "receivable": {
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
  "activity_receivable": {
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
  "payable": {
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
  "ranking": [
    {
      "id": "fattura-2026-0011",
      "number": "2026-0011",
      "counterparty": "Rossi Costruzioni",
      "counterparty_id": "cliente-rossi-costruzioni",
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
      "days_to_due": -5,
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
      "share_outstanding": "34.97",
      "category_id": "cat-fatturato",
      "activity": true,
      "entry_id": null,
      "account_id": null
    },
    {
      "id": "fattura-2026-0013",
      "number": "2026-0013",
      "counterparty": "Verdi Impianti",
      "counterparty_id": "cliente-verdi-impianti",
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
      "days_to_due": 20,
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
      "share_outstanding": "23.44",
      "category_id": "cat-fatturato",
      "activity": true,
      "entry_id": null,
      "account_id": null
    },
    {
      "id": "fattura-2026-0014",
      "number": "2026-0014",
      "counterparty": "Ditta Azzurra",
      "counterparty_id": "cliente-ditta-azzurra",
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
      "days_to_due": 46,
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
      "share_outstanding": "18.53",
      "category_id": "cat-fatturato",
      "activity": true,
      "entry_id": null,
      "account_id": null
    },
    {
      "id": "fattura-2026-0012",
      "number": "2026-0012",
      "counterparty": "Studio Bianchi",
      "counterparty_id": "cliente-studio-bianchi",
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
      "days_to_due": 6,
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
      "share_outstanding": "13.61",
      "category_id": "cat-fatturato",
      "activity": true,
      "entry_id": null,
      "account_id": null
    },
    {
      "id": "fattura-2026-0015",
      "number": "2026-0015",
      "counterparty": "Vendita usato",
      "counterparty_id": "cliente-vendita-usato",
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
      "days_to_due": 10,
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
      "share_outstanding": "9.45",
      "category_id": "cat-casa",
      "activity": false,
      "entry_id": null,
      "account_id": null
    }
  ],
  "payable_ranking": [],
  "schedule": [
    {
      "date": "25/11/2026",
      "receivable": {
      "minor": 185000,
      "currency": "EUR",
      "text": "1.850,00 €"
    },
      "payable": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
      "count_receivable": 1,
      "count_payable": 0,
      "overdue": true,
      "items": [
        {
      "id": "fattura-2026-0011",
      "number": "2026-0011",
      "counterparty": "Rossi Costruzioni",
      "counterparty_id": "cliente-rossi-costruzioni",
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
      "days_to_due": -5,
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
      "share_outstanding": "34.97",
      "category_id": "cat-fatturato",
      "activity": true,
      "entry_id": null,
      "account_id": null
    }
      ]
    },
    {
      "date": "06/12/2026",
      "receivable": {
      "minor": 72000,
      "currency": "EUR",
      "text": "720,00 €"
    },
      "payable": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
      "count_receivable": 1,
      "count_payable": 0,
      "overdue": false,
      "items": [
        {
      "id": "fattura-2026-0012",
      "number": "2026-0012",
      "counterparty": "Studio Bianchi",
      "counterparty_id": "cliente-studio-bianchi",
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
      "days_to_due": 6,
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
      "share_outstanding": "13.61",
      "category_id": "cat-fatturato",
      "activity": true,
      "entry_id": null,
      "account_id": null
    }
      ]
    },
    {
      "date": "10/12/2026",
      "receivable": {
      "minor": 50000,
      "currency": "EUR",
      "text": "500,00 €"
    },
      "payable": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
      "count_receivable": 1,
      "count_payable": 0,
      "overdue": false,
      "items": [
        {
      "id": "fattura-2026-0015",
      "number": "2026-0015",
      "counterparty": "Vendita usato",
      "counterparty_id": "cliente-vendita-usato",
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
      "days_to_due": 10,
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
      "share_outstanding": "9.45",
      "category_id": "cat-casa",
      "activity": false,
      "entry_id": null,
      "account_id": null
    }
      ]
    },
    {
      "date": "20/12/2026",
      "receivable": {
      "minor": 124000,
      "currency": "EUR",
      "text": "1.240,00 €"
    },
      "payable": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
      "count_receivable": 1,
      "count_payable": 0,
      "overdue": false,
      "items": [
        {
      "id": "fattura-2026-0013",
      "number": "2026-0013",
      "counterparty": "Verdi Impianti",
      "counterparty_id": "cliente-verdi-impianti",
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
      "days_to_due": 20,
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
      "share_outstanding": "23.44",
      "category_id": "cat-fatturato",
      "activity": true,
      "entry_id": null,
      "account_id": null
    }
      ]
    },
    {
      "date": "15/01/2027",
      "receivable": {
      "minor": 98000,
      "currency": "EUR",
      "text": "980,00 €"
    },
      "payable": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
      "count_receivable": 1,
      "count_payable": 0,
      "overdue": false,
      "items": [
        {
      "id": "fattura-2026-0014",
      "number": "2026-0014",
      "counterparty": "Ditta Azzurra",
      "counterparty_id": "cliente-ditta-azzurra",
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
      "days_to_due": 46,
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
      "share_outstanding": "18.53",
      "category_id": "cat-fatturato",
      "activity": true,
      "entry_id": null,
      "account_id": null
    }
      ]
    }
  ],
  "closed_month": [
    {
      "id": "fattura-2026-0009",
      "number": "2026-0009",
      "counterparty": "Rossi Costruzioni",
      "counterparty_id": "cliente-rossi-costruzioni",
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
      "days_to_due": -30,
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
      "share_outstanding": null,
      "category_id": "cat-fatturato",
      "activity": true,
      "entry_id": null,
      "account_id": null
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
  "count_debtors": 5,
  "average_outstanding": {
      "minor": 105800,
      "currency": "EUR",
      "text": "1.058,00 €"
    },
  "rule": "La graduatoria elenca le partite aperte alla data di riferimento, dalla più grande alla più piccola: una partita è aperta finché non è incassata o pagata per intero; il residuo è l'importo meno i versamenti registrati. Una partita è scaduta quando la scadenza è precedente alla data di riferimento e il residuo è maggiore di zero. Le fatture emesse dopo la data di riferimento non sono in questa pagina. Lo scadenzario raggruppa le stesse partite per data di scadenza: la sua somma è il residuo del lato. Da incassare e da pagare sono due totali separati e non si compensano. Una partita chiusa mostra il movimento che l'ha chiusa; una partita aperta non ha ancora movimenti collegati. Le voci programmate non sono partite aperte: sono in Attività e in Agenda. Non è uno strumento di fatturazione elettronica né di conservazione a norma; niente IVA e niente imponibile in questa pagina.",
  "missing": [
    "Categorie taggate `attività`: Fatturato.",
    "Nessun fornitore registrato: in questa versione il prodotto registra solo clienti.",
    "Nessuna fattura ricevuta registrata: in questa versione il prodotto registra solo documenti emessi.",
    "Nessuna partita aperta non documentale in questa versione: solo le fatture emesse sono partite aperte.",
    "I pagamenti parziali e le fatture annullate non sono registrati in questa versione: i residui sono interi o zero.",
    "Le voci programmate non sono partite aperte: sono in Attività e in Agenda.",
    "Niente IVA e niente imponibile in questa pagina.",
    "Il beneficiario della scrittura di incasso è creato dal nome del cliente: due omonimi condividono lo stesso beneficiario nei movimenti."
  ],
  "empty": false
};

export const OPEN_ITEMS_VUOTO: OpenItemsOverviewDto = {
  "as_of": "30/11/2026",
  "base": "EUR",
  "receivable": {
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
  "activity_receivable": {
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
  "payable": {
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
  "ranking": [],
  "payable_ranking": [],
  "schedule": [],
  "closed_month": [],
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
  "count_debtors": 0,
  "average_outstanding": null,
  "rule": "La graduatoria elenca le partite aperte alla data di riferimento, dalla più grande alla più piccola: una partita è aperta finché non è incassata o pagata per intero; il residuo è l'importo meno i versamenti registrati. Una partita è scaduta quando la scadenza è precedente alla data di riferimento e il residuo è maggiore di zero. Le fatture emesse dopo la data di riferimento non sono in questa pagina. Lo scadenzario raggruppa le stesse partite per data di scadenza: la sua somma è il residuo del lato. Da incassare e da pagare sono due totali separati e non si compensano. Una partita chiusa mostra il movimento che l'ha chiusa; una partita aperta non ha ancora movimenti collegati. Le voci programmate non sono partite aperte: sono in Attività e in Agenda. Non è uno strumento di fatturazione elettronica né di conservazione a norma; niente IVA e niente imponibile in questa pagina.",
  "missing": [
    "Nessuna categoria taggata `attività`: i subtotali di attività sono vuoti.",
    "Nessun fornitore registrato: in questa versione il prodotto registra solo clienti.",
    "Nessuna fattura ricevuta registrata: in questa versione il prodotto registra solo documenti emessi.",
    "Nessuna partita aperta non documentale in questa versione: solo le fatture emesse sono partite aperte.",
    "I pagamenti parziali e le fatture annullate non sono registrati in questa versione: i residui sono interi o zero.",
    "Le voci programmate non sono partite aperte: sono in Attività e in Agenda.",
    "Niente IVA e niente imponibile in questa pagina.",
    "Il beneficiario della scrittura di incasso è creato dal nome del cliente: due omonimi condividono lo stesso beneficiario nei movimenti.",
    "Nessuna partita aperta fino al 30/11/2026."
  ],
  "empty": true
};
