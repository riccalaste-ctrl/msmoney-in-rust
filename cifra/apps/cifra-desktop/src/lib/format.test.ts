import { describe, expect, test } from "bun:test";
import {
  formatCurrencyText,
  formatDate,
  formatDecimalText,
  formatMoney,
  formatMonthShort,
  formatMonthYear,
  formatNumber,
  formatPercent,
  formatPercentText,
  parseLocalizedNumber,
} from "./format";

describe("formatMoney", () => {
  test("usa separatori e simbolo italiani", () => {
    expect(formatMoney(123456, "EUR", "it")).toBe("1.234,56 €");
    expect(formatMoney(123456, "USD", "it")).toBe("1.234,56 USD");
  });

  test("usa separatori e simbolo inglesi", () => {
    expect(formatMoney(123456, "EUR", "en")).toBe("€1,234.56");
    expect(formatMoney(123456, "USD", "en")).toBe("$1,234.56");
  });

  test("gestisce zero, negativi e valute senza decimali", () => {
    expect(formatMoney(0, "EUR", "it")).toBe("0,00 €");
    expect(formatMoney(-123456, "EUR", "it")).toBe("-1.234,56 €");
    expect(formatMoney(-123456, "EUR", "en")).toBe("-€1,234.56");
    expect(formatMoney(1234, "JPY", "it")).toBe("1.234 JPY");
    expect(formatMoney(1234, "JPY", "en")).toBe("¥1,234");
  });

  test("arrotonda ai decimali della valuta", () => {
    expect(formatMoney(1, "EUR", "it")).toBe("0,01 €");
    expect(formatMoney(5, "USD", "en")).toBe("$0.05");
  });
});

describe("formatNumber", () => {
  test("separa migliaia e decimali per lingua", () => {
    expect(formatNumber(1234.5, "it", 2)).toBe("1.234,5");
    expect(formatNumber(1234.5, "en", 2)).toBe("1,234.5");
  });

  test("non aggiunge decimali inutili e gestisce i negativi", () => {
    expect(formatNumber(0, "it")).toBe("0");
    expect(formatNumber(-1234.567, "it", 2)).toBe("-1.234,57");
    expect(formatNumber(1234567, "en", 0)).toBe("1,234,567");
  });
});

describe("parseLocalizedNumber", () => {
  test("riconosce numeri italiani e inglesi", () => {
    expect(parseLocalizedNumber("1.234,56")).toBe(1234.56);
    expect(parseLocalizedNumber("1,234.56")).toBe(1234.56);
    expect(parseLocalizedNumber("-1.234,56")).toBe(-1234.56);
    expect(parseLocalizedNumber("18,4%")).toBe(18.4);
  });

  test("rifiuta valori ambigui o non numerici", () => {
    expect(parseLocalizedNumber("1.234")).toBe(1.234);
    expect(parseLocalizedNumber("1,234")).toBe(1.234);
    expect(parseLocalizedNumber("1.234.567")).toBeNull();
    expect(parseLocalizedNumber("abc")).toBeNull();
    expect(parseLocalizedNumber("")).toBeNull();
  });
});

describe("percentuali", () => {
  test("formatta frazioni per lingua", () => {
    expect(formatPercent(0.184, "it")).toBe("18,4 %");
    expect(formatPercent(0.184, "en")).toBe("18.4%");
    expect(formatPercent(0.18456, "it")).toBe("18,5 %");
    expect(formatPercent(-0.032, "en")).toBe("-3.2%");
  });

  test("riallinea percentuali già testuali e conserva gli invalidi", () => {
    expect(formatPercentText("63,0%", "it")).toBe("63 %");
    expect(formatPercentText("63,0%", "en")).toBe("63%");
    expect(formatPercentText("18,4%", "en")).toBe("18.4%");
    expect(formatPercentText("—", "it")).toBe("—");
  });
});

describe("formatDecimalText", () => {
  test("riallinea decimali del motore alla lingua attiva", () => {
    expect(formatDecimalText("82,7333", "it", 4)).toBe("82,7333");
    expect(formatDecimalText("82,7333", "en", 4)).toBe("82.7333");
    expect(formatDecimalText("180", "en", 4)).toBe("180");
    expect(formatDecimalText("1.234,5", "en", 2)).toBe("1,234.5");
  });
});

describe("formatCurrencyText", () => {
  test("mantiene la precisione del motore con il simbolo della valuta", () => {
    expect(formatCurrencyText("82,7333", "EUR", "it", 4)).toBe("82,7333 €");
    expect(formatCurrencyText("82,7333", "EUR", "en", 4)).toBe("€82.7333");
    expect(formatCurrencyText("93,45", "EUR", "it", 4)).toBe("93,45 €");
    expect(formatCurrencyText("93,45", "USD", "en", 4)).toBe("$93.45");
  });

  test("lascia intatto un valore non numerico", () => {
    expect(formatCurrencyText("—", "EUR", "it", 4)).toBe("—");
  });
});

describe("date", () => {
  test("formatta gg/mm/aaaa e mm/gg/aaaa", () => {
    expect(formatDate("2026-12-03", "it")).toBe("03/12/2026");
    expect(formatDate("2026-12-03", "en")).toBe("12/03/2026");
    expect(formatDate("03/12/2026", "it")).toBe("03/12/2026");
    expect(formatDate("03/12/2026", "en")).toBe("12/03/2026");
  });

  test("formatta mesi e anni per lingua", () => {
    expect(formatMonthYear("2026-12-01", "it")).toBe("Dicembre 2026");
    expect(formatMonthYear("2026-12-01", "en")).toBe("December 2026");
    expect(formatMonthShort("2025-12-01", "it")).toBe("Dic 2025");
    expect(formatMonthShort("2025-12-01", "en")).toBe("Dec 2025");
  });

  test("lascia intatte le date non riconosciute", () => {
    expect(formatDate("non-una-data", "it")).toBe("non-una-data");
    expect(formatMonthYear("2026-13-01", "en")).toBe("2026-13-01");
    expect(formatDate("32/12/2026", "it")).toBe("32/12/2026");
  });
});