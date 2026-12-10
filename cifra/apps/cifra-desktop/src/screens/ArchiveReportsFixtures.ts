import type { ArchiveReportDto } from "../bindings.specta";

/** ARC-1 — Fixture generate da `arc01_fixture_emit.py` (golden §22). */
export const ARCHIVE_REPORT_CUSTOM: ArchiveReportDto = {
  "kind": "personalizzato",
  "period_label": "dal 15/11/2026 al 15/12/2026",
  "start": "15/11/2026",
  "end": "15/12/2026",
  "statement": {
    "period_label": "dal 15/11/2026 al 15/12/2026",
    "start": "15/11/2026",
    "end": "15/12/2026",
    "statement": {
      "income": [{
        "id": "stipendio",
        "name": "Stipendio",
        "kind": "income",
        "essential": false,
        "total": {
      "minor": 290000,
      "currency": "EUR",
      "text": "2.900,00 €"
    }
      }],
      "expenses": [{
        "id": "casa",
        "name": "Casa",
        "kind": "expense",
        "essential": false,
        "total": {
      "minor": 80000,
      "currency": "EUR",
      "text": "800,00 €"
    }
      },
      {
        "id": "spesa",
        "name": "Spesa",
        "kind": "expense",
        "essential": false,
        "total": {
      "minor": 43456,
      "currency": "EUR",
      "text": "434,56 €"
    }
      }],
      "total_income": {
      "minor": 290000,
      "currency": "EUR",
      "text": "2.900,00 €"
    },
      "total_expenses": {
      "minor": 123456,
      "currency": "EUR",
      "text": "1.234,56 €"
    },
      "net": {
      "minor": 166544,
      "currency": "EUR",
      "text": "1.665,44 €"
    },
      "savings_rate": "57,4%"
    },
    "payees": [
      {
        "name": "Datore di lavoro",
        "kind": "income",
        "total": {
      "minor": 290000,
      "currency": "EUR",
      "text": "2.900,00 €"
    },
        "share": "100.00",
        "count": 1
      },
      {
        "name": "Supermercato",
        "kind": "expense",
        "total": {
      "minor": 43456,
      "currency": "EUR",
      "text": "434,56 €"
    },
        "share": "35.21",
        "count": 4
      }
    ],
    "accounts": [
      {
        "name": "Conto corrente",
        "income": {
      "minor": 290000,
      "currency": "EUR",
      "text": "2.900,00 €"
    },
        "expenses": {
      "minor": 123456,
      "currency": "EUR",
      "text": "1.234,56 €"
    },
        "net": {
      "minor": 166544,
      "currency": "EUR",
      "text": "1.665,44 €"
    },
        "count": 9
      }
    ],
    "comparison": {
      "label": "dal 15/10/2026 al 14/11/2026",
      "start": "15/10/2026",
      "end": "14/11/2026",
      "total_income": {
      "minor": 285000,
      "currency": "EUR",
      "text": "2.850,00 €"
    },
      "total_expenses": {
      "minor": 110000,
      "currency": "EUR",
      "text": "1.100,00 €"
    },
      "net": {
      "minor": 175000,
      "currency": "EUR",
      "text": "1.750,00 €"
    },
      "income_delta": {
      "minor": 5000,
      "currency": "EUR",
      "text": "50,00 €"
    },
      "expenses_delta": {
      "minor": 13456,
      "currency": "EUR",
      "text": "134,56 €"
    },
      "net_delta": {
      "minor": -8456,
      "currency": "EUR",
      "text": "-84,56 €"
    },
      "income_change": "1,8%",
      "expenses_change": "12,2%",
      "net_change": "-4,8%",
      "categories": [{
        "id": "stipendio",
        "name": "Stipendio",
        "kind": "income",
        "current": {
      "minor": 290000,
      "currency": "EUR",
      "text": "2.900,00 €"
    },
        "previous": {
      "minor": 285000,
      "currency": "EUR",
      "text": "2.850,00 €"
    },
        "delta": {
      "minor": 5000,
      "currency": "EUR",
      "text": "50,00 €"
    },
        "change": "1,8%"
      },
      {
        "id": "casa",
        "name": "Casa",
        "kind": "expense",
        "current": {
      "minor": 80000,
      "currency": "EUR",
      "text": "800,00 €"
    },
        "previous": {
      "minor": 78000,
      "currency": "EUR",
      "text": "780,00 €"
    },
        "delta": {
      "minor": 2000,
      "currency": "EUR",
      "text": "20,00 €"
    },
        "change": "2,6%"
      },
      {
        "id": "spesa",
        "name": "Spesa",
        "kind": "expense",
        "current": {
      "minor": 43456,
      "currency": "EUR",
      "text": "434,56 €"
    },
        "previous": {
      "minor": 32000,
      "currency": "EUR",
      "text": "320,00 €"
    },
        "delta": {
      "minor": 11456,
      "currency": "EUR",
      "text": "114,56 €"
    },
        "change": "35,8%"
      }]
    }
  },
  "net_worth": {
    "as_of": "31/12/2026",
    "current": {
      "as_of": "31/12/2026",
      "liquid": {
      "minor": 4235075,
      "currency": "EUR",
      "text": "42.350,75 €"
    },
      "invested": {
      "minor": 9840000,
      "currency": "EUR",
      "text": "98.400,00 €"
    },
      "other_assets": {
      "minor": 18500000,
      "currency": "EUR",
      "text": "185.000,00 €"
    },
      "assets": {
      "minor": 32575075,
      "currency": "EUR",
      "text": "325.750,75 €"
    },
      "liabilities": {
      "minor": 14230050,
      "currency": "EUR",
      "text": "142.300,50 €"
    },
      "net": {
      "minor": 18345025,
      "currency": "EUR",
      "text": "183.450,25 €"
    }
    },
    "previous": {
      "as_of": "31/12/2025",
      "liquid": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
      "invested": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
      "other_assets": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
      "assets": {
      "minor": 30130025,
      "currency": "EUR",
      "text": "301.300,25 €"
    },
      "liabilities": {
      "minor": 13218025,
      "currency": "EUR",
      "text": "132.180,25 €"
    },
      "net": {
      "minor": 16912000,
      "currency": "EUR",
      "text": "169.120,00 €"
    }
    },
    "liquid_share": "13.00",
    "invested_share": "30.21",
    "other_share": "56.79",
    "net_delta": {
      "minor": 1433025,
      "currency": "EUR",
      "text": "14.330,25 €"
    },
    "net_delta_pct": "8.47"
  },
  "declaration": {
    "year": 2026,
    "as_of": "31/12/2026",
    "base": "EUR",
    "rows": [{
        "quadro": "RL",
        "label": "Plusvalenze realizzate",
        "amount": {
      "minor": 10000,
      "currency": "EUR",
      "text": "100,00 €"
    },
        "note": null
      },
      {
        "quadro": "RL",
        "label": "Minusvalenze realizzate",
        "amount": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
        "note": null
      },
      {
        "quadro": "RL",
        "label": "Saldo redditi diversi",
        "amount": {
      "minor": 10000,
      "currency": "EUR",
      "text": "100,00 €"
    },
        "note": null
      },
      {
        "quadro": "RM",
        "label": "Proventi da investimenti",
        "amount": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
        "note": null
      },
      {
        "quadro": "RW",
        "label": "Prodotti finanziari esteri",
        "amount": {
      "minor": 60000,
      "currency": "EUR",
      "text": "600,00 €"
    },
        "note": null
      },
      {
        "quadro": "RW",
        "label": "Quota estera",
        "amount": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
        "note": null
      },
      {
        "quadro": "RW",
        "label": "IVAFE stimata",
        "amount": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
        "note": null
      },
      {
        "quadro": "IM",
        "label": "Imposta stimata (26 %)",
        "amount": {
      "minor": 2600,
      "currency": "EUR",
      "text": "26,00 €"
    },
        "note": null
      },
      {
        "quadro": "IM",
        "label": "Bollo stimato (0,20 %)",
        "amount": {
      "minor": 120,
      "currency": "EUR",
      "text": "1,20 €"
    },
        "note": null
      },
      {
        "quadro": "IM",
        "label": "Totale imposte stimate",
        "amount": {
      "minor": 2720,
      "currency": "EUR",
      "text": "27,20 €"
    },
        "note": null
      }],
    "carry": [
      {
        "year": 2026,
        "amount": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
        "expiry_year": 2030
      }
    ],
    "rule_info": {
      "year": 2026,
      "status": "unverified",
      "source": "Regole fiscali seed (rules/IT/2026.toml)",
      "verified_on": null,
      "verified_by": null,
      "notes": null,
      "capital_gains_rate": "0.26",
      "stamp_duty_rate": "0.002",
      "ivafe_rate": "0.002"
    },
    "rule": "Prospetto di supporto alla dichiarazione (FIS-4).",
    "empty": false,
    "missing": ["Regola fiscale non verificata: imposte assenti."]
  },
  "rule": "Conto economico dell'intervallo con confronto alla stessa durata immediatamente precedente.",
  "missing": [],
  "empty": false
};

export const ARCHIVE_REPORT_VUOTO: ArchiveReportDto = {
  "kind": "personalizzato",
  "period_label": "dal 15/11/2026 al 15/12/2026",
  "start": "15/11/2026",
  "end": "15/12/2026",
  "statement": {
    "period_label": "dal 15/11/2026 al 15/12/2026",
    "start": "15/11/2026",
    "end": "15/12/2026",
    "statement": {
      "income": [],
      "expenses": [],
      "total_income": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
      "total_expenses": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
      "net": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
      "savings_rate": "0,0%"
    },
    "payees": [],
    "accounts": [],
    "comparison": {
      "label": "dal 15/10/2026 al 14/11/2026",
      "start": "15/10/2026",
      "end": "14/11/2026",
      "total_income": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
      "total_expenses": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
      "net": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
      "income_delta": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
      "expenses_delta": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
      "net_delta": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
      "income_change": null,
      "expenses_change": null,
      "net_change": null,
      "categories": []
    }
  },
  "net_worth": null,
  "declaration": null,
  "rule": "Conto economico dell'intervallo con confronto alla stessa durata immediatamente precedente.",
  "missing": [],
  "empty": true
};
