import type { ActivitySummaryDto } from "../bindings.specta";

/** ATT-1 — Fixture generate da `att01_fixture_emit.py` (golden §15.1). */
export const ACTIVITY_GOLDEN_A: ActivitySummaryDto = {
  "from": "01/11/2026",
  "to": "30/11/2026",
  "previous_from": "02/10/2026",
  "previous_to": "31/10/2026",
  "as_of": "30/11/2026",
  "base": "EUR",
  "totals": {
    "revenue": {
      "minor": 640000,
      "currency": "EUR",
      "text": "6.400,00 €"
    },
    "costs": {
      "minor": 230000,
      "currency": "EUR",
      "text": "2.300,00 €"
    },
    "margin": {
      "minor": 410000,
      "currency": "EUR",
      "text": "4.100,00 €"
    },
    "margin_pct": "64.06"
  },
  "previous": {
    "revenue": {
      "minor": 580000,
      "currency": "EUR",
      "text": "5.800,00 €"
    },
    "costs": {
      "minor": 205000,
      "currency": "EUR",
      "text": "2.050,00 €"
    },
    "margin": {
      "minor": 375000,
      "currency": "EUR",
      "text": "3.750,00 €"
    },
    "margin_pct": "64.66"
  },
  "revenue_delta": {
    "delta": {
      "minor": 60000,
      "currency": "EUR",
      "text": "600,00 €"
    },
    "delta_pct": "10.34"
  },
  "costs_delta": {
    "delta": {
      "minor": 25000,
      "currency": "EUR",
      "text": "250,00 €"
    },
    "delta_pct": "12.20"
  },
  "margin_delta": {
    "delta": {
      "minor": 35000,
      "currency": "EUR",
      "text": "350,00 €"
    },
    "delta_pct": "9.33"
  },
  "margin_delta_pp": "-0.59",
  "revenue_by_category": [
    {
      "name": "Fatturato",
      "total": {
        "minor": 640000,
        "currency": "EUR",
        "text": "6.400,00 €"
      },
      "share": "100.00"
    }
  ],
  "costs_by_category": [
    {
      "name": "Materiali",
      "total": {
        "minor": 125000,
        "currency": "EUR",
        "text": "1.250,00 €"
      },
      "share": "54.35"
    },
    {
      "name": "Servizi professionali",
      "total": {
        "minor": 105000,
        "currency": "EUR",
        "text": "1.050,00 €"
      },
      "share": "45.65"
    }
  ],
  "receivables": {
    "outstanding": {
      "minor": 381000,
      "currency": "EUR",
      "text": "3.810,00 €"
    },
    "overdue": {
      "minor": 185000,
      "currency": "EUR",
      "text": "1.850,00 €"
    },
    "paid_in_period": {
      "minor": 240000,
      "currency": "EUR",
      "text": "2.400,00 €"
    },
    "open_count": 3,
    "overdue_count": 1,
    "paid_count": 1,
    "excluded_count": 0,
    "lines": [
      {
        "number": "2026-0011",
        "customer": "Rossi Costruzioni",
        "due_on": "25/11/2026",
        "amount": {
          "minor": 185000,
          "currency": "EUR",
          "text": "1.850,00 €"
        },
        "overdue": true,
        "days_overdue": 5
      },
      {
        "number": "2026-0012",
        "customer": "Studio Bianchi",
        "due_on": "06/12/2026",
        "amount": {
          "minor": 72000,
          "currency": "EUR",
          "text": "720,00 €"
        },
        "overdue": false,
        "days_overdue": 0
      },
      {
        "number": "2026-0013",
        "customer": "Verdi Impianti",
        "due_on": "20/12/2026",
        "amount": {
          "minor": 124000,
          "currency": "EUR",
          "text": "1.240,00 €"
        },
        "overdue": false,
        "days_overdue": 0
      }
    ]
  },
  "upcoming": {
    "expected_in": {
      "minor": 196000,
      "currency": "EUR",
      "text": "1.960,00 €"
    },
    "expected_out": {
      "minor": 77000,
      "currency": "EUR",
      "text": "770,00 €"
    },
    "balance": {
      "minor": 119000,
      "currency": "EUR",
      "text": "1.190,00 €"
    },
    "entries": [
      {
        "date": "01/12/2026",
        "name": "Canone studio",
        "source": "scadenza programmata",
        "amount": {
          "minor": -65000,
          "currency": "EUR",
          "text": "-650,00 €"
        }
      },
      {
        "date": "06/12/2026",
        "name": "Fattura 2026-0012 — Studio Bianchi",
        "source": "fattura",
        "amount": {
          "minor": 72000,
          "currency": "EUR",
          "text": "720,00 €"
        }
      },
      {
        "date": "09/12/2026",
        "name": "Bolletta studio",
        "source": "scadenza programmata",
        "amount": {
          "minor": -12000,
          "currency": "EUR",
          "text": "-120,00 €"
        }
      },
      {
        "date": "20/12/2026",
        "name": "Fattura 2026-0013 — Verdi Impianti",
        "source": "fattura",
        "amount": {
          "minor": 124000,
          "currency": "EUR",
          "text": "1.240,00 €"
        }
      }
    ],
    "beyond_count": 0
  },
  "trend": [
    {
      "label": "Giugno 2026",
      "revenue": {
        "minor": 520000,
        "currency": "EUR",
        "text": "5.200,00 €"
      },
      "costs": {
        "minor": 190000,
        "currency": "EUR",
        "text": "1.900,00 €"
      },
      "margin": {
        "minor": 330000,
        "currency": "EUR",
        "text": "3.300,00 €"
      }
    },
    {
      "label": "Luglio 2026",
      "revenue": {
        "minor": 560000,
        "currency": "EUR",
        "text": "5.600,00 €"
      },
      "costs": {
        "minor": 210000,
        "currency": "EUR",
        "text": "2.100,00 €"
      },
      "margin": {
        "minor": 350000,
        "currency": "EUR",
        "text": "3.500,00 €"
      }
    },
    {
      "label": "Agosto 2026",
      "revenue": {
        "minor": 490000,
        "currency": "EUR",
        "text": "4.900,00 €"
      },
      "costs": {
        "minor": 175000,
        "currency": "EUR",
        "text": "1.750,00 €"
      },
      "margin": {
        "minor": 315000,
        "currency": "EUR",
        "text": "3.150,00 €"
      }
    },
    {
      "label": "Settembre 2026",
      "revenue": {
        "minor": 610000,
        "currency": "EUR",
        "text": "6.100,00 €"
      },
      "costs": {
        "minor": 240000,
        "currency": "EUR",
        "text": "2.400,00 €"
      },
      "margin": {
        "minor": 370000,
        "currency": "EUR",
        "text": "3.700,00 €"
      }
    },
    {
      "label": "Ottobre 2026",
      "revenue": {
        "minor": 580000,
        "currency": "EUR",
        "text": "5.800,00 €"
      },
      "costs": {
        "minor": 205000,
        "currency": "EUR",
        "text": "2.050,00 €"
      },
      "margin": {
        "minor": 375000,
        "currency": "EUR",
        "text": "3.750,00 €"
      }
    },
    {
      "label": "Novembre 2026",
      "revenue": {
        "minor": 640000,
        "currency": "EUR",
        "text": "6.400,00 €"
      },
      "costs": {
        "minor": 230000,
        "currency": "EUR",
        "text": "2.300,00 €"
      },
      "margin": {
        "minor": 410000,
        "currency": "EUR",
        "text": "4.100,00 €"
      }
    }
  ],
  "trend_totals": {
    "revenue": {
      "minor": 3400000,
      "currency": "EUR",
      "text": "34.000,00 €"
    },
    "costs": {
      "minor": 1250000,
      "currency": "EUR",
      "text": "12.500,00 €"
    },
    "margin": {
      "minor": 2150000,
      "currency": "EUR",
      "text": "21.500,00 €"
    },
    "margin_pct": "63.24"
  },
  "average_monthly_margin": {
    "minor": 358333,
    "currency": "EUR",
    "text": "3.583,33 €"
  },
  "activity_categories": [
    "Fatturato",
    "Materiali",
    "Servizi professionali",
    "Utenze studio"
  ],
  "rule": "Il riepilogo conta solo le categorie con il tag `attività`, in base di cassa: le fatture emesse non incassate sono solo incassi attesi; l'incassato nel periodo è già compreso nei ricavi.",
  "missing": [
    "Fatture escluse perché in categoria non di attività: 0.",
    "Nessun debito verso fornitori in v1: le uscite attese sono solo le scadenze programmate.",
    "Abbonamenti rilevati dai movimenti esclusi dalle uscite attese: sono stime, non scadenze dichiarate.",
    "Niente IVA e niente imponibile in questa pagina."
  ],
  "empty": false
};

