import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";

import type { AnnualTaxDto } from "../bindings.specta";
import { setLocale } from "../lib/i18n";
import { AnnualTaxPreview } from "./AnnualTax";

beforeEach(() => {
  setLocale("it");
});

const money = (minor: number, text: string) => ({ minor, currency: "EUR", text });

const UNVERIFIED: AnnualTaxDto = {
  year: 2026,
  as_of: "30/11/2026",
  base: "EUR",
  realized_gains: money(184520, "1.845,20 €"),
  realized_losses: money(32000, "320,00 €"),
  net_realized: money(152520, "1.525,20 €"),
  income: money(12750, "127,50 €"),
  financial_assets: money(2667600, "26.676,00 €"),
  foreign_financial_assets: money(0, "0,00 €"),
  capital_gains_tax: null,
  stamp_duty: null,
  ivafe: null,
  total_tax: null,
  rule_info: {
    year: 2026,
    status: "unverified",
    source: "rules/IT/2026.toml (seed non verificato)",
    verified_on: null,
    verified_by: null,
    notes: "Aliquote seed: da confermare prima di versare.",
    capital_gains_rate: "0.26",
    stamp_duty_rate: "0.002",
    ivafe_rate: "0.002",
  },
  rule: "Basi dal motore; imposte solo con regola verificata.",
  missing: ["Regola fiscale 2026 non verificata: nessuna imposta calcolata."],
  empty: false,
};

test("il quadro mostra il banner di supporto e la fonte della regola", () => {
  const page = renderToStaticMarkup(<AnnualTaxPreview data={UNVERIFIED} />);
  expect(page).toContain("Stima di supporto");
  expect(page).toContain("verificare col commercialista");
  expect(page).toContain('data-tax-rule-source="rules/IT/2026.toml (seed non verificato)"');
  expect(page).toContain('data-tax-rule-status="unverified"');
  expect(page).toContain("Non verificata");
});

test("con regola non verificata le basi restano e le imposte non sono stimate", () => {
  const page = renderToStaticMarkup(<AnnualTaxPreview data={UNVERIFIED} />);
  expect(page).toContain('data-tax-base="net_realized"');
  expect(page).toContain('data-tax-base-amount="152520"');
  expect(page).toContain('data-tax-line="total" data-tax-amount=""');
  expect(page).toContain("Non disponibile");
  expect(page).toContain("Non stimata");
  expect(page).toContain("Regola fiscale 2026 non verificata");
});

test("con regola verificata il totale arriva dal motore e le aliquote sono percentuali", () => {
  const verified: AnnualTaxDto = {
    ...UNVERIFIED,
    capital_gains_tax: money(39655, "396,55 €"),
    stamp_duty: money(5335, "53,35 €"),
    ivafe: money(0, "0,00 €"),
    total_tax: money(44990, "449,90 €"),
    rule_info: {
      ...UNVERIFIED.rule_info,
      status: "verified",
      source: "rules/IT/2026.toml",
      verified_on: "2026-03-02",
      verified_by: "commercialista",
      notes: null,
    },
    missing: [],
  };
  const page = renderToStaticMarkup(<AnnualTaxPreview data={verified} />);
  expect(page).toContain('data-annual-tax-total="44990"');
  expect(page).toContain("449,90 €");
  expect(page).toContain("26 %");
  expect(page).not.toContain("2.600 %");
  expect(page).toContain('data-tax-rule-status="verified"');
  expect(page).toContain("02/03/2026");
});

test("senza posizioni il quadro dichiara il vuoto", () => {
  const empty: AnnualTaxDto = {
    ...UNVERIFIED,
    realized_gains: money(0, "0,00 €"),
    realized_losses: money(0, "0,00 €"),
    net_realized: money(0, "0,00 €"),
    income: money(0, "0,00 €"),
    financial_assets: money(0, "0,00 €"),
    foreign_financial_assets: money(0, "0,00 €"),
    empty: true,
    missing: [],
  };
  const page = renderToStaticMarkup(<AnnualTaxPreview data={empty} />);
  expect(page).toContain('data-annual-tax-empty="1"');
  expect(page).toContain("Nessuna posizione finanziaria nel periodo");
  expect(page).toContain("Nessuna voce risulta mancante");
});
