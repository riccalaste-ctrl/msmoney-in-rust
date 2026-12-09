import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import type { PropertyPortfolioDto } from "../bindings.specta";
import { demo } from "../lib/demo";
import { setLocale } from "../lib/i18n";
import { PropertyAnalysisPanel } from "./PropertyAnalysisPanel";

beforeEach(() => {
  setLocale("it");
});

const result: PropertyPortfolioDto = {
  as_of: "05/12/2026",
  projection_years: 10,
  annual_revaluation: "2,0%",
  inflation: "2,0%",
  property_count: 1,
  valued_count: 1,
  rent_count: 0,
  renovation_count: 0,
  properties: [
    {
      label: "Casa di proprietà",
      value_source: "manuale",
      valued_on: "30/11/2026",
      mortgage_source: "Mutuo casa",
      current_value: { minor: 28_500_000, currency: "EUR", text: "285.000,00 €" },
      purchase_price: null,
      projected_value: { minor: 34_741_341, currency: "EUR", text: "347.413,41 €" },
      real_projected_value: { minor: 23_379_927, currency: "EUR", text: "233.799,27 €" },
      projected_value_with_renovation: null,
      renovation_net_benefit: null,
      cumulative_revaluation: "21,9%",
      equity: { minor: 11_884_776, currency: "EUR", text: "118.847,76 €" },
      projected_equity: { minor: 18_126_117, currency: "EUR", text: "181.261,17 €" },
      mortgage_balance: { minor: 16_615_224, currency: "EUR", text: "166.152,24 €" },
      annual_rent: null,
      annual_expenses: null,
      net_operating_income: null,
      gross_yield: null,
      net_yield: null,
      ltv: "58,3%",
      value_gain: null,
      revaluation_cagr: null,
      share_of_net_worth: "149,3%",
      share_of_liquid_assets: "1.155,6%",
      age_years: null,
      renovation: {
        cost: null,
        expected_uplift: null,
        value_after: null,
        value_created: null,
        roi: null,
        annual_rent_uplift: null,
        payback_years: null,
        reasons: [
          "Costo di ristrutturazione assente o nullo.",
          "Rivalutazione attesa assente.",
          "Aumento annuo del canone assente: anni di rientro non calcolabili.",
        ],
      },
      missing: [
        "Prezzo di acquisto assente: plusvalenza e rivalutazione storica non calcolabili.",
        "Data di acquisto assente: rivalutazione storica non calcolabile.",
        "Canone annuo assente: rendimento da locazione non calcolabile.",
        "Anno di costruzione assente: età dell'immobile non calcolabile.",
      ],
      notes: [],
    },
  ],
  total_current_value: { minor: 28_500_000, currency: "EUR", text: "285.000,00 €" },
  total_projected_value: { minor: 34_741_341, currency: "EUR", text: "347.413,41 €" },
  total_real_projected_value: { minor: 23_379_927, currency: "EUR", text: "233.799,27 €" },
  total_projected_value_with_renovation: null,
  total_renovation_net_benefit: null,
  total_equity: { minor: 11_884_776, currency: "EUR", text: "118.847,76 €" },
  total_projected_equity: { minor: 18_126_117, currency: "EUR", text: "181.261,17 €" },
  cumulative_revaluation: "21,9%",
  total_mortgage: { minor: 16_615_224, currency: "EUR", text: "166.152,24 €" },
  total_annual_rent: null,
  total_annual_expenses: null,
  total_noi: null,
  total_gross_yield: null,
  total_net_yield: null,
  share_of_net_worth: "149,3%",
  share_of_liquid_assets: "1.155,6%",
  total_renovation_cost: null,
  total_renovation_value_created: null,
  warnings: [
    "1 immobili su 1 senza canone: rendimento da locazione non calcolabile.",
    "1 immobili su 1 senza uno scenario di ristrutturazione completo.",
  ],
  assumptions: [
    "I valori correnti sono le valutazioni datate del workspace: nessuna stima di mercato viene inventata.",
  ],
};

test("il pannello immobiliare mostra valori, equity, incidenza e non calcolabili", () => {
  const page = renderToStaticMarkup(
    <PropertyAnalysisPanel bundle={demo} privacy={false} initialResult={result} />,
  );
  for (const text of [
    "Analisi immobiliare",
    "Casa di proprietà",
    "285.000,00",
    "347.413,41",
    "233.799,27",
    "118.847,76",
    "181.261,17",
    "21,9%",
    "149,3%",
    "1.155,6%",
    "58,3%",
    "Canone annuo assente",
    "Costo di ristrutturazione assente",
    "Scenario ristrutturazione",
    "Assunzioni e fonti",
  ]) {
    expect(page).toContain(text);
  }
});

test("il pannello immobiliare mostra il caricamento senza risultato", () => {
  const page = renderToStaticMarkup(<PropertyAnalysisPanel bundle={demo} privacy={false} />);
  expect(page).toContain("Analisi in corso…");
});

test("il pannello immobiliare dichiara l'assenza di immobili", () => {
  const withoutProperties = {
    ...demo,
    wealth: {
      ...demo.wealth,
      assets: demo.wealth.assets.filter((asset) => asset.kind !== "property"),
    },
  };
  const page = renderToStaticMarkup(
    <PropertyAnalysisPanel bundle={withoutProperties} privacy={false} />,
  );
  expect(page).toContain("Nessun immobile presente");
  expect(page).toContain("Aggiungi una voce patrimoniale");
});

test("il pannello immobiliare maschera gli importi in privacy", () => {
  const page = renderToStaticMarkup(
    <PropertyAnalysisPanel bundle={demo} privacy initialResult={result} />,
  );
  expect(page).toContain("•••••");
  expect(page).not.toContain("285.000,00");
});
