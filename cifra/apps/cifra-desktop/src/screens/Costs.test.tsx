import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import type { CostsDto } from "../bindings.specta";
import { setLocale } from "../lib/i18n";
import { CostsPreview } from "./Costs";

beforeEach(() => {
  setLocale("it");
});

const money = (minor: number, text: string) => ({ minor, currency: "EUR", text });

const REPORT: CostsDto = {
  as_of: "30/11/2026",
  base: "EUR",
  total_value: money(2667600, "26.676,00 €"),
  lines: [
    {
      name: "ETF globale azionario",
      value: money(1682100, "16.821,00 €"),
      ter: "0.0020",
      annual_cost: money(3364, "33,64 €"),
      covered: true,
    },
    {
      name: "Obbligazione governativa",
      value: money(985500, "9.855,00 €"),
      ter: null,
      annual_cost: null,
      covered: false,
    },
  ],
  ter_weighted: "0,2%",
  ter_annual_cost: money(3364, "33,64 €"),
  coverage: "63,0%",
  uncovered_value: money(985500, "9.855,00 €"),
  fees_annual: money(0, "0,00 €"),
  fees_period_start: "01/12/2025",
  fees_period_end: "30/11/2026",
  fees_operations: 0,
  stamp_duty_base: money(2667600, "26.676,00 €"),
  stamp_duty: null,
  stamp_duty_rate: null,
  stamp_duty_status: "unverified",
  total_annual_cost: money(3364, "33,64 €"),
  total_is_partial: true,
  annual_cost_rate: "0.0012610586294796821112610586",
  impact: [
    {
      years: 10,
      gross_final: money(4345239, "43.452,39 €"),
      net_final: money(4293334, "42.933,34 €"),
      drag: money(51905, "519,05 €"),
      simple_cumulative_cost: money(33640, "336,40 €"),
    },
    {
      years: 20,
      gross_final: money(7077937, "70.779,37 €"),
      net_final: money(6909850, "69.098,50 €"),
      drag: money(168087, "1.680,87 €"),
      simple_cumulative_cost: money(67280, "672,80 €"),
    },
    {
      years: 30,
      gross_final: money(11529213, "115.292,13 €"),
      net_final: money(11120967, "111.209,67 €"),
      drag: money(408246, "4.082,46 €"),
      simple_cumulative_cost: money(100920, "1.009,20 €"),
    },
  ],
  impact_absent_reason: null,
  missing: [
    "Obbligazione governativa · senza TER.",
    "Bollo non disponibile: regola fiscale non verificata (ADR 0006).",
  ],
  empty: null,
  rule: "Costo TER annuo = valore × TER per gli strumenti con TER.",
};

test("i costi mostrano le quattro cifre d'apertura del motore", () => {
  const page = renderToStaticMarkup(<CostsPreview data={REPORT} />);
  expect(page).toContain('data-costs-ter-minor="3364"');
  expect(page).toContain('data-costs-fees-minor="0"');
  expect(page).toContain('data-costs-stamp-minor=""');
  expect(page).toContain('data-costs-total-minor="3364"');
  expect(page).toContain("33,64 €");
  expect(page).toContain("non disponibile");
  expect(page).toContain("Parziale");
  expect(page).toContain('data-costs-total-partial="1"');
  expect(page).toContain('data-costs-coverage="63,0%"');
  expect(page).toContain("63 %");
});

test("la tavola distingue coperto e scoperto e dichiara il non coperto", () => {
  const page = renderToStaticMarkup(<CostsPreview data={REPORT} />);
  expect(page).toContain('data-costs-line="ETF globale azionario"');
  expect(page).toContain('data-costs-covered="1"');
  expect(page).toContain('data-costs-ter="0.0020"');
  expect(page).toContain("0,2 %");
  expect(page).toContain('data-costs-line="Obbligazione governativa"');
  expect(page).toContain('data-costs-covered="0"');
  expect(page).toContain("Il costo reale è almeno 33,64 €");
  expect(page).toContain("la parte non coperta è ignota");
  expect(page).toContain("01/12/2025 – 30/11/2026");
  expect(page).toContain('data-costs-fees-operations="0"');
  expect(page).toContain('data-costs-stamp-status="unverified"');
  expect(page).toContain("Non verificata");
  expect(page).toContain("Dati mancanti");
  expect(page).toContain("senza TER");
});

test("l'impatto composto mostra lordo, netto, drag e costo semplice", () => {
  const page = renderToStaticMarkup(<CostsPreview data={REPORT} />);
  expect(page).toContain('data-costs-impact="3"');
  expect(page).toContain('data-costs-impact-row="10"');
  expect(page).toContain('data-costs-gross-minor="4345239"');
  expect(page).toContain('data-costs-net-minor="4293334"');
  expect(page).toContain('data-costs-drag-minor="51905"');
  expect(page).toContain('data-costs-simple-minor="33640"');
  expect(page).toContain("43.452,39 €");
  expect(page).toContain("42.933,34 €");
  expect(page).toContain("Scenario simulato, non previsione");
  expect(page).toContain('data-costs-impact-row="30"');
  expect(page).toContain('data-costs-drag-minor="408246"');
});

test("senza rendimento lordo scelto l'impatto resta assente con la spiegazione", () => {
  const noReturn: CostsDto = {
    ...REPORT,
    impact: [],
    impact_absent_reason: "Impatto composto assente: scegli un rendimento lordo ipotetico.",
  };
  const page = renderToStaticMarkup(<CostsPreview data={noReturn} />);
  expect(page).toContain('data-costs-impact="0"');
  expect(page).toContain('data-costs-impact-absent="1"');
  expect(page).toContain("Impatto composto assente: scegli un rendimento lordo ipotetico.");
  expect(page).not.toContain("data-costs-impact-row=");
  expect(page).toContain("33,64 €");
});

test("il portafoglio vuoto dichiara l'assenza di posizioni e dell'impatto", () => {
  const empty: CostsDto = {
    ...REPORT,
    total_value: money(0, "0,00 €"),
    lines: [],
    ter_weighted: null,
    ter_annual_cost: money(0, "0,00 €"),
    coverage: "0,0%",
    uncovered_value: money(0, "0,00 €"),
    stamp_duty_base: money(0, "0,00 €"),
    total_annual_cost: money(0, "0,00 €"),
    annual_cost_rate: null,
    impact: [],
    impact_absent_reason: "Nessuna posizione in portafoglio alla data.",
    missing: ["Bollo non disponibile: regola fiscale non verificata (ADR 0006)."],
    empty: "Nessuna posizione in portafoglio alla data.",
  };
  const page = renderToStaticMarkup(<CostsPreview data={empty} />);
  expect(page).toContain('data-costs-empty="1"');
  expect(page).toContain("Nessuna posizione in portafoglio alla data.");
  expect(page).toContain('data-costs-lines="0"');
  expect(page).toContain('data-costs-impact="0"');
  expect(page).not.toContain('data-costs-line="');
});

test("la Privacy Mode oscura gli importi anche nello stato della vista", () => {
  const page = renderToStaticMarkup(<CostsPreview data={REPORT} privacy />);
  expect(page).toContain("•••••");
  expect(page).not.toContain("33,64 €");
  expect(page).not.toContain("26.676,00 €");
  expect(page).not.toContain("43.452,39 €");
  expect(page).toContain('data-costs-ter-minor="3364"');
  expect(page).toContain("63 %");
});
