import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it } from "bun:test";
import { setLocale } from "../lib/i18n";
import { BacktestPreview } from "./Backtest";
import { PROVA_STORICA } from "./BacktestFixtures";

beforeEach(() => {
  setLocale("it");
});

function html(data = PROVA_STORICA): string {
  return renderToStaticMarkup(<BacktestPreview data={data} />);
}

describe("Prova sulla storia (PIA-4a)", () => {
  it("mostra la storia, le tre serie e le metriche della pagina", () => {
    const out = html();
    expect(out).toContain('data-backtest-ready="1"');
    expect(out).toContain('data-backtest-share="6000"');
    expect(out).toContain('data-backtest-years="6"');
    expect(out).toContain('data-backtest-first="1990"');
    expect(out).toContain('data-backtest-last="2025"');
    expect(out).toContain('data-backtest-metric="cagr"');
    expect(out).toContain('data-backtest-metric="drawdown"');
    expect(out).toContain('data-backtest-metric="worst-window"');
    expect(out).toContain('data-backtest-metric="median-window"');
    expect(out).toContain('data-backtest-year="2008"');
    expect(out).toContain("MSCI World");
    expect(out).toContain("S&amp;P 500");
    // Il 2008 è stampato come calo, non come guadagno.
    expect(out).toContain("-40,33%");
    expect(out).toContain("Peggior anno 2022");
    // 100 diventa 2.112: il numero della serie vera, non un arrotondamento comodo.
    expect(out).toContain("2.112");
  });

  it("dichiara che i dati sono incorporati e che la pagina non usa la rete", () => {
    const out = html();
    expect(out).toContain('data-backtest-banner="1"');
    expect(out).toContain("Dati storici incorporati nel programma, non un download");
    expect(out).toContain("non usa la rete");
    expect(out).toContain('data-backtest-quote="1"');
    expect(out).toContain("Damodaran");
    expect(out).toContain('data-backtest-sources="1"');
    expect(out).toContain("stern.nyu.edu");
    expect(out).toContain("wikipedia.org");
    expect(out).toContain("CC BY-SA 4.0");
    expect(out).toContain('data-backtest-missing-line="');
    expect(out).toContain("Non è una previsione");
  });

  it("senza dati mostra l'attesa e nessun numero inventato", () => {
    const out = renderToStaticMarkup(
      <BacktestPreview data={{ ...PROVA_STORICA, years: [], final_index: null, portfolio_cagr: null }} />,
    );
    expect(out).toContain('data-backtest-years="0"');
    expect(out).not.toContain('data-backtest-chart="1"');
    expect(out).not.toContain('data-backtest-year="2008"');
    expect(out).not.toContain("NaN");
  });
});
