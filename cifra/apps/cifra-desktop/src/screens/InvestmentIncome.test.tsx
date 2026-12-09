import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import type { PassiveIncomeDto } from "../bindings.specta";
import { setLocale } from "../lib/i18n";
import { InvestmentIncomePreview } from "./InvestmentIncome";

beforeEach(() => {
  setLocale("it");
});

const money = (minor: number, text: string) => ({ minor, currency: "EUR", text });

const REPORT: PassiveIncomeDto = {
  trailing: money(320_000, "3.200,00 €"),
  monthly_average: money(26_666, "266,66 €"),
  forecast_12m: money(320_000, "3.200,00 €"),
  forecast_basis: "history",
  yield_on_cost: "12,9%",
  current_yield: "11,9%",
  instruments: [
    {
      security_id: "etf",
      name: "ETF globale azionario",
      kind_label: "ETF",
      trailing_income: money(182_000, "1.820,00 €"),
      cost: money(1_494_000, "14.940,00 €"),
      market_value: money(1_682_100, "16.821,00 €"),
      yield_on_cost: "12,2%",
      current_yield: "10,8%",
      event_count: 4,
    },
    {
      security_id: "bond",
      name: "Obbligazione governativa",
      kind_label: "Obbligazione",
      trailing_income: money(120_000, "1.200,00 €"),
      cost: money(985_500, "9.855,00 €"),
      market_value: money(985_500, "9.855,00 €"),
      yield_on_cost: "12,2%",
      current_yield: "12,2%",
      event_count: 2,
    },
  ],
  calendar: [
    {
      date: "2026-02-15",
      label: "ETF globale azionario",
      kind: "dividend",
      kind_label: "Dividendo",
      gross: money(48_000, "480,00 €"),
      scheduled: false,
      security_id: "etf",
    },
    {
      date: "2027-11-15",
      label: "ETF globale azionario",
      kind: "dividend",
      kind_label: "Dividendo",
      gross: money(50_000, "500,00 €"),
      scheduled: true,
      security_id: "etf",
    },
  ],
  missing_fx: [],
};

test("il reddito formatta percentuali già testuali senza moltiplicarle", () => {
  const page = renderToStaticMarkup(<InvestmentIncomePreview data={REPORT} />);
  expect(page).toContain('data-income-report-yield="12,9%"');
  expect(page).toContain('data-income-report-current="11,9%"');
  expect(page).toContain('data-income-report-yoc="12,2%"');
  expect(page).toContain("12,9 %");
  expect(page).toContain("11,9 %");
  expect(page).not.toContain("1.290");
  expect(page).not.toContain("1290");
});

test("il reddito distingue incassato e previsto e usa la base dichiarata", () => {
  const page = renderToStaticMarkup(<InvestmentIncomePreview data={REPORT} />);
  expect(page).toContain('data-income-report-basis="history"');
  expect(page).toContain('data-income-report-forecast="320000"');
  expect(page).toContain("storico");
  expect(page).toContain('data-income-report-event-scheduled="1"');
  expect(page).toContain("Previsto");
  expect(page).toContain("Incassato");
  expect(page).toContain("15/02/2026");
  expect(page).toContain("15/11/2027");
});

test("senza proventi la pagina dichiara il vuoto invece di inventare", () => {
  const page = renderToStaticMarkup(
    <InvestmentIncomePreview
      data={{
        trailing: money(0, "0,00 €"),
        monthly_average: money(0, "0,00 €"),
        forecast_12m: money(0, "0,00 €"),
        forecast_basis: "history",
        yield_on_cost: null,
        current_yield: null,
        instruments: [],
        calendar: [],
        missing_fx: [],
      }}
    />,
  );
  expect(page).toContain('data-income-report-empty="1"');
  expect(page).toContain("Nessun provento registrato");
  expect(page).toContain("Nessuno strumento con proventi.");
  expect(page).toContain("—");
});
