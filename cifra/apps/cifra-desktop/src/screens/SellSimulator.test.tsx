import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";

import type { SellSimulatorDto } from "../bindings.specta";
import { setLocale } from "../lib/i18n";
import { SellSimulatorPreview } from "./SellSimulator";

beforeEach(() => {
  setLocale("it");
});

const money = (minor: number, text: string) => ({ minor, currency: "EUR", text });

const RULE = {
  year: 2026,
  status: "unverified",
  source: "rules/IT/2026.toml (seed non verificato)",
  verified_on: null,
  verified_by: null,
  notes: "Aliquote seed: da confermare prima di versare.",
  capital_gains_rate: "0.26",
  stamp_duty_rate: "0.002",
  ivafe_rate: "0.002",
};

const BASE: SellSimulatorDto = {
  year: 2026,
  as_of: "30/11/2026",
  base: "EUR",
  lines: [
    {
      name: "ETF globale",
      account: "Titoli",
      acquired_on: "10/03/2025",
      quantity: "10",
      market_value: money(60000, "600,00 €"),
      cost: money(50000, "500,00 €"),
      gain: money(10000, "100,00 €"),
      priced: true,
    },
    {
      name: "Fondo senza prezzo",
      account: "Titoli",
      acquired_on: "01/04/2025",
      quantity: "2",
      market_value: money(20000, "200,00 €"),
      cost: money(20000, "200,00 €"),
      gain: money(0, "0,00 €"),
      priced: false,
    },
  ],
  lots: 2,
  total_value: money(80000, "800,00 €"),
  total_cost: money(70000, "700,00 €"),
  net_latent: money(10000, "100,00 €"),
  latent_gains: money(10000, "100,00 €"),
  latent_losses: money(0, "0,00 €"),
  prior_losses: [],
  compensable_loss: null,
  taxable_gain: null,
  tax_due: null,
  net_after_tax: null,
  rate: null,
  rule_info: RULE,
  rule: "Lotti aperti con valore, costo e latente dal registro dei lotti.",
  empty: false,
  missing: ["Regola fiscale non verificata: compensazione, imposta e netto non calcolati."],
};

const VERIFIED: SellSimulatorDto = {
  ...BASE,
  prior_losses: [
    { year: 2024, amount: money(3000, "30,00 €"), expiry_year: 2028, expiring: false },
  ],
  compensable_loss: money(3000, "30,00 €"),
  taxable_gain: money(7000, "70,00 €"),
  tax_due: money(1820, "18,20 €"),
  net_after_tax: money(78180, "781,80 €"),
  rate: "0.26",
  rule_info: {
    ...RULE,
    status: "verified",
    verified_on: "2026-01-15",
    verified_by: "fixture",
  },
  missing: [],
};

const EMPTY: SellSimulatorDto = {
  ...BASE,
  lines: [],
  lots: 0,
  total_value: money(0, "0,00 €"),
  total_cost: money(0, "0,00 €"),
  net_latent: money(0, "0,00 €"),
  latent_gains: money(0, "0,00 €"),
  empty: true,
  missing: [],
};

test("la simulazione mostra il netto e l'imposta della regola verificata", () => {
  const page = renderToStaticMarkup(<SellSimulatorPreview data={VERIFIED} />);
  expect(page).toContain("Se vendo oggi");
  expect(page).toContain("Se vendo ora, quanto resta?");
  expect(page).toContain("781,80 €");
  expect(page).toContain("18,20 €");
  expect(page).toContain("70,00 €");
  expect(page).toContain("Scenario simulato, non previsione");
  expect(page).toContain("verificata");
});

test("senza regola verificata imposta e netto non sono stimati", () => {
  const page = renderToStaticMarkup(<SellSimulatorPreview data={BASE} />);
  expect(page).toContain("Non stimato");
  expect(page).not.toContain("18,20 €");
  expect(page).toContain("Regola fiscale non verificata");
});

test("ogni riga porta valore, costo e risultato, con il prezzo mancante dichiarato", () => {
  const page = renderToStaticMarkup(<SellSimulatorPreview data={BASE} />);
  expect(page).toContain("ETF globale");
  expect(page).toContain("600,00 €");
  expect(page).toContain("500,00 €");
  expect(page).toContain("Al costo");
  expect(page).toContain("Alla data");
});

test("senza lotti aperti la pagina dichiara il vuoto invece di inventare righe", () => {
  const page = renderToStaticMarkup(<SellSimulatorPreview data={EMPTY} />);
  expect(page).toContain("Nessun lotto aperto alla data");
  expect(page).not.toContain("ETF globale");
});
