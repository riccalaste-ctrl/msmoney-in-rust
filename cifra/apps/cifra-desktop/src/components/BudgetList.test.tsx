import { beforeEach, describe, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import type { BudgetLineDto } from "../bindings/BudgetLineDto";
import { setLocale } from "../lib/i18n";
import { BudgetList } from "./BudgetList";

function money(minor: number) {
  return { minor, currency: "EUR", text: "" };
}

function line(overrides: Partial<BudgetLineDto>): BudgetLineDto {
  return {
    category_id: overrides.category_id ?? "cat",
    name: overrides.name ?? "Spesa",
    budget: money(50000),
    carry: money(0),
    available: money(50000),
    spent: money(20000),
    remaining: money(30000),
    usage: "40,0%",
    months: 1,
    carry_over: false,
    over: false,
    ...overrides,
  };
}

const budgets: BudgetLineDto[] = [
  line({ category_id: "spesa", name: "Spesa" }),
  line({
    category_id: "casa",
    name: "Casa",
    budget: money(100000),
    available: money(100000),
    spent: money(120000),
    remaining: money(-20000),
    usage: "120,0%",
    months: 12,
    over: true,
  }),
  line({
    category_id: "auto",
    name: "Auto",
    budget: money(100000),
    available: money(100000),
    spent: money(90000),
    remaining: money(10000),
    usage: "90,0%",
  }),
  line({
    category_id: "vacanze",
    name: "Vacanze",
    budget: money(40000),
    carry: money(10000),
    available: money(50000),
    spent: money(10000),
    remaining: money(40000),
    usage: "20,0%",
    carry_over: true,
  }),
];

function list(privacy = false) {
  return renderToStaticMarkup(<BudgetList budgets={budgets} privacy={privacy} />);
}

beforeEach(() => {
  setLocale("en");
});

describe("budget in inglese", () => {
  test("periodo, disponibilità e percentuale sono localizzati", () => {
    const html = list();
    expect(html).toContain("Monthly");
    expect(html).toContain("Yearly");
    expect(html).toContain("Available");
    expect(html).toContain(">40%<");
    expect(html).toContain("€300.00 left");
  });

  test("lo sforamento e il riporto sono dichiarati", () => {
    const html = list();
    expect(html).toContain("Over by €200.00");
    expect(html).toContain("Near the limit: €100.00 left");
    expect(html).toContain("Carry-over");
    expect(html).toContain("+€100.00");
  });

  test("la privacy maschera importi e percentuali", () => {
    const html = list(true);
    expect(html).toContain("•••••");
    expect(html).not.toContain("€200.00");
    expect(html).not.toContain("+€100.00");
    expect(html).not.toContain(">40%<");
    expect(html).not.toContain(">120%<");
  });

  test("ogni barra ha un nome accessibile", () => {
    expect(list()).toContain('aria-label="Budget Spesa"');
  });
});
