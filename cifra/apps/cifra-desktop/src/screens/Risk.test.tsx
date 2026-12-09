import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import type { RiskDto } from "../bindings.specta";
import { setLocale } from "../lib/i18n";
import { RiskPreview } from "./Risk";

beforeEach(() => {
  setLocale("it");
});

const money = (minor: number, text: string) => ({ minor, currency: "EUR", text });

const REPORT: RiskDto = {
  as_of: "30/11/2026",
  base: "EUR",
  value: money(2667600, "26.676,00 €"),
  metrics: {
    window_months: 36,
    samples: 23,
    mean_month: "0.0084",
    annual_mean: "0.1054",
    volatility: "0.1421",
    sharpe: "0.7418",
    max_drawdown: "-0.1187",
    var95: "-0.0321",
    cvar95: "-0.0458",
    worst_month: "-0.0642",
    worst_quarter: "-0.0928",
  },
  stress: {
    worst_month_loss: money(-171300, "-1.713,00 €"),
    worst_quarter_loss: money(-247600, "-2.476,00 €"),
  },
  series: [],
  concentration: [
    {
      dimension: "issuer",
      label: "Per emittente",
      top: [{ label: "iShares", value: money(1682100, "16.821,00 €"), weight: "0.6306" }],
      hhi: "0.5341",
      effective: "1.8723",
      warning: true,
    },
    {
      dimension: "sector",
      label: "Per settore",
      top: [{ label: "Tecnologia", value: money(420525, "4.205,25 €"), weight: "0.1576" }],
      hhi: "0.1815",
      effective: "5.5096",
      warning: false,
    },
    {
      dimension: "currency",
      label: "Per valuta",
      top: [{ label: "EUR", value: money(2667600, "26.676,00 €"), weight: "1" }],
      hhi: "1",
      effective: "1",
      warning: true,
    },
  ],
  coverage: [
    {
      kind: "disability",
      label: "Invalidità",
      need: money(7200000, "72.000,00 €"),
      coverage: money(0, "0,00 €"),
      gap: money(7200000, "72.000,00 €"),
      status: "scoperto",
      active_policies: 0,
      premium: money(0, "0,00 €"),
    },
    {
      kind: "life",
      label: "Vita",
      need: money(19500000, "195.000,00 €"),
      coverage: money(15000000, "150.000,00 €"),
      gap: money(4500000, "45.000,00 €"),
      status: "parziale",
      active_policies: 1,
      premium: money(36000, "360,00 €"),
    },
    {
      kind: "liability",
      label: "Responsabilità civile",
      need: money(100000000, "1.000.000,00 €"),
      coverage: money(0, "0,00 €"),
      gap: money(100000000, "1.000.000,00 €"),
      status: "scoperto",
      active_policies: 0,
      premium: money(0, "0,00 €"),
    },
  ],
  policies: [
    {
      id: "polizza-vita-demo",
      kind: "life",
      kind_label: "Vita",
      insurer: "Prova Vita",
      capital: money(15000000, "150.000,00 €"),
      premium: money(36000, "360,00 €"),
      starts_on: "01/01/2026",
      expires_on: null,
      active: true,
      note: "temporanea caso morte",
    },
  ],
  total_premium: money(36000, "360,00 €"),
  gaps: 2,
  missing: [],
  empty: false,
  rule: "Rendimenti mensili TWR del perimetro titoli.",
  coverage_rule: "Invalidità = 5 anni di spese essenziali.",
};

test("il rischio formatta le frazioni del motore senza moltiplicarle di nuovo", () => {
  const page = renderToStaticMarkup(<RiskPreview data={REPORT} />);
  expect(page).toContain('data-risk-volatility="0.1421"');
  expect(page).toContain("14,2 %");
  expect(page).toContain('data-risk-weight="0.6306"');
  expect(page).toContain("63,1 %");
  expect(page).toContain('data-risk-sharpe="0.7418"');
  expect(page).toContain("0,74");
  expect(page).not.toContain("14.210");
});

test("la copertura distingue scoperto e parziale e mostra la lacuna", () => {
  const page = renderToStaticMarkup(<RiskPreview data={REPORT} />);
  expect(page).toContain('data-risk-status="scoperto"');
  expect(page).toContain('data-risk-gap-minor="7200000"');
  expect(page).toContain('data-risk-status="parziale"');
  expect(page).toContain("Scoperto");
  expect(page).toContain("Parziale");
  expect(page).toContain("Prova Vita");
  expect(page).toContain("Premi annui in archivio");
});

test("la concentrazione oltre soglia è dichiarata, non nascosta", () => {
  const page = renderToStaticMarkup(<RiskPreview data={REPORT} />);
  expect(page).toContain('data-risk-warning="1"');
  expect(page).toContain("Oltre un quarto del portafoglio in un solo nome");
  expect(page).toContain("Numero effettivo");
});

test("senza campioni e senza polizze il rischio dichiara cosa manca", () => {
  const empty: RiskDto = {
    ...REPORT,
    value: money(0, "0,00 €"),
    metrics: {
      window_months: 36,
      samples: 0,
      mean_month: null,
      annual_mean: null,
      volatility: null,
      sharpe: null,
      max_drawdown: null,
      var95: null,
      cvar95: null,
      worst_month: null,
      worst_quarter: null,
    },
    policies: [],
    coverage: REPORT.coverage.map((need) => ({
      ...need,
      coverage: money(0, "0,00 €"),
      gap: need.need,
      status: "scoperto",
      active_policies: 0,
      premium: money(0, "0,00 €"),
    })),
    total_premium: money(0, "0,00 €"),
    gaps: 3,
    missing: ["Meno di 6 mesi di rendimenti mensili: misure non calcolabili."],
    empty: true,
  };
  const page = renderToStaticMarkup(<RiskPreview data={empty} />);
  expect(page).toContain('data-risk-samples-warning="1"');
  expect(page).toContain("Meno di 6 mesi di rendimenti");
  expect(page).toContain("Nessuna polizza registrata");
  expect(page).toContain("Dati mancanti");
  expect(page).toContain('data-risk-gaps="3"');
});
