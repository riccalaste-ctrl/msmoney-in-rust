import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";

import type { DebtsDto } from "../bindings.specta";
import { setLocale } from "../lib/i18n";
import { DebtsView } from "./Debts";

beforeEach(() => {
  setLocale("it");
});

function money(minor: number, text: string) {
  return { minor, currency: "EUR", text };
}

const POPULATED: DebtsDto = {
  as_of: "2026-11-30",
  debts: [
    {
      id: "loan-mutuo",
      name: "Mutuo casa",
      kind_label: "mutuo",
      principal: money(18000000, "180.000,00 €"),
      rate: "3,2%",
      months: 240,
      payment: money(102220, "1.022,20 €"),
      total_interest: money(6532800, "65.328,00 €"),
      paid_installments: 24,
      remaining_installments: 216,
      outstanding: money(16534900, "165.349,00 €"),
      interest_paid: money(1147000, "11.470,00 €"),
      interest_remaining: money(5385800, "53.858,00 €"),
      next_due: "2026-12-01",
      next_payment: money(102220, "1.022,20 €"),
      closed: false,
    },
    {
      id: "loan-auto",
      name: "Finanziamento auto",
      kind_label: "finanziamento",
      principal: money(1200000, "12.000,00 €"),
      rate: "0,0%",
      months: 12,
      payment: money(100000, "1.000,00 €"),
      total_interest: money(0, "0,00 €"),
      paid_installments: 12,
      remaining_installments: 0,
      outstanding: money(0, "0,00 €"),
      interest_paid: money(0, "0,00 €"),
      interest_remaining: money(0, "0,00 €"),
      next_due: null,
      next_payment: null,
      closed: true,
    },
  ],
  total_outstanding: money(16534900, "165.349,00 €"),
  total_monthly: money(102220, "1.022,20 €"),
  total_interest_remaining: money(5385800, "53.858,00 €"),
  open_count: 1,
  closed_count: 1,
  selected: {
    loan_id: "loan-mutuo",
    schedule: [
      {
        index: 1,
        due_on: "2024-12-01",
        payment: money(102220, "1.022,20 €"),
        interest: money(48000, "480,00 €"),
        principal: money(54220, "542,20 €"),
        balance: money(17945780, "179.457,80 €"),
        paid: true,
      },
    ],
    truncated: true,
    total_installments: 240,
    early: null,
    reset: null,
  },
  empty: false,
  rule: "residuo = capitale meno la quota capitale delle rate scadute",
  missing: ["Il confronto tra estinguere il debito e investire resta nel simulatore PIA-7."],
};

test("PAT-6: la scheda mostra i totali e i debiti del motore", () => {
  const page = renderToStaticMarkup(<DebtsView data={POPULATED} />);
  expect(page).toContain("Debiti e prestiti");
  expect(page).toContain("Quanto devo e quanto mi costa?");
  expect(page).toContain("165.349,00 €");
  expect(page).toContain("1.022,20 €");
  expect(page).toContain('data-debts-total="16534900"');
  expect(page).toContain('data-debts-open="1"');
  expect(page).toContain('data-debt-row="loan-mutuo"');
  expect(page).toContain('data-debt-outstanding="16534900"');
  expect(page).toContain('data-debt-paid="24"');
  expect(page).toContain("24/240");
  expect(page).toContain("Estinto");
  expect(page).toContain("In corso");
  expect(page).toContain("Piano di ammortamento");
  expect(page).toContain("Estinzione e tasso");
  expect(page).toContain("PIA-7");
});

test("PAT-6: un solo titolo, nessun titolo della shell duplicato", () => {
  const page = renderToStaticMarkup(<DebtsView data={POPULATED} />);
  expect(page.match(/<h1/g)?.length ?? 0).toBe(1);
});

test("PAT-6: senza debiti la pagina dichiara il vuoto e non inventa righe", () => {
  const page = renderToStaticMarkup(
    <DebtsView
      data={{
        ...POPULATED,
        debts: [],
        selected: null,
        empty: true,
        open_count: 0,
        closed_count: 0,
        total_outstanding: money(0, "0,00 €"),
        total_monthly: money(0, "0,00 €"),
        total_interest_remaining: money(0, "0,00 €"),
      }}
    />,
  );
  expect(page).toContain('data-debts-empty="1"');
  expect(page).toContain("Nessun debito in archivio");
  expect(page).not.toContain("data-debt-row");
  expect(page).toContain('data-debts-schedule="0"');
});

test("PAT-6: la privacy copre gli importi dei debiti", () => {
  const page = renderToStaticMarkup(<DebtsView data={POPULATED} privacy />);
  expect(page).toContain("•••••");
  expect(page).not.toContain("165.349,00 €");
});