export const ACTIVITY_VUOTO: ActivitySummaryDto = {
  "from": "01/11/2026",
  "to": "30/11/2026",
  "previous_from": "02/10/2026",
  "previous_to": "31/10/2026",
  "as_of": "30/11/2026",
  "base": "EUR",
  "totals": {
    "revenue": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "costs": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "margin": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "margin_pct": null
  },
  "previous": {
    "revenue": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "costs": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "margin": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "margin_pct": null
  },
  "revenue_delta": {
    "delta": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "delta_pct": null
  },
  "costs_delta": {
    "delta": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "delta_pct": null
  },
  "margin_delta": {
    "delta": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "delta_pct": null
  },
  "margin_delta_pp": null,
  "revenue_by_category": [],
  "costs_by_category": [],
  "receivables": {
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
    "paid_in_period": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "open_count": 0,
    "overdue_count": 0,
    "paid_count": 0,
    "excluded_count": 0,
    "lines": []
  },
  "upcoming": {
    "expected_in": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "expected_out": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "balance": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "entries": [],
    "beyond_count": 0
  },
  "trend": [
    {
      "label": "Giugno 2026",
      "revenue": {
        "minor": 0,
        "currency": "EUR",
        "text": "0,00 €"
      },
      "costs": {
        "minor": 0,
        "currency": "EUR",
        "text": "0,00 €"
      },
      "margin": {
        "minor": 0,
        "currency": "EUR",
        "text": "0,00 €"
      }
    },
    {
      "label": "Luglio 2026",
      "revenue": {
        "minor": 0,
        "currency": "EUR",
        "text": "0,00 €"
      },
      "costs": {
        "minor": 0,
        "currency": "EUR",
        "text": "0,00 €"
      },
      "margin": {
        "minor": 0,
        "currency": "EUR",
        "text": "0,00 €"
      }
    },
    {
      "label": "Agosto 2026",
      "revenue": {
        "minor": 0,
        "currency": "EUR",
        "text": "0,00 €"
      },
      "costs": {
        "minor": 0,
        "currency": "EUR",
        "text": "0,00 €"
      },
      "margin": {
        "minor": 0,
        "currency": "EUR",
        "text": "0,00 €"
      }
    },
    {
      "label": "Settembre 2026",
      "revenue": {
        "minor": 0,
        "currency": "EUR",
        "text": "0,00 €"
      },
      "costs": {
        "minor": 0,
        "currency": "EUR",
        "text": "0,00 €"
      },
      "margin": {
        "minor": 0,
        "currency": "EUR",
        "text": "0,00 €"
      }
    },
    {
      "label": "Ottobre 2026",
      "revenue": {
        "minor": 0,
        "currency": "EUR",
        "text": "0,00 €"
      },
      "costs": {
        "minor": 0,
        "currency": "EUR",
        "text": "0,00 €"
      },
      "margin": {
        "minor": 0,
        "currency": "EUR",
        "text": "0,00 €"
      }
    },
    {
      "label": "Novembre 2026",
      "revenue": {
        "minor": 0,
        "currency": "EUR",
        "text": "0,00 €"
      },
      "costs": {
        "minor": 0,
        "currency": "EUR",
        "text": "0,00 €"
      },
      "margin": {
        "minor": 0,
        "currency": "EUR",
        "text": "0,00 €"
      }
    }
  ],
  "trend_totals": {
    "revenue": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "costs": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "margin": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "margin_pct": null
  },
  "average_monthly_margin": {
    "minor": 0,
    "currency": "EUR",
    "text": "0,00 €"
  },
  "activity_categories": [],
  "rule": "Il riepilogo conta solo le categorie con il tag `attività`, in base di cassa: le fatture emesse non incassate sono solo incassi attesi; l'incassato nel periodo è già compreso nei ricavi.",
  "missing": [
    "Nessuna categoria taggata `attività`: il riepilogo è vuoto.",
    "Nessun debito verso fornitori in v1: le uscite attese sono solo le scadenze programmate.",
    "Abbonamenti rilevati dai movimenti esclusi dalle uscite attese: sono stime, non scadenze dichiarate.",
    "Niente IVA e niente imponibile in questa pagina."
  ],
  "empty": true
};

