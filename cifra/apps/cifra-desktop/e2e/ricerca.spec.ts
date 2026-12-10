import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--ricerca&theme=light&density=comfortable";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--ricerca-vuota&theme=dark&density=comfortable";

interface EngineSearch {
  text: string;
  groups: { kind: string; total: number; hits: unknown[] }[];
  total: number;
  empty: boolean;
  no_results: boolean;
}

async function engine(request: APIRequestContext, text: string): Promise<EngineSearch> {
  const response = await request.post("/api/search", { data: { text } });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineSearch;
}

async function openStory(page: Page, story = STORY): Promise<void> {
  test.setTimeout(180_000);
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await page.locator('[data-search-ready="1"]').waitFor({ state: "visible" });
}

test("GLO-8: la ricerca trova le righe vere dell'archivio", async ({ page }) => {
  await openStory(page);
  const panel = page.locator("[data-search-ready]");

  // Testo vuoto: la pagina invita a scrivere, non mostra tutto.
  await expect(panel).toHaveAttribute("data-search-empty", "1");
  await expect(page.locator("[data-search-empty-note]")).toBeVisible();
  await expect(page.locator("[data-search-hit]")).toHaveCount(0);

  const expected = await engine(page.request, "Dividendo");
  expect(expected.total).toBeGreaterThan(0);

  await page.locator("[data-search-input]").fill("Dividendo");
  await expect(panel).toHaveAttribute("data-search-total", String(expected.total));
  await expect(panel).toHaveAttribute("data-search-empty", "0");
  await expect(page.locator("[data-search-group='journal_entry']")).toHaveAttribute(
    "data-search-group-total",
    String(expected.groups.find((group) => group.kind === "journal_entry")?.total ?? 0),
  );
  await expect(page.locator("[data-search-hit]").first()).toBeVisible();

  // Il gruppo vuoto lo dice con lo zero, non sparisce.
  await expect(page.locator("[data-search-group='security']")).toBeVisible();

  // Nessun risultato: frase dedicata.
  await page.locator("[data-search-input]").fill("zzzz-nessuna-riga");
  await expect(panel).toHaveAttribute("data-search-no-results", "1");
  await expect(page.locator("[data-search-no-results-note]")).toContainText(
    "Nessuna riga contiene «zzzz-nessuna-riga».",
  );

  // Azzera riporta all'invito.
  await page.locator("[data-search-reset]").click();
  await expect(panel).toHaveAttribute("data-search-empty", "1");
});

test("GLO-8: il testo vuoto sulla storia vuota resta un invito", async ({ page }) => {
  await page.goto(EMPTY_STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  const panel = page.locator('[data-search-ready="1"]');
  await panel.waitFor({ state: "visible" });
  await expect(panel).toHaveAttribute("data-search-empty", "1");
  await expect(panel).toHaveAttribute("data-search-total", "0");
  await expect(page.locator("[data-search-group]")).toHaveCount(5);
});
