import { beforeEach, describe, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import type { InvoiceDto } from "../bindings.specta";
import { setLocale } from "../lib/i18n";
import { InvoiceTable } from "./InvoiceTable";

function money(minor: number) {
  return { minor, currency: "EUR", text: "" };
}

function invoice(overrides: Partial<InvoiceDto>): InvoiceDto {
  return {
    id: overrides.id ?? "invoice",
    number: overrides.number ?? "2026-0001",
    customer: overrides.customer ?? "Rossi Costruzioni",
    description: overrides.description ?? "Consulenza",
    issued_on: "2026-11-01",
    due_on: "2026-11-30",
    amount: money(72000),
    paid_on: null,
    status: "open",
    overdue: false,
    days_overdue: 0,
    ...overrides,
  };
}

const invoices: InvoiceDto[] = [
  invoice({ id: "open", number: "2026-0001" }),
  invoice({
    id: "late",
    number: "2026-0002",
    amount: money(185000),
    due_on: "2026-11-25",
    status: "overdue",
    overdue: true,
    days_overdue: 5,
  }),
  invoice({
    id: "paid",
    number: "2026-0003",
    amount: money(50000),
    paid_on: "2026-11-28",
    status: "paid",
  }),
];

function table(privacy = false) {
  return renderToStaticMarkup(
    <InvoiceTable invoices={invoices} privacy={privacy} onPay={() => {}} />,
  );
}

beforeEach(() => {
  setLocale("en");
});

describe("partite di fatturazione", () => {
  test("stati e giorni di ritardo sono localizzati", () => {
    const html = table();
    expect(html).toContain("Open");
    expect(html).toContain("Overdue");
    expect(html).toContain("Paid");
    expect(html).toContain("5 days late");
  });

  test("l'incasso è proposto solo per le partite aperte", () => {
    const html = table();
    expect(html.match(/Record payment/g)?.length ?? 0).toBe(2);
  });

  test("la privacy nasconde gli importi", () => {
    const html = table(true);
    expect(html).toContain("•••••");
    expect(html).not.toContain("€720.00");
    expect(html).not.toContain("€1,850.00");
  });

  test("la tabella ha una didascalia e le colonne sono intestate", () => {
    const html = table();
    expect(html).toContain("<caption");
    expect(html).toContain('scope="col"');
    expect(html).toContain('role="region"');
    expect(html).toContain('tabindex="0"');
    expect(html).toContain('aria-label="Invoices"');
  });
});
