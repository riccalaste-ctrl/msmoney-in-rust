import { beforeEach, describe, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import type { MonthlyFlowDto, ReportDto } from "../bindings.specta";
import { setLocale } from "../lib/i18n";
import { Reports } from "./Reports";

function money(minor: number) {
  return { minor, currency: "EUR", text: "" };
}

const report: ReportDto = {
  period_label: "novembre 2026",
  start: "2026-11-01",
  end: "2026-11-30",
  statement: {
    income: [
      { id: "stipendio", name: "Stipendio", kind: "income", essential: false, total: money(300000) },
    ],
    expenses: [
      { id: "casa", name: "Casa", kind: "expense", essential: true, total: money(100000) },
      { id: "spesa", name: "Spesa alimentare", kind: "expense", essential: true, total: money(50000) },
    ],
    total_income: money(300000),
    total_expenses: money(150000),
    net: money(150000),
    savings_rate: "50,0%",
  },
  payees: [
    { name: "Immobiliare Verdi", kind: "expense", total: money(100000), share: "66,7%", count: 1 },
    { name: "Supermercato", kind: "expense", total: money(50000), share: "33,3%", count: 2 },
    { name: "Studio Rossi", kind: "income", total: money(300000), share: "100,0%", count: 1 },
  ],
  accounts: [
    {
      name: "Conto corrente",
      income: money(300000),
      expenses: money(150000),
      net: money(150000),
      count: 4,
    },
  ],
  comparison: {
    label: "ottobre 2026",
    start: "2026-10-01",
    end: "2026-10-31",
    total_income: money(280000),
    total_expenses: money(160000),
    net: money(120000),
    income_delta: money(20000),
    expenses_delta: money(-10000),
    net_delta: money(30000),
    income_change: "7,1%",
    expenses_change: "-6,3%",
    net_change: "25,0%",
    categories: [
      {
        id: "stipendio",
        name: "Stipendio",
        kind: "income",
        current: money(300000),
        previous: money(280000),
        delta: money(20000),
        change: "7,1%",
      },
      {
        id: "casa",
        name: "Casa",
        kind: "expense",
        current: money(100000),
        previous: money(90000),
        delta: money(10000),
        change: "11,1%",
      },
      {
        id: "spesa",
        name: "Spesa alimentare",
        kind: "expense",
        current: money(50000),
        previous: money(70000),
        delta: money(-20000),
        change: "-28,6%",
      },
      {
        id: "salute",
        name: "Salute",
        kind: "expense",
        current: money(0),
        previous: money(10000),
        delta: money(-10000),
        change: null,
      },
    ],
  },
};

const monthlyFlows: MonthlyFlowDto[] = [
  {
    month: "2025-12-01",
    label: "dic 2025",
    income: money(300000),
    expenses: money(150000),
    net: money(150000),
  },
  {
    month: "2026-01-01",
    label: "gen 2026",
    income: money(320000),
    expenses: money(160000),
    net: money(160000),
  },
];

function html(privacy = false) {
  return renderToStaticMarkup(
    <Reports report={report} monthly={monthlyFlows} privacy={privacy} />,
  );
}

beforeEach(() => {
  setLocale("en");
});

describe("rendiconti", () => {
  test("mostra totali, confronto e le tre ripartizioni", () => {
    const page = html();
    expect(page).toContain("€3,000.00");
    expect(page).toContain("€1,500.00");
    expect(page).toContain("7.1%");
    expect(page).toContain("Categories compared");
    expect(page).toContain("Payee breakdown");
    expect(page).toContain("Account breakdown");
    expect(page).toContain("Immobiliare Verdi");
    expect(page).toContain("Conto corrente");
  });

  test("offre l'export PDF ed Excel per mese, trimestre e anno", () => {
    const page = html();
    expect(page).toContain("Export report");
    expect(page).toContain("PDF or Excel");
    expect(page).toContain("value=\"month\"");
    expect(page).toContain("value=\"quarter\"");
    expect(page).toContain("value=\"year\"");
    expect(page).toContain(">PDF</button>");
    expect(page).toContain(">Excel</button>");
  });

  test("l'ordine delle righe segue quello calcolato dal motore", () => {
    const page = html();
    const table = page.slice(page.indexOf("Categories compared"), page.indexOf("Payee breakdown"));
    const stipendio = table.indexOf("Stipendio");
    const casa = table.indexOf("Casa");
    const spesa = table.indexOf("Spesa alimentare");
    const salute = table.indexOf("Salute");
    expect(stipendio).toBeGreaterThanOrEqual(0);
    expect(stipendio).toBeLessThan(casa);
    expect(casa).toBeLessThan(spesa);
    expect(spesa).toBeLessThan(salute);
  });

  test("mostra il rendiconto mese per mese", () => {
    const page = html();
    expect(page).toContain("Month by month");
    expect(page).toContain("Monthly income and expenses");
    expect(page).toContain("December 2025");
    expect(page).toContain("January 2026");
  });

  test("le tabelle hanno didascalia, intestazioni e regione focalizzabile", () => {
    const page = html();
    expect(page.match(/<caption/g)?.length).toBe(4);
    expect(page.match(/scope="col"/g)?.length).toBeGreaterThanOrEqual(15);
    expect(page.match(/role="region"/g)?.length).toBe(4);
    expect(page.match(/tabindex="0"/g)?.length).toBe(4);
  });

  test("la baseline assente non inventa una percentuale", () => {
    const page = html();
    expect(page).toContain("—");
  });

  test("la privacy nasconde importi e percentuali", () => {
    const page = html(true);
    expect(page).toContain("•••••");
    expect(page).not.toContain("€3,000.00");
    expect(page).not.toContain("66.7%");
  });

  test("un periodo senza movimenti mostra lo stato vuoto", () => {
    const empty: ReportDto = {
      ...report,
      statement: {
        income: [],
        expenses: [],
        total_income: money(0),
        total_expenses: money(0),
        net: money(0),
        savings_rate: "0,0%",
      },
      payees: [],
      accounts: [],
      comparison: {
        ...report.comparison,
        total_income: money(0),
        total_expenses: money(0),
        net: money(0),
        income_delta: money(0),
        expenses_delta: money(0),
        net_delta: money(0),
        income_change: null,
        expenses_change: null,
        net_change: null,
        categories: [],
      },
    };
    const page = renderToStaticMarkup(<Reports report={empty} monthly={[]} privacy={false} />);
    expect(page.match(/No income or expense entries in the period\./g)?.length).toBe(3);
    expect(page).not.toContain("<caption");
  });
});
