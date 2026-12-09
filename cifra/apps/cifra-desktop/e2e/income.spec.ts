import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

test.describe.configure({ mode: "serial" });

const STORY = "/?mode=preview&story=schermate--entrate&theme=light&density=comfortable";

interface EngineSource {
  id: string;
  name: string;
  total: { minor: number; text: string };
  average: { minor: number; text: string };
  active_months: number;
  months: number;
  recurrence: string;
  recurrence_label: string;
}

interface EngineMonth {
  month: string;
  label: string;
  total: { minor: number; text: string };
}

interface EngineIncome {
  months: string[];
  months_detail: EngineMonth[];
  sources: EngineSource[];
  total: { minor: number; text: string };
  average: { minor: number; text: string };
  best_month: EngineMonth | null;
  worst_month: EngineMonth | null;
  gross_net_available: boolean;
}

/** Gli spazi tipografici cambiano fra Rust e `Intl`: si confrontano i valori. */
function compact(text: string): string {
  return text.replace(/[\s\u00a0]/g, "");
}

async function windowOf(page: Page): Promise<{ end: string; months: number }> {
  const box = page.locator('[data-income-ready="1"]');
  await box.waitFor({ state: "visible" });
  const end = await box.getAttribute("data-income-end");
  const months = await box.getAttribute("data-income-months");
  expect(end).toBeTruthy();
  expect(months).toBeTruthy();
  return { end: end!, months: Number(months) };
}

async function engineIncome(page: Page, request?: { end: string; months: number }) {
  const response = await page.request.post("/api/income/overview", {
    data: request ?? (await windowOf(page)),
  });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineIncome;
}

async function openIncome(page: Page) {
  await page.goto(STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(page.getByRole("heading", { name: "Entrate", exact: true })).toBeVisible();
  await page.locator('[data-income-ready="1"]').waitFor({ state: "visible" });
}

/** Confronta fonti, serie e stagionalità a schermo con il motore. */
async function expectScreenMatchesEngine(page: Page) {
  const engine = await engineIncome(page);
  await expect(page.locator("[data-income-source]")).toHaveCount(engine.sources.length);
  for (const source of engine.sources) {
    const line = page.locator(`[data-income-source="${source.id}"]`);
    await expect(line).toHaveAttribute("data-recurrence", source.recurrence);
    await expect(line).toHaveAttribute("data-active", String(source.active_months));
    await expect(line).toContainText(source.name);
    await expect(line).toContainText(source.recurrence_label);
    const text = compact(await line.innerText());
    expect(text).toContain(compact(source.total.text));
    expect(text).toContain(compact(source.average.text));
  }
  if (engine.best_month) {
    const best = page.locator(`[data-income-best="${engine.best_month.month}"]`);
    await expect(best).toContainText(engine.best_month.label);
    expect(compact(await best.innerText())).toContain(compact(engine.best_month.total.text));
  }
  if (engine.worst_month) {
    const worst = page.locator(`[data-income-worst="${engine.worst_month.month}"]`);
    expect(compact(await worst.innerText())).toContain(compact(engine.worst_month.total.text));
  }
  return engine;
}

test("FLU-2: fonti, ricorrenza e stagionalità coincidono con il motore", async ({ page }) => {
  test.setTimeout(180_000);
  await openIncome(page);
  const baseline = await expectScreenMatchesEngine(page);
  expect(baseline.sources.length).toBeGreaterThan(0);
  expect(baseline.months.length).toBe(12);
  expect(baseline.gross_net_available).toBe(false);

  const results = await new AxeBuilder({ page }).analyze();
  const blocking = results.violations.filter(
    (violation) => violation.impact === "serious" || violation.impact === "critical",
  );
  expect(blocking, blocking.map((violation) => violation.id).join(", ")).toEqual([]);

  // Cambio finestra chiesto al motore, non ricalcolato in pagina.
  await page.locator('[data-income-window="3"]').click();
  await expect(page.locator('[data-income-ready="1"]')).toHaveAttribute("data-income-months", "3");
  const short = await expectScreenMatchesEngine(page);
  expect(short.months.length).toBe(3);
  expect(short.sources.every((source) => source.months === 3)).toBe(true);

  // Ritorno alla finestra iniziale: stessi numeri di partenza, identici.
  await page.locator('[data-income-window="12"]').click();
  await expect(page.locator('[data-income-ready="1"]')).toHaveAttribute("data-income-months", "12");
  const restored = await expectScreenMatchesEngine(page);
  expect(restored).toEqual(baseline);
});
