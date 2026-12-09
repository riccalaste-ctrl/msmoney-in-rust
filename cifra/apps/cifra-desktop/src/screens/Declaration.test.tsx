import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";

import type { DeclarationDto } from "../bindings.specta";
import { setLocale } from "../lib/i18n";
import { DeclarationPreview } from "./Declaration";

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

const BASE: DeclarationDto = {
  year: 2026,
  as_of: "30/11/2026",
  base: "EUR",
  rows: [
    { quadro: "RL", label: "Plusvalenze realizzate nell'anno", amount: money(10000, "100,00 €"), note: null },
    { quadro: "RL", label: "Minusvalenze realizzate nell'anno", amount: money(0, "0,00 €"), note: null },
    { quadro: "RL", label: "Saldo realizzato", amount: money(10000, "100,00 €"), note: null },
    {
      quadro: "RL",
      label: "Minusvalenze degli anni precedenti compensate",
      amount: null,
      note: "Serve una regola fiscale verificata.",
    },
    { quadro: "RM", label: "Proventi da capitale incassati", amount: money(0, "0,00 €"), note: null },
    { quadro: "RW", label: "Prodotti finanziari al 31 dicembre", amount: money(60000, "600,00 €"), note: null },
    { quadro: "RW", label: "di cui con domicilio fiscale estero", amount: money(0, "0,00 €"), note: null },
    { quadro: "RW", label: "IVAFE stimata", amount: null, note: null },
    { quadro: "IM", label: "Imposta sulle plusvalenze", amount: null, note: null },
    { quadro: "IM", label: "Imposta di bollo", amount: null, note: null },
    { quadro: "IM", label: "Totale imposte stimate", amount: null, note: null },
  ],
  carry: [{ year: 2024, amount: money(3000, "30,00 €"), expiry_year: 2028 }],
  rule_info: RULE,
  rule: "Prospetto dei numeri dell'anno disposti per quadro.",
  empty: false,
  missing: ["Regola fiscale dell'anno non verificata: imposte e compensazioni non stimate."],
};

const VERIFIED: DeclarationDto = {
  ...BASE,
  rows: BASE.rows.map((row) => {
    if (row.label === "Minusvalenze degli anni precedenti compensate") {
      return { ...row, amount: money(3000, "30,00 €"), note: null };
    }
    if (row.label === "Imposta sulle plusvalenze") return { ...row, amount: money(1820, "18,20 €") };
    if (row.label === "Imposta di bollo") return { ...row, amount: money(120, "1,20 €") };
    if (row.label === "Totale imposte stimate") return { ...row, amount: money(1940, "19,40 €") };
    if (row.label === "IVAFE stimata") return { ...row, amount: money(0, "0,00 €") };
    return row;
  }),
  rule_info: { ...RULE, status: "verified", verified_on: "2026-01-15", verified_by: "fixture" },
  missing: [],
};

const EMPTY: DeclarationDto = {
  ...BASE,
  rows: BASE.rows.map((row) => ({ ...row, amount: null, note: null })),
  carry: [],
  empty: true,
  missing: [],
};

test("il prospetto dispone le righe per quadro con gli importi del motore", () => {
  const page = renderToStaticMarkup(<DeclarationPreview data={BASE} />);
  expect(page).toContain("Supporto dichiarazione");
  expect(page).toContain("Quali numeri mi servono per la dichiarazione?");
  expect(page).toContain("RL — Redditi diversi");
  expect(page).toContain("RW — Attività finanziarie");
  expect(page).toContain("600,00 €");
  expect(page).toContain("2024");
  expect(page).toContain("2028");
});

test("con la regola verificata compaiono imposte e compensazione", () => {
  const page = renderToStaticMarkup(<DeclarationPreview data={VERIFIED} />);
  expect(page).toContain("18,20 €");
  expect(page).toContain("19,40 €");
  expect(page).toContain("30,00 €");
  expect(page).toContain("Verificata");
  expect(page).not.toContain("Non stimato");
});

test("senza regola verificata le imposte non sono stimate e la lacuna è dichiarata", () => {
  const page = renderToStaticMarkup(<DeclarationPreview data={BASE} />);
  expect(page).toContain("Non stimato");
  expect(page).toContain("imposte e compensazioni non stimate");
  expect(page).toContain("Serve una regola fiscale verificata.");
});

test("un anno senza movimento fiscale è dichiarato invece di mostrare zeri", () => {
  const page = renderToStaticMarkup(<DeclarationPreview data={EMPTY} />);
  expect(page).toContain("Nessun movimento fiscale");
  expect(page).toContain("Nessuna minusvalenza riportabile residua.");
});
