import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

test.describe.configure({ mode: "serial" });

const STORY = "/?mode=preview&story=schermate--uscite&theme=light&density=comfortable";

interface Money {
  minor: number;
  text: string;
}

interface EngineCategory {
  id: string;
  name: string;
  essential: boolean;
  fixed: boolean;
  behavior: string;
  behavior_label: string;
  total: Money;
  entries: number;
  active_months: number;
  months: number;
}

interface EnginePayee {
  id: string;
  name: string;
  total: Money;
  entries: number;
}

interface EngineExpenses {
  start: string;
  end: string;
  months: number;
  total: Money;
  essential_total: Money;
  discretionary_total: Money;
  fixed_total: Money;
  variable_total: Money;
  categories: EngineCategory[];
  payees: EnginePayee[];
  fixed_rule: string;
}

function compact(text: string): string {
  return text.replace(/[\s\u00a0]/g, "");
}

async function windowOf(page: Page): Promise<{ end: string; months: number }> {
  const box = page.locator('[data-expenses-ready="1"]');
  await box.waitFor({ state: "visible" });
  const end = await box.getAttribute("data-expenses-end");
  const months = await box.getAttribute("data-expenses-months");
  expect(end).toBeTruthy();
  expect(months).toBeTruthy();
  return { end: end!, months: Number(months) };
}

async function engineExpenses(page: Page, request?: { end: string; months: number }) {
  const response = await page.request.post("/api/expenses/overview", {
    data: request ?? (await windowOf(page)),
  });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineExpenses;
}

async function openExpenses(page: Page) {
  await page.goto(STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(page.getByRole("heading", { name: "Uscite", exact: true })).toBeVisible();
  await page.locator('[data-expenses-ready="1"]').waitFor({ state: "visible" });
}

async function expectScreenMatchesEngine(page: Page) {
  const engine = await engineExpenses(page);
  await expect(page.locator("[data-expense-category]")).toHaveCount(engine.categories.length);
  for (const category of engine.categories) {
    const line = page.locator(`[data-expense-category="${category.id}"]`);
    await expect(line).toHaveAttribute("data-essential", category.essential ? "1" : "0");
    await expect(line).toHaveAttribute("data-fixed", category.fixed ? "1" : "0");
    await expect(line).toHaveAttribute("data-active", String(category.active_months));
    await expect(line).toContainText(category.name);
    await expect(line).toContainText(category.behavior_label);
    const text = compact(await line.innerText());
    expect(text).toContain(compact(category.total.text));
    expect(text).toContain(String(category.entries));
  }
  const totals: Array<[string, Money]> = [
    ["essential", engine.essential_total],
    ["discretionary", engine.discretionary_total],
    ["fixed", engine.fixed_total],
    ["variable", engine.variable_total],
  ];
  for (const [key, value] of totals) {
    const node = page.locator(`[data-expense-total="${key}"]`);
    expect(compact(await node.innerText())).toContain(compact(value.text));
  }
  await expect(page.locator("[data-expenses-rule]")).toContainText(engine.fixed_rule);
  await expect(page.locator("[data-expense-payee]")).toHaveCount(engine.payees.length);
  for (const payee of engine.payees.slice(0, 5)) {
    const line = page.locator(`[data-expense-payee="${payee.id}"]`);
    expect(compact(await line.innerText())).toContain(compact(payee.total.text));
  }
  return engine;
}

test("FLU-3: uscite e categorie coincidono con il motore, anche dopo una modifica", async ({
  page,
}) => {
  test.setTimeout(240_000);
  await openExpenses(page);
  const baseline = await expectScreenMatchesEngine(page);
  expect(baseline.total.minor).toBeGreaterThan(0);
  expect(baseline.categories.length).toBeGreaterThan(1);

  const results = await new AxeBuilder({ page }).analyze();
  const blocking = results.violations.filter(
    (violation) => violation.impact === "serious" || violation.impact === "critical",
  );
  expect(blocking, blocking.map((violation) => violation.id).join(", ")).toEqual([]);

  // Giro di modifica: la categoria più pesante cambia lato motore, e la
  // pagina deve mostrare il nuovo totale essenziale, non un valore vecchio.
  const target = baseline.categories.find((category) => category.id.startsWith("cat:"));
  expect(target, "il demo ha categorie reali da modificare").toBeTruthy();
  const toggle = (essential: boolean) =>
    page.request.post("/api/categories/essential", {
      data: {
        category_id: target!.id.slice("cat:".length),
        essential,
        start: baseline.start,
        end: baseline.end,
      },
    });

  let response = await toggle(!target!.essential);
  expect(response.ok()).toBe(true);
  await page.reload();
  await page.locator('[data-expenses-ready="1"]').waitFor({ state: "visible" });
  const changed = await expectScreenMatchesEngine(page);
  expect(changed.essential_total.minor).not.toBe(baseline.essential_total.minor);
  expect(
    changed.categories.find((category) => category.id === target!.id)?.essential,
  ).toBe(!target!.essential);

  // Ritorno allo stato iniziale: stesso archivio, stessi numeri di partenza.
  response = await toggle(target!.essential);
  expect(response.ok()).toBe(true);
  await page.reload();
  await page.locator('[data-expenses-ready="1"]').waitFor({ state: "visible" });
  const restored = await expectScreenMatchesEngine(page);
  expect(restored.essential_total.minor).toBe(baseline.essential_total.minor);
  expect(restored).toEqual(baseline);
});
