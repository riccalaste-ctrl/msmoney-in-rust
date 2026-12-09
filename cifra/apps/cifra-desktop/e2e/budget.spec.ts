import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

test.describe.configure({ mode: "serial" });

const STORY = "/?mode=preview&story=schermate--budget&theme=light&density=comfortable";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EngineRow {
  category_id: string;
  name: string;
  budget: Money;
  carry: Money;
  available: Money;
  spent: Money;
  remaining: Money;
  usage: string;
  usage_ratio: number;
  state: string;
  state_label: string;
  months: number;
  carry_over: boolean;
}

interface EngineBudget {
  start: string;
  end: string;
  window: string;
  window_label: string;
  months: number;
  rows: EngineRow[];
  budget_total: Money;
  carry_total: Money;
  available_total: Money;
  spent_total: Money;
  remaining_total: Money;
  within: number;
  warning: number;
  over: number;
  alerts: Array<{ category_id: string; state: string; state_label: string; amount: Money }>;
  warning_at: string;
}

function compact(text: string): string {
  return text.replace(/[\s\u00a0]/g, "");
}

async function windowOf(page: Page): Promise<{ start: string; end: string; window: string }> {
  const box = page.locator('[data-budget-ready="1"]');
  await box.waitFor({ state: "visible" });
  const start = await box.getAttribute("data-budget-start");
  const end = await box.getAttribute("data-budget-end");
  const window = await box.getAttribute("data-budget-window");
  expect(start).toBeTruthy();
  expect(end).toBeTruthy();
  expect(window).toBeTruthy();
  return { start: start!, end: end!, window: window! };
}

async function engineBudget(page: Page, request?: { start: string; end: string; window: string }) {
  const response = await page.request.post("/api/budget", {
    data: request ?? (await windowOf(page)),
  });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineBudget;
}

async function openBudget(page: Page) {
  await page.goto(STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(page.getByRole("heading", { name: "Budget", exact: true })).toBeVisible();
  await page.locator('[data-budget-ready="1"]').waitFor({ state: "visible" });
}

async function expectScreenMatchesEngine(page: Page) {
  const engine = await engineBudget(page);
  await expect(page.locator("[data-budget-row]")).toHaveCount(engine.rows.length);
  for (const row of engine.rows) {
    const line = page.locator(`[data-budget-row="${row.category_id}"]`);
    await expect(line).toHaveAttribute("data-state", row.state);
    await expect(line).toHaveAttribute("data-carry", String(row.carry.minor));
    const text = compact(await line.innerText());
    expect(text).toContain(compact(row.name));
    expect(text).toContain(compact(row.budget.text));
    expect(text).toContain(compact(row.spent.text));
    expect(text).toContain(compact(row.available.text));
    expect(text).toContain(compact(row.remaining.text));
    expect(text).toContain(compact(row.usage));
    expect(text).toContain(compact(row.state_label));
  }
  const totals: Array<[string, Money]> = [
    ["budget", engine.budget_total],
    ["spent", engine.spent_total],
    ["available", engine.available_total],
    ["remaining", engine.remaining_total],
    ["carry", engine.carry_total],
  ];
  for (const [key, value] of totals) {
    const node = page.locator(`[data-budget-total="${key}"]`);
    expect(compact(await node.innerText())).toContain(compact(value.text));
  }
  await expect(page.locator("[data-budget-counts]")).toContainText(String(engine.within));
  await expect(page.locator("[data-budget-counts]")).toContainText(String(engine.warning));
  await expect(page.locator("[data-budget-counts]")).toContainText(String(engine.over));
  await expect(page.locator("[data-budget-alert]")).toHaveCount(engine.alerts.length);
  for (const alert of engine.alerts) {
    const node = page.locator(`[data-budget-alert="${alert.category_id}"]`);
    await expect(node).toHaveAttribute("data-alert-state", alert.state);
    expect(compact(await node.innerText())).toContain(compact(alert.amount.text));
  }
  return engine;
}

test("FLU-4: budget e stati coincidono con il motore, anche dopo una modifica", async ({
  page,
}) => {
  test.setTimeout(240_000);
  await openBudget(page);
  const baseline = await expectScreenMatchesEngine(page);
  expect(baseline.rows.length).toBeGreaterThan(0);
  expect(baseline.months).toBe(1);
  expect(baseline.budget_total.minor).toBeGreaterThan(0);

  const results = await new AxeBuilder({ page }).analyze();
  const blocking = results.violations.filter(
    (violation) => violation.impact === "serious" || violation.impact === "critical",
  );
  expect(blocking, blocking.map((violation) => violation.id).join(", ")).toEqual([]);

  // Finestra annuale: il motore decide, la pagina mostra anche lo stato vuoto.
  await page.locator('[data-budget-window-option="annual"]').click();
  await expect(page.locator('[data-budget-ready="1"]')).toHaveAttribute(
    "data-budget-window",
    "annual",
  );
  const annual = await expectScreenMatchesEngine(page);
  expect(annual.months).toBe(12);
  if (annual.rows.length === 0) {
    await expect(page.locator("[data-budget-empty]")).toBeVisible();
  }
  await page.locator('[data-budget-window-option="monthly"]').click();
  await expect(page.locator('[data-budget-ready="1"]')).toHaveAttribute(
    "data-budget-window",
    "monthly",
  );
  expect(await expectScreenMatchesEngine(page)).toEqual(baseline);

  // Giro di modifica: un limite cambia via motore, poi torna com'era.
  const row = baseline.rows[0]!;
  const periodStart = baseline.start.split("-").reverse().join("/");
  const set = (amount: Money) =>
    page.request.post("/api/budget/set", {
      data: {
        category_id: row.category_id,
        period_start: periodStart,
        months: row.months,
        amount,
        carry_over: row.carry_over,
        start: baseline.start,
        end: baseline.end,
        window: "monthly",
      },
    });

  const raised: Money = {
    ...row.budget,
    minor: row.budget.minor + 20000,
  };
  let response = await set(raised);
  expect(response.ok()).toBe(true);
  await page.reload();
  await page.locator('[data-budget-ready="1"]').waitFor({ state: "visible" });
  const changed = await expectScreenMatchesEngine(page);
  const changedRow = changed.rows.find((candidate) => candidate.category_id === row.category_id);
  expect(changedRow?.budget.minor).toBe(row.budget.minor + 20000);
  expect(changed.budget_total.minor).toBe(baseline.budget_total.minor + 20000);

  response = await set(row.budget);
  expect(response.ok()).toBe(true);
  await page.reload();
  await page.locator('[data-budget-ready="1"]').waitFor({ state: "visible" });
  const restored = await expectScreenMatchesEngine(page);
  expect(restored.budget_total.minor).toBe(baseline.budget_total.minor);
  expect(restored).toEqual(baseline);
});
