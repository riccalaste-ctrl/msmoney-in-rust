import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

test.describe.configure({ mode: "serial" });

const STORY = "/?mode=preview&story=schermate--regole&theme=light&density=comfortable";

interface EngineRule {
  id: string;
  priority: number;
  kind: string;
  pattern: string;
  category_name: string;
  enabled: boolean;
}

interface EngineTests {
  tested: number;
  matched: number;
  unmatched: number;
  rows: { entry_id: string; description: string; explanation: string | null }[];
  hits: { rule_id: string; count: number }[];
}

async function engineRules(page: Page): Promise<EngineRule[]> {
  const response = await page.request.get("/api/rules");
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineRule[];
}

/** Stessa richiesta che fa la pagina: periodo dell'archivio letto dal bundle. */
async function engineTests(page: Page): Promise<EngineTests> {
  const bundleResponse = await page.request.get("/api/bundle");
  expect(bundleResponse.ok()).toBe(true);
  const bundle = (await bundleResponse.json()) as {
    periods: { start: string; end: string }[];
  };
  const start = bundle.periods[bundle.periods.length - 1]!.start;
  const end = bundle.periods[0]!.end;
  const response = await page.request.post("/api/rules/tests", {
    data: { start, end, limit: 40 },
  });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineTests;
}

async function openRules(page: Page) {
  await page.goto(STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(page.getByRole("heading", { name: "Regole", exact: true })).toBeVisible();
  // La storia parte dal bundle dimostrativo: si aspetta la risposta del motore.
  await expect(page.locator("[data-tested]")).toBeVisible();
}

/** Confronta ciò che mostra la pagina con la risposta diretta del motore. */
async function expectScreenMatchesEngine(page: Page) {
  const rules = await engineRules(page);
  await expect(page.locator("[data-rule-id]")).toHaveCount(rules.length);
  for (const rule of rules) {
    const row = page.locator(`[data-rule-id="${rule.id}"]`);
    await expect(row).toHaveAttribute("data-priority", String(rule.priority));
    await expect(row).toContainText(rule.pattern);
    await expect(row).toContainText(rule.category_name);
  }
  const tests = await engineTests(page);
  const stats = page.locator("[data-tested]");
  await expect(stats).toHaveAttribute("data-tested", String(tests.tested));
  await expect(stats).toHaveAttribute("data-matched", String(tests.matched));
  await expect(stats).toHaveAttribute("data-unmatched", String(tests.unmatched));
  for (const hit of tests.hits) {
    await expect(page.locator(`[data-hit-rule="${hit.rule_id}"]`)).toHaveAttribute(
      "data-hits",
      String(hit.count),
    );
  }
  const explained = tests.rows.filter((row) => row.explanation !== null);
  for (const row of explained.slice(0, 5)) {
    await expect(page.locator(`[data-entry-id="${row.entry_id}"]`)).toContainText(
      row.explanation!,
    );
  }
  return { rules, tests };
}

test("CNT-5: regole e test sui movimenti reali coincidono con il motore", async ({ page }) => {
  test.setTimeout(180_000);
  await openRules(page);
  const { tests } = await expectScreenMatchesEngine(page);
  expect(tests.tested).toBeGreaterThan(0);

  const results = await new AxeBuilder({ page }).analyze();
  const blocking = results.violations.filter(
    (violation) => violation.impact === "serious" || violation.impact === "critical",
  );
  expect(blocking, blocking.map((violation) => violation.id).join(", ")).toEqual([]);

  // Una regola nuova su un movimento reale: il motore la applica, la pagina
  // mostra gli stessi conteggi.
  const real = tests.rows[0]!;
  const pattern = real.description.slice(0, 40);
  await page.getByLabel("Testo da cercare").fill(pattern);
  await page.getByLabel("Tipo di confronto").selectOption("exact");
  await page.locator("input[aria-label='Priorità']").fill("1");
  await page.getByRole("button", { name: "Salva regola" }).click();
  await expect(page.getByRole("status")).toContainText("Regola salvata");
  const created = await expectScreenMatchesEngine(page);
  expect(created.rules.some((rule) => rule.pattern === pattern)).toBe(true);

  // La regola appena creata si elimina dalla lista e il motore torna com'era.
  const row = page.locator(`[data-rule-id="${created.rules.find((rule) => rule.pattern === pattern)!.id}"]`);
  await row.getByRole("button", { name: "Elimina" }).click();
  await expect(page.getByRole("status")).toContainText("Regola eliminata");
  const after = await expectScreenMatchesEngine(page);
  expect(after.rules.some((rule) => rule.pattern === pattern)).toBe(false);
  expect(after.rules.length).toBe(created.rules.length - 1);
});
