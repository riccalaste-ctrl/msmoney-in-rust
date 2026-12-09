import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import type { PerformanceReportDto } from "../bindings.specta";
import { setLocale } from "../lib/i18n";
import { PerformancePreview } from "./Performance";

beforeEach(() => {
  setLocale("it");
});

const money = (minor: number, text: string) => ({ minor, currency: "EUR", text });

const REPORT: PerformanceReportDto = {
  from: "2026-09-01",
  to: "2026-11-30",
  base: "EUR",
  start_value: money(2400000, "24.000,00 €"),
  end_value: money(2667600, "26.676,00 €"),
  net_flows: money(180000, "1.800,00 €"),
  income: money(8000, "80,00 €"),
  fees: money(400, "4,00 €"),
  twr: "0.0532",
  twr_annualized: "0.2249",
  mwr: "0.0481",
  mwr_period: "0.0121",
  net_return: "0.0465",
  net_return_period: "0.0117",
  inflation: "0.0120",
  real_return: "0.0340",
  cost_impact: "0.0017",
  attribution: {
    starting_value: money(2400000, "24.000,00 €"),
    ending_value: money(2667600, "26.676,00 €"),
    net_flows: money(180000, "1.800,00 €"),
    price_effect: money(80000, "800,00 €"),
    income: money(8000, "80,00 €"),
    fx_effect: money(0, "0,00 €"),
    costs: money(400, "4,00 €"),
    taxes: money(0, "0,00 €"),
    residual: money(0, "0,00 €"),
  },
  benchmark: {
    name: "Indice globale demo",
    benchmark_return: "0.0342",
    difference: "0.0190",
    partial: false,
  },
  periods: [
    {
      start: "2026-11-01",
      end: "2026-11-30",
      twr: "0.0180",
      benchmark_return: "0.0120",
      difference: "0.0060",
    },
  ],
  rule: "Regola del motore.",
  missing: ["Imposte e ritenute non calcolate: l'attribuzione le mostra a zero."],
};

test("la performance formatta le frazioni del motore senza moltiplicarle di nuovo", () => {
  const page = renderToStaticMarkup(<PerformancePreview data={REPORT} />);
  expect(page).toContain('data-performance-twr="0.0532"');
  expect(page).toContain("5,32 %");
  expect(page).toContain("22,49 %");
  expect(page).toContain("3,42 %");
  expect(page).toContain("1,9 %");
  expect(page).toContain("3,4 %");
  expect(page).not.toContain("53,2 %");
});

test("l'attribuzione mostra il residuo a zero e il benchmark scelto", () => {
  const page = renderToStaticMarkup(<PerformancePreview data={REPORT} />);
  expect(page).toContain('data-performance-attribution="residual"');
  expect(page).toContain("Residuo dell&#x27;identità");
  expect(page).toContain("Indice globale demo");
  expect(page).toContain("Imposte e ritenute non calcolate");
});

test("senza indice e senza capitale la pagina dichiara i dati mancanti", () => {
  const empty: PerformanceReportDto = {
    ...REPORT,
    twr: null,
    twr_annualized: null,
    mwr: null,
    mwr_period: null,
    net_return: null,
    real_return: null,
    inflation: null,
    cost_impact: null,
    benchmark: null,
    periods: [],
    missing: [
      "Nessun indice importato: il confronto con il mercato non è calcolato.",
      "Capitale iniziale nullo: TWR e XIRR non calcolabili per il periodo.",
    ],
  };
  const page = renderToStaticMarkup(<PerformancePreview data={empty} />);
  expect(page).toContain("Nessun capitale investito nel periodo");
  expect(page).toContain("Nessun indice importato");
  expect(page).toContain('data-performance-benchmark-missing="1"');
});
