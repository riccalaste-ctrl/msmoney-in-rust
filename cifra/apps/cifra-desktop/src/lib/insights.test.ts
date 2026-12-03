import { describe, expect, test } from "bun:test";
import { setLocale } from "./i18n";
import { insightBecause, insightDetail, insightTitle } from "./insights";

const subscription = {
  id: "sub:Immobiliare Verdi",
  kind: "subscription",
  title: "Addebito ricorrente: Immobiliare Verdi",
  detail: "12 addebiti tra 02/12/2025 e 02/11/2026, importo medio 950,00 €",
  because: "stessa controparte, importo entro ±5 %, almeno 3 occorrenze",
  amount: { minor: 95000, currency: "EUR", text: "950,00 €" },
};

const anomaly = {
  id: "anomaly:Casa",
  kind: "anomaly",
  title: "Spesa sopra la norma: Casa",
  detail: "1.396,12 € nel periodo contro una media di 1.000,00 €",
  because: "valore oltre media + 2 deviazioni standard degli ultimi 12 mesi",
  amount: { minor: 139612, currency: "EUR", text: "1.396,12 €" },
};

const concentration = {
  id: "conc:etf",
  kind: "concentration",
  title: "Concentrazione: ETF globale",
  detail: "63,0% del portafoglio",
  because: "peso della posizione sopra la soglia di concentrazione configurata",
  amount: { minor: 1682100, currency: "EUR", text: "16.821,00 €" },
};

describe("insight", () => {
  test("traduce abbonamenti con date e importo per lingua", () => {
    setLocale("it");
    expect(insightTitle(subscription)).toBe("Addebito ricorrente: Immobiliare Verdi");
    expect(insightDetail(subscription)).toBe(
      "12 addebiti tra 02/12/2025 e 02/11/2026, importo medio 950,00 €",
    );
    expect(insightBecause(subscription)).toBe(
      "stessa controparte, importo entro ±5 %, almeno 3 occorrenze",
    );

    setLocale("en");
    expect(insightTitle(subscription)).toBe("Recurring charge: Immobiliare Verdi");
    expect(insightDetail(subscription)).toBe(
      "12 charges between 12/02/2025 and 11/02/2026, average amount €950.00",
    );
    expect(insightBecause(subscription)).toBe(
      "same counterparty, amount within ±5%, at least 3 occurrences",
    );
  });

  test("traduce anomalie e conserva i nomi delle categorie", () => {
    setLocale("en");
    expect(insightTitle(anomaly)).toBe("Spending above normal: Casa");
    expect(insightDetail(anomaly)).toBe(
      "€1,396.12 in the period against an average of €1,000.00",
    );
    expect(insightBecause(anomaly)).toBe(
      "value above the 12-month mean + 2 standard deviations",
    );
  });

  test("lascia intatti i messaggi sconosciuti", () => {
    setLocale("en");
    const custom = { ...subscription, title: "Messaggio", detail: "Testo", because: "Perché" };
    expect(insightTitle(custom)).toBe("Messaggio");
    expect(insightDetail(custom)).toBe("Testo");
    expect(insightBecause(custom)).toBe("Perché");
  });

  test("traduce la concentrazione e riallinea la percentuale", () => {
    setLocale("it");
    expect(insightTitle(concentration)).toBe("Concentrazione: ETF globale");
    expect(insightDetail(concentration)).toBe("63 % del portafoglio");
    setLocale("en");
    expect(insightTitle(concentration)).toBe("Concentration: ETF globale");
    expect(insightDetail(concentration)).toBe("63% of the portfolio");
    expect(insightBecause(concentration)).toBe(
      "position weight above the configured concentration threshold",
    );
  });
});