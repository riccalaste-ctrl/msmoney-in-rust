import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--spese-detraibili&theme=light&density=comfortable";
const FIXTURE_PIENA =
  "/?mode=preview&story=schermate--spese-detraibili-piene&theme=dark&density=comfortable";

interface Report {
  year: number;
  years: number[];
  lines: { entry_id: string; tag: string | null; recognized_minor: number | null }[];
  groups: { tag: string; recognized_minor: number | null; kind: string }[];
  spent_total_minor: number;
  recognized_total_minor: number;
  tagged_count: number;
}

async function report(request: APIRequestContext, year: number): Promise<Report> {
  const response = await request.post("/api/tax/deductible", { data: { year } });
  expect(response.ok()).toBe(true);
  return (await response.json()) as Report;
}

async function open(page: Page, story = STORY): Promise<void> {
  test.setTimeout(180_000);
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await page.locator('[data-deductible-ready="1"]').waitFor({ state: "visible" });
}

test("FIS-5: un tag scritto in pagina cambia il prospetto del motore", async ({ page }) => {
  await open(page);
  const panel = page.locator('[data-deductible-ready="1"]');
  const year = Number(await panel.getAttribute("data-deductible-year"));
  expect(year).toBeGreaterThan(2000);

  // La pagina legge gli stessi movimenti del motore.
  const before = await report(page.request, year);
  await expect(panel).toHaveAttribute("data-deductible-lines", String(before.lines.length));
  await expect(panel).toHaveAttribute("data-deductible-tagged", String(before.tagged_count));

  const untagged = page.locator('[data-deductible-line-tag=""]').first();
  await expect(untagged).toBeVisible();
  const entryId = await untagged.getAttribute("data-deductible-line");
  expect(entryId).not.toBeNull();

  // Tag «Spese sanitarie» dalla pagina vera: il motore risponde.
  await page.locator(`[data-deductible-select="${entryId}"]`).selectOption("health");
  await expect(page.locator(`[data-deductible-line="${entryId}"]`)).toHaveAttribute(
    "data-deductible-line-tag",
    "health",
  );
  await expect(page.locator(`[data-deductible-line="${entryId}"]`)).toHaveAttribute(
    "data-deductible-line-recognized",
    /\d+/,
  );

  const afterSet = await report(page.request, year);
  const row = afterSet.lines.find((line) => line.entry_id === entryId);
  expect(row?.tag).toBe("health");
  await expect(panel).toHaveAttribute("data-deductible-tagged", String(afterSet.tagged_count));
  await expect(page.locator("[data-deductible-group='health']")).toBeVisible();
  // Tag tolto: la pagina torna com'era e l'archivio pure.
  await page.locator(`[data-deductible-select="${entryId}"]`).selectOption("");
  await expect(page.locator(`[data-deductible-line="${entryId}"]`)).toHaveAttribute(
    "data-deductible-line-tag",
    "",
  );
  const afterClear = await report(page.request, year);
  expect(afterClear.lines.find((line) => line.entry_id === entryId)?.tag ?? null).toBeNull();
  expect(afterClear.tagged_count).toBe(before.tagged_count);
});

test("FIS-5: la storia su fixture mostra il prospetto con rigo e fonte", async ({ page }) => {
  await page.goto(FIXTURE_PIENA);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  const panel = page.locator('[data-deductible-ready="1"]');
  await panel.waitFor({ state: "visible" });
  await expect(page.locator("[data-deductible-group='pension']")).toContainText("rigo E27");
  await expect(page.locator("[data-deductible-group='other']")).toContainText("non stimato");
  await expect(page.locator("[data-deductible-rule]")).toContainText("non la sostituisce");
});
