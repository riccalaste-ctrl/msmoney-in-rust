import AxeBuilder from "@axe-core/playwright";
import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--prova-sulla-storia&theme=light&density=comfortable";
const FIXTURE =
  "/?mode=preview&story=schermate--prova-sulla-storia-piena&theme=dark&density=comfortable";

interface Report {
  equity_share_bp: number;
  first_year: number;
  last_year: number;
  years: { year: number; portfolio: number; sp500: number; msci_world: number }[];
  final_index: number;
  portfolio_cagr: number;
  worst_year: number;
  max_drawdown: number;
  worst_window: { start_year: number };
  sources: string[];
  source_urls: string[];
  missing: string[];
}

async function report(request: APIRequestContext, share: number): Promise<Report> {
  const response = await request.post("/api/plan/backtest", {
    data: { as_of: "2026-12-10", equity_share_bp: share },
  });
  expect(response.ok()).toBe(true);
  return (await response.json()) as Report;
}

async function open(page: Page, url = STORY): Promise<void> {
  test.setTimeout(180_000);
  await page.goto(url);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await page.locator('[data-backtest-ready="1"]').waitFor({ state: "visible" });
}

test("PIA-4a: la pagina mostra la stessa storia del motore, con S&P 500 e MSCI World", async ({ page }) => {
  await open(page);
  const panel = page.locator('[data-backtest-ready="1"]');
  const engine = await report(page.request, 6_000);

  await expect(panel).toHaveAttribute("data-backtest-years", String(engine.years.length));
  await expect(panel).toHaveAttribute("data-backtest-first", String(engine.first_year));
  await expect(panel).toHaveAttribute("data-backtest-last", String(engine.last_year));
  await expect(panel).toHaveAttribute("data-backtest-worst-year", String(engine.worst_year));
  await expect(panel).toHaveAttribute("data-backtest-worst-start", String(engine.worst_window.start_year));

  // 36 anni veri: il 1990 c'è, il 2008 c'è e stampa il crollo.
  await expect(page.locator('[data-backtest-year="1990"]')).toBeVisible();
  const crash = page.locator('[data-backtest-year="2008"]');
  await expect(crash).toContainText("-40,33%");
  // Le tre serie sono tre colonne distinte: portafoglio, S&P 500, MSCI World.
  await expect(crash.locator("td")).toHaveCount(5);
  await expect(page.locator("thead")).toContainText("MSCI World");
  await expect(page.locator("thead")).toContainText("S&P 500");

  // Le metriche della spec: rendimento annuo, calo massimo, peggior partenza.
  await expect(page.locator('[data-backtest-metric="cagr"]')).toContainText("all'anno dal 1990 al 2025");
  await expect(page.locator('[data-backtest-metric="drawdown"]')).toContainText("Calo massimo");
  await expect(page.locator('[data-backtest-metric="worst-window"]')).toContainText("Peggior partenza");
  await expect(page.locator('[data-backtest-chart="1"] svg')).toBeVisible();

  // Provenienza dichiarata in pagina, non solo nel codice.
  await expect(page.locator('[data-backtest-banner="1"]')).toContainText(
    "Dati storici incorporati nel programma, non un download",
  );
  await expect(page.locator('[data-backtest-quote="1"]')).toContainText("Damodaran");
  const sources = page.locator("[data-backtest-source]");
  await expect(sources).toHaveCount(engine.sources.length);
  await expect(page.locator("[data-backtest-sources='1']")).toContainText("stern.nyu.edu");
  await expect(page.locator("[data-backtest-sources='1']")).toContainText("CC BY-SA 4.0");
});

test("PIA-4a: cambiare la quota azionaria cambia rischio e rendimento", async ({ page }) => {
  await open(page);
  const panel = page.locator('[data-backtest-ready="1"]');
  const select = page.locator("[data-backtest-share-select]");
  await expect(select).toHaveValue("6000");

  await select.selectOption("10000");
  await expect(panel).toHaveAttribute("data-backtest-share", "10000");
  await expect(panel).toHaveAttribute("data-backtest-ready", "1");
  const aggressive = await report(page.request, 10_000);
  await expect(panel).toHaveAttribute("data-backtest-drawdown", String(aggressive.max_drawdown));
  await expect(panel).toHaveAttribute("data-backtest-final", String(aggressive.final_index));

  await select.selectOption("0");
  await expect(panel).toHaveAttribute("data-backtest-share", "0");
  const defensive = await report(page.request, 0);
  await expect(panel).toHaveAttribute("data-backtest-cagr", String(defensive.portfolio_cagr));

  // Tornare al 60/40 riporta i numeri di partenza.
  const base = await report(page.request, 6_000);
  await select.selectOption("6000");
  await expect(panel).toHaveAttribute("data-backtest-cagr", String(base.portfolio_cagr));
});

test("PIA-4a: la storia su fixture mostra grafico, tavola e fonti", async ({ page }) => {
  await open(page, FIXTURE);
  await expect(page.locator('[data-backtest-chart="1"] svg')).toBeVisible();
  await expect(page.locator("table caption")).toContainText("Anno per anno");
  await expect(page.locator('[data-backtest-missing-line]').first()).toContainText(
    "Non è il tuo portafoglio reale",
  );
});

test("PIA-4a: nessun blocco grave in chiaro e in scuro", async ({ page }) => {
  for (const theme of ["light", "dark"]) {
    test.setTimeout(120_000);
    await page.goto(`/?mode=preview&story=schermate--prova-sulla-storia&theme=${theme}&density=comfortable`);
    await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
    await page.locator('[data-backtest-ready="1"]').waitFor({ state: "visible" });
    await page.evaluate(async () => {
      await document.fonts.ready;
    });
    const results = await new AxeBuilder({ page }).analyze();
    const blocking = results.violations.filter(
      (violation) => violation.impact === "serious" || violation.impact === "critical",
    );
    expect(
      blocking,
      `${theme}: ${blocking.map((violation) => `${violation.id}: ${violation.help}`).join(" | ")}`,
    ).toEqual([]);
  }
});