export const ACTIVITY_IN_PERDITA: ActivitySummaryDto = {
  "from": "01/01/2027",
  "to": "31/01/2027",
  "previous_from": "01/12/2026",
  "previous_to": "31/12/2026",
  "as_of": "31/01/2027",
  "base": "EUR",
  "totals": {
    "revenue": {
      "minor": 120000,
      "currency": "EUR",
      "text": "1.200,00 €"
    },
    "costs": {
      "minor": 185000,
      "currency": "EUR",
      "text": "1.850,00 €"
    },
    "margin": {
      "minor": -65000,
      "currency": "EUR",
      "text": "-650,00 €"
    },
    "margin_pct": "-54.17"
  },
  "previous": {
    "revenue": {
      "minor": 200000,
      "currency": "EUR",
      "text": "2.000,00 €"
    },
    "costs": {
      "minor": 150000,
      "currency": "EUR",
      "text": "1.500,00 €"
    },
    "margin": {
      "minor": 50000,
      "currency": "EUR",
      "text": "500,00 €"
    },
    "margin_pct": "25.00"
  },
  "revenue_delta": {
    "delta": {
      "minor": -80000,
      "currency": "EUR",
      "text": "-800,00 €"
    },
    "delta_pct": "-40.00"
  },
  "costs_delta": {
    "delta": {
      "minor": 35000,
      "currency": "EUR",
      "text": "350,00 €"
    },
    "delta_pct": "23.33"
  },
  "margin_delta": {
    "delta": {
      "minor": -115000,
      "currency": "EUR",
      "text": "-1.150,00 €"
    },
    "delta_pct": "-230.00"
  },
  "margin_delta_pp": "-79.17",
  "revenue_by_category": [
    {
      "name": "Fatturato",
      "total": {
        "minor": 120000,
        "currency": "EUR",
        "text": "1.200,00 €"
      },
      "share": "100.00"
    }
  ],
  "costs_by_category": [
    {
      "name": "Materiali",
      "total": {
        "minor": 100000,
        "currency": "EUR",
        "text": "1.000,00 €"
      },
      "share": "54.05"
    },
    {
      "name": "Servizi professionali",
      "total": {
        "minor": 85000,
        "currency": "EUR",
        "text": "850,00 €"
      },
      "share": "45.95"
    }
  ],
  "receivables": {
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
    "paid_in_period": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "open_count": 0,
    "overdue_count": 0,
    "paid_count": 0,
    "excluded_count": 0,
    "lines": []
  },
  "upcoming": {
    "expected_in": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "expected_out": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "balance": {
      "minor": 0,
      "currency": "EUR",
      "text": "0,00 €"
    },
    "entries": [],
    "beyond_count": 0
  },
  "trend": [
    {
      "label": "Agosto 2026",
      "revenue": {
        "minor": 490000,
        "currency": "EUR",
        "text": "4.900,00 €"
      },
      "costs": {
        "minor": 175000,
        "currency": "EUR",
        "text": "1.750,00 €"
      },
      "margin": {
        "minor": 315000,
        "currency": "EUR",
        "text": "3.150,00 €"
      }
    },
    {
      "label": "Settembre 2026",
      "revenue": {
        "minor": 610000,
        "currency": "EUR",
        "text": "6.100,00 €"
      },
      "costs": {
        "minor": 240000,
        "currency": "EUR",
        "text": "2.400,00 €"
      },
      "margin": {
        "minor": 370000,
        "currency": "EUR",
        "text": "3.700,00 €"
      }
    },
    {
      "label": "Ottobre 2026",
      "revenue": {
        "minor": 580000,
        "currency": "EUR",
        "text": "5.800,00 €"
      },
      "costs": {
        "minor": 205000,
        "currency": "EUR",
        "text": "2.050,00 €"
      },
      "margin": {
        "minor": 375000,
        "currency": "EUR",
        "text": "3.750,00 €"
      }
    },
    {
      "label": "Novembre 2026",
      "revenue": {
        "minor": 640000,
        "currency": "EUR",
        "text": "6.400,00 €"
      },
      "costs": {
        "minor": 230000,
        "currency": "EUR",
        "text": "2.300,00 €"
      },
      "margin": {
        "minor": 410000,
        "currency": "EUR",
        "text": "4.100,00 €"
      }
    },
    {
      "label": "Dicembre 2026",
      "revenue": {
        "minor": 200000,
        "currency": "EUR",
        "text": "2.000,00 €"
      },
      "costs": {
        "minor": 150000,
        "currency": "EUR",
        "text": "1.500,00 €"
      },
      "margin": {
        "minor": 50000,
        "currency": "EUR",
        "text": "500,00 €"
      }
    },
    {
      "label": "Gennaio 2027",
      "revenue": {
        "minor": 120000,
        "currency": "EUR",
        "text": "1.200,00 €"
      },
      "costs": {
        "minor": 185000,
        "currency": "EUR",
        "text": "1.850,00 €"
      },
      "margin": {
        "minor": -65000,
        "currency": "EUR",
        "text": "-650,00 €"
      }
    }
  ],
  "trend_totals": {
    "revenue": {
      "minor": 2640000,
      "currency": "EUR",
      "text": "26.400,00 €"
    },
    "costs": {
      "minor": 1185000,
      "currency": "EUR",
      "text": "11.850,00 €"
    },
    "margin": {
      "minor": 1455000,
      "currency": "EUR",
      "text": "14.550,00 €"
    },
    "margin_pct": "55.11"
  },
  "average_monthly_margin": {
    "minor": 242500,
    "currency": "EUR",
    "text": "2.425,00 €"
  },
  "activity_categories": [
    "Fatturato",
    "Materiali",
    "Servizi professionali",
    "Utenze studio"
  ],
  "rule": "Il riepilogo conta solo le categorie con il tag `attività`, in base di cassa: le fatture emesse non incassate sono solo incassi attesi; l'incassato nel periodo è già compreso nei ricavi.",
  "missing": [
    "Fatture escluse perché in categoria non di attività: 0.",
    "Nessun debito verso fornitori in v1: le uscite attese sono solo le scadenze programmate.",
    "Abbonamenti rilevati dai movimenti esclusi dalle uscite attese: sono stime, non scadenze dichiarate.",
    "Niente IVA e niente imponibile in questa pagina."
  ],
  "empty": false
};
