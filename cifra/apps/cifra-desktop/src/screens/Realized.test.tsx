import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";

import type { RealizedDto } from "../bindings.specta";
import { setLocale } from "../lib/i18n";
import { RealizedPreview } from "./Realized";

beforeEach(() => {
  setLocale("it");
});

const money = (minor: number, text: string) => ({ minor, currency: "EUR", text });

const RULE = {
  year: 2025,
  status: "unverified",
  source: "rules/IT/2025.toml (seed non verificato)",
  verified_on: null,
  verified_by: null,
  notes: "Aliquote seed: da confermare prima di versare.",
  capital_gains_rate: "0.26",
  stamp_duty_rate: "0.002",
  ivafe_rate: "0.002",
};

const UNVERIFIED: RealizedDto = {
  year: 2025,
  as_of: "31/12/2025",
  base: "EUR",
  realizations: [
    {
      date: "01/08/2025",
      name: "Azione europea",
      quantity: "10",
      proceeds: money(60000, "600,00 €"),
      cost: money(50000, "500,00 €"),
      gain: money(10000, "100,00 €"),
    },
  ],
  realized_gains: money(10000, "100,00 €"),
  realized_losses: money(0, "0,00 €"),
  net_realized: money(10000, "100,00 €"),
  latent_gains: money(45000, "450,00 €"),
  latent_losses: money(12000, "120,00 €"),
  net_latent: money(33000, "330,00 €"),
  prior_losses: [],
  remaining_losses: [],
  compensable_loss: null,
  taxable_gain: null,
  tax_debit: null,
  tax_credit: null,
  carry_years: null,
  rule_info: RULE,
  rule: "Righe dal motore; debito e credito solo con regola verificata.",
  missing: ["Regola fiscale 2025 non verificata: nessun debito o credito calcolato."],
  empty: false,
};

test("il registro mostra il banner di supporto e la fonte della regola", () => {
  const page = renderToStaticMarkup(<RealizedPreview data={UNVERIFIED} />);
  expect(page).toContain("Stima di supporto");
  expect(page).toContain("verificare col commercialista");
  expect(page).toContain('data-realized-rule-source="rules/IT/2025.toml (seed non verificato)"');
  expect(page).toContain('data-realized-rule-status="unverified"');
  expect(page).toContain("Non verificata");
});

test("la riga di scarico porta incasso, costo e risultato dal motore", () => {
  const page = renderToStaticMarkup(<RealizedPreview data={UNVERIFIED} />);
  expect(page).toContain('data-realized-row-date="01/08/2025"');
  expect(page).toContain('data-realized-row-gain="10000"');
  expect(page).toContain("01/08/2025");
  expect(page).toContain("Azione europea");
  expect(page).toContain("600,00 €");
  expect(page).toContain("500,00 €");
  expect(page).toContain('data-realized-hero="10000"');
  expect(page).toContain('data-realized-latent="33000"');
});

test("senza regola verificata non si inventano debito e credito", () => {
  const page = renderToStaticMarkup(<RealizedPreview data={UNVERIFIED} />);
  expect(page).toContain('data-realized-tax="tax_debit" data-realized-tax-amount=""');
  expect(page).toContain('data-realized-tax="tax_credit" data-realized-tax-amount=""');
  expect(page).toContain("Non stimata");
  expect(page).toContain("Regola fiscale 2025 non verificata");
  expect(page).toContain('data-realized-carry="prior" data-realized-carry-count="0"');
});

test("con regola verificata debito, credito e riporto arrivano dal motore", () => {
  const verified: RealizedDto = {
    ...UNVERIFIED,
    compensable_loss: money(12000, "120,00 €"),
    taxable_gain: money(88000, "880,00 €"),
    tax_debit: money(22880, "228,80 €"),
    tax_credit: money(3120, "31,20 €"),
    carry_years: 4,
    prior_losses: [
      { year: 2022, amount: money(12000, "120,00 €"), expiry_year: 2026, expiring: true },
    ],
    remaining_losses: [
      { year: 2022, amount: money(0, "0,00 €"), expiry_year: 2026, expiring: false },
    ],
    rule_info: {
      ...RULE,
      status: "verified",
      source: "rules/IT/2025.toml",
      verified_on: "2025-03-02",
      verified_by: "commercialista",
      notes: null,
    },
    missing: [],
  };
  const page = renderToStaticMarkup(<RealizedPreview data={verified} />);
  expect(page).toContain('data-realized-debit="22880"');
  expect(page).toContain('data-realized-credit="3120"');
  expect(page).toContain("228,80 €");
  expect(page).toContain("31,20 €");
  expect(page).toContain("26 %");
  expect(page).toContain('data-realized-carry="prior" data-realized-carry-count="1"');
  expect(page).toContain("In scadenza");
  expect(page).toContain("02/03/2025");
});

test("un anno senza scarichi dichiara il registro vuoto", () => {
  const empty: RealizedDto = {
    ...UNVERIFIED,
    realizations: [],
    realized_gains: money(0, "0,00 €"),
    realized_losses: money(0, "0,00 €"),
    net_realized: money(0, "0,00 €"),
    empty: true,
    missing: [],
  };
  const page = renderToStaticMarkup(<RealizedPreview data={empty} />);
  expect(page).toContain('data-realized-empty="1"');
  expect(page).toContain("Nessuno scarico in questo anno");
  expect(page).toContain("Il motore non segnala dati mancanti.");
});
