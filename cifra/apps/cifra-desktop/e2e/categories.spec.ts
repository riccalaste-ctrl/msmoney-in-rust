import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

test.describe.configure({ mode: "serial" });

const STORY = "/?mode=preview&story=schermate--categorie&theme=light&density=comfortable";

interface EngineTag {
  id: string;
  name: string;
}

interface EngineCategory {
  id: string;
  parent_id: string | null;
  name: string;
  kind: string;
  kind_label: string;
  essential: boolean;
  entries: number;
  total: { minor: number; text: string };
  tags: EngineTag[];
}

interface EngineTagTotal {
  id: string;
  name: string;
  categories: number;
  entries: number;
  total: { minor: number; text: string };
}

interface EngineHint {
  kind: string;
  label: string;
}

interface EngineOverview {
  rows: EngineCategory[];
  tags: EngineTagTotal[];
  hints: EngineHint[];
}

/** Gli spazi tipografici cambiano fra Rust e `Intl`: si confrontano i valori. */
function compact(text: string): string {
  return text.replace(/[\s\u00a0]/g, "");
}

async function range(page: Page): Promise<{ start: string; end: string }> {
  const response = await page.request.get("/api/bundle");
  expect(response.ok()).toBe(true);
  const bundle = (await response.json()) as { periods: { start: string; end: string }[] };
  return {
    start: bundle.periods[bundle.periods.length - 1]!.start,
    end: bundle.periods[0]!.end,
  };
}

async function engineOverview(page: Page) {
  const response = await page.request.post("/api/categories/overview", {
    data: await range(page),
  });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineOverview;
}

async function openCategories(page: Page) {
  await page.goto(STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(page.getByRole("heading", { name: "Categorie", exact: true })).toBeVisible();
  await page.locator('[data-categories-ready="1"]').waitFor({ state: "visible" });
}

/** Confronta albero, totali e suggerimenti a schermo con il motore. */
async function expectScreenMatchesEngine(page: Page) {
  const engine = await engineOverview(page);
  await expect(page.locator("[data-category-id]")).toHaveCount(engine.rows.length);
  for (const row of engine.rows) {
    const line = page.locator(`[data-category-id="${row.id}"]`);
    await expect(line).toHaveAttribute("data-essential", row.essential ? "1" : "0");
    await expect(line).toHaveAttribute("data-tags", String(row.tags.length));
    await expect(line).toContainText(row.name);
    const text = compact(await line.innerText());
    expect(text).toContain(compact(row.total.text));
    for (const tag of row.tags) {
      await expect(line.locator(`[data-tag="${tag.name}"]`)).toHaveCount(1);
    }
  }
  await expect(page.locator("[data-hint]")).toHaveCount(engine.hints.length);
  for (const tag of engine.tags) {
    const line = page.locator(`[data-tag-total="${tag.name}"]`);
    await expect(line).toHaveCount(1);
    expect(compact(await line.innerText())).toContain(compact(tag.total.text));
  }
  return engine;
}

test("CNT-7: categorie, essenziale e tag coincidono con il motore", async ({ page }) => {
  test.setTimeout(180_000);
  await openCategories(page);
  const baseline = await expectScreenMatchesEngine(page);
  expect(baseline.rows.length).toBeGreaterThan(5);
  expect(baseline.tags.length).toBe(0);

  const results = await new AxeBuilder({ page }).analyze();
  const blocking = results.violations.filter(
    (violation) => violation.impact === "serious" || violation.impact === "critical",
  );
  expect(blocking, blocking.map((violation) => violation.id).join(", ")).toEqual([]);

  // Essenziale/discrezionale su una categoria reale, poi si rimette com'era.
  const category = baseline.rows[0]!;
  const row = page.locator(`[data-category-id="${category.id}"]`);
  await row.getByRole("button").first().click();
  await expect(row).toHaveAttribute("data-essential", category.essential ? "0" : "1");
  const flipped = await engineOverview(page);
  expect(flipped.rows.find((entry) => entry.id === category.id)?.essential).toBe(
    !category.essential,
  );
  await row.getByRole("button").first().click();
  await expect(row).toHaveAttribute("data-essential", category.essential ? "1" : "0");
  const restored = await engineOverview(page);
  expect(restored.rows.find((entry) => entry.id === category.id)?.essential).toBe(
    category.essential,
  );

  // Tag nuovo su una categoria che ha movimenti: totale del tag = totale categoria.
  const target = baseline.rows.find((entry) => entry.entries > 0)!;
  expect(target).toBeDefined();
  await page.getByLabel("Nome del tag").fill("Deducibile");
  await page.getByLabel("Categoria da taggare").selectOption(target.id);
  await page.getByRole("button", { name: "Assegna", exact: true }).click();
  const targetRow = page.locator(`[data-category-id="${target.id}"]`);
  await expect(targetRow.locator('[data-tag="Deducibile"]')).toHaveCount(1);
  const tagged = await engineOverview(page);
  const tag = tagged.tags.find((entry) => entry.name === "Deducibile");
  expect(tag).toBeDefined();
  expect(tag!.categories).toBe(1);
  expect(tag!.entries).toBe(target.entries);
  expect(tag!.total.minor).toBe(target.total.minor);
  await expect(page.locator('[data-tag-total="Deducibile"]')).toContainText("Deducibile");
  expect(compact(await page.locator('[data-tag-total="Deducibile"]').innerText())).toContain(
    compact(tag!.total.text),
  );

  // Togliendo il tag si torna esattamente allo stato iniziale.
  await targetRow
    .locator('[data-tag="Deducibile"]')
    .getByRole("button", { name: /Togli il tag/ })
    .click();
  await expect(page.locator(`[data-category-id="${target.id}"]`).locator("[data-tag]")).toHaveCount(0);
  const after = await engineOverview(page);
  expect(after.tags).toEqual(baseline.tags);
  expect(after.rows).toEqual(baseline.rows);
  expect(after.hints).toEqual(baseline.hints);
  await expectScreenMatchesEngine(page);
});
