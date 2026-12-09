import { beforeEach, describe, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import type { DemoBundle, FireMonteCarloDto, MoneyDto } from "../bindings.specta";
import { demo } from "../lib/demo";
import { setLocale } from "../lib/i18n";
import { FireMonteCarloPanel } from "./FireMonteCarloPanel";

function money(minor: number): MoneyDto {
  return { currency: "EUR", minor, text: "" };
}

function result(): FireMonteCarloDto {
  return {
    current_age: 40,
    independence_age: 60,
    final_age: 90,
    fire_number: money(60_000_000),
    withdrawal_rate_percent: "4,0%",
    success_probability: "72,0%",
    success_rate_ci95_low: "69,0%",
    success_rate_ci95_high: "75,0%",
    fire_reached_probability: "88,0%",
    p10_final_nominal: money(0),
    p50_final_nominal: money(180_000_000),
    p90_final_nominal: money(650_000_000),
    p10_final: money(0),
    p50_final: money(120_000_000),
    p90_final: money(450_000_000),
    p10_at_independence_nominal: money(350_000_000),
    p50_at_independence_nominal: money(900_000_000),
    p90_at_independence_nominal: money(1_800_000_000),
    p10_at_independence: money(250_000_000),
    p50_at_independence: money(700_000_000),
    p90_at_independence: money(1_500_000_000),
    fire_number_nominal_at_independence: money(89_000_000),
    implied_withdrawal_rate_percent: "3,4%",
    sustainable_monthly_withdrawal: money(2_333_333),
    required_capital_at_independence: money(60_000_000),
    funding_gap: money(-10_000_000),
    median_years_to_fire: 18,
    median_fire_age: 58,
    years_to_independence: 20,
    median_depletion_age: null,
    paths: [
      {
        age: 40,
        median: money(19_086_153),
        p10: money(19_086_153),
        p90: money(19_086_153),
        survival: "100,0%",
      },
      {
        age: 90,
        median: money(120_000_000),
        p10: money(0),
        p90: money(450_000_000),
        survival: "72,0%",
      },
    ],
    scenarios: 5000,
    seed: 42,
    heatmap: {
      step_percent: 10,
      scenarios: 5000,
      seed: 42,
      cells: [
        {
          equity_percent: 70,
          bond_percent: 30,
          success_probability: "72,0%",
          success_probability_value: 0.72,
          fire_reached_probability: "88,0%",
          p50_final: money(120_000_000),
          p50_at_independence: money(700_000_000),
          median_years_to_fire: 18,
        },
      ],
    },
    assumptions: {
      model:
        "Monte Carlo parametrico: rendimenti annuali normali indipendenti per azioni e obbligazioni, con i parametri scelti dall'utente",
      inflation_percent: "2",
      expected_equity_return_percent: "7",
      equity_volatility_percent: "15",
      expected_bond_return_percent: "3",
      bond_volatility_percent: "5",
      withdrawal_rate_percent: "4",
      initial: money(19_086_153),
      annual_contribution: money(493_968),
      annual_expenses: money(2_396_025),
      pension_monthly: money(0),
      pension_age: 67,
      buffer_years: 1,
      equity_share_percent: "70",
      cost_basis_percent: "80",
      capital_gain_tax_percent: "26",
      annual_wealth_tax_percent: "0,2",
      withdrawal_fee_percent: "0,2",
      pension_tax_percent: "0",
      scenarios: 5000,
      seed: 42,
    },
    disclaimer:
      "Simulazione Monte Carlo con assunzioni dichiarate: non è una previsione.",
  };
}

function unavailableBundle(): DemoBundle {
  const clone = JSON.parse(JSON.stringify(demo)) as DemoBundle;
  clone.wealth.net_worth.net = money(0);
  return clone;
}

beforeEach(() => {
  setLocale("en");
});

describe("FIRE Monte Carlo panel", () => {
  test("mostra numero FIRE, probabilità, anni a FIRE, percentili reali e nominali", () => {
    const html = renderToStaticMarkup(
      <FireMonteCarloPanel bundle={demo} privacy={false} initialResult={result()} />,
    );
    expect(html).toContain("FIRE number");
    expect(html).toContain("€600,000.00");
    expect(html).toContain("FIRE success probability");
    expect(html).toContain("72%");
    expect(html).toContain("Median years to FIRE");
    expect(html).toContain("18 years");
    expect(html).toContain("10th percentile");
    expect(html).toContain("90th percentile");
    expect(html).toContain("Real final capital · today&#x27;s euros");
    expect(html).toContain("Nominal final capital · future euros");
    expect(html).toContain("Implied withdrawal rate");
    expect(html).toContain("3,4%");
    expect(html).toContain("Nominal FIRE number at independence");
    expect(html).toContain("Assumptions used");
    expect(html).toContain("Expected equity return %");
    expect(html).toContain("Equity allocation sensitivity");
  });

  test("gli importi sono nascosti dalla privacy ma le percentuali dei parametri restano", () => {
    const html = renderToStaticMarkup(
      <FireMonteCarloPanel bundle={demo} privacy={true} initialResult={result()} />,
    );
    expect(html).toContain("•••••");
    expect(html).not.toContain("€600,000.00");
    expect(html).not.toContain("72%");
    expect(html).toContain("4%");
  });

  test("senza patrimonio reale dichiara cosa manca e non inventa valori", () => {
    const html = renderToStaticMarkup(
      <FireMonteCarloPanel bundle={unavailableBundle()} privacy={false} />,
    );
    expect(html).toContain("Net worth is unavailable in the archive");
    expect(html).toContain("disabled");
  });
});
