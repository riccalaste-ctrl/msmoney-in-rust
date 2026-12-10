import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--archivio-cronologia&theme=light&density=comfortable";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--archivio-cronologia-vuota&theme=dark&density=comfortable";
const AS_OF = "2026-12-10";

interface Totals {
  records: number;
  inserts: number;
  updates: number;
  deletes: number;
  days: number;
  devices: number;
}

interface EngineChronology {
  as_of: string;
  rows: { seq: number; subject: string; op: string; entity: string }[];
  totals: Totals;
  recorded: number;
  empty: boolean;
  filtered_empty: boolean;
  truncated: boolean;
}

async function engine(
  request: APIRequestContext,
  search = "",
  days = 30,
): Promise<EngineChronology> {
  const response = await request.post("/api/archive/chronology", {
    data: { as_of: AS_OF, days, entity: "all", op: "all", search },
  });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineChronology;
}

async function openStory(page: Page, story = STORY): Promise<void> {
  test.setTimeout(180_000);
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await page.locator('[data-chronology-ready="1"]').waitFor({ state: "visible" });
}

test("ARC-4: la cronologia mostra le modifiche vere e le vede comparire", async ({ page }) => {
  await openStory(page);
  const before = await engine(page.request);
  const panel = page.locator("[data-chronology-ready]");

  // La pagina e il motore dicono la stessa cosa.
  await expect(panel).toHaveAttribute("data-chronology-records", String(before.totals.records));
  await expect(panel).toHaveAttribute("data-chronology-inserts", String(before.totals.inserts));
  await expect(panel).toHaveAttribute("data-chronology-deletes", String(before.totals.deletes));
  await expect(panel).toHaveAttribute("data-chronology-recorded", String(before.recorded));
  await expect(page.locator("[data-chronology-row]")).toHaveCount(before.rows.length);
  expect(before.totals.records).toBeGreaterThan(0);

  // Modifica vera nell'archivio: una scrittura nuova.
  const bundleResponse = await page.request.get("/api/bundle");
  expect(bundleResponse.ok()).toBe(true);
  const bundle = (await bundleResponse.json()) as {
    accounts: { id: string; kind: string }[];
    categories: { id: string; kind: string }[];
  };
  const account = bundle.accounts[0];
  const category = bundle.categories.find((item) => item.kind === "income");
  expect(account).toBeDefined();
  expect(category).toBeDefined();

  const addedResponse = await page.request.post("/api/transactions/add", {
    data: {
      date: "10/12/2026",
      amount_minor: 12345,
      account_id: account!.id,
      category_id: category!.id,
      memo: "Prova ARC-4",
      payee: "Prova ARC-4",
      splits: [],
    },
  });
  expect(addedResponse.ok()).toBe(true);
  const addedBundle = (await addedResponse.json()) as {
    periods: { ledger: { id: string; memo: string }[] }[];
  };
  const added = addedBundle.periods
    .flatMap((period) => period.ledger)
    .find((row) => row.memo === "Prova ARC-4");
  expect(added).toBeDefined();

  // La pagina ricaricata legge il registro aggiornato.
  await page.reload();
  await page.locator('[data-chronology-ready="1"]').waitFor({ state: "visible" });
  const afterInsert = await engine(page.request);
  expect(afterInsert.totals.records).toBe(before.totals.records + 1);
  await expect(page.locator("[data-chronology-ready]")).toHaveAttribute(
    "data-chronology-records",
    String(afterInsert.totals.records),
  );
  const newRow = page.locator('[data-chronology-row-op="insert"]').first();
  await expect(newRow).toHaveAttribute("data-chronology-row-subject", "Prova ARC-4");
  await expect(newRow).toHaveAttribute("data-chronology-row-entity", "journal_entry");

  // Il filtro di ricerca passa dal motore: una sola riga.
  await page.locator("[data-chronology-filter-search]").fill("Prova ARC-4");
  await expect(page.locator("[data-chronology-ready]")).toHaveAttribute(
    "data-chronology-records",
    "1",
  );
  await expect(page.locator("[data-chronology-row]")).toHaveCount(1);
  await expect(page.locator("[data-chronology-filter-reset]")).toBeVisible();

  // Cancellazione vera: il registro riceve una riga in più, non perde quella.
  const deletedResponse = await page.request.post("/api/transactions/delete", {
    data: { id: added!.id },
  });
  expect(deletedResponse.ok()).toBe(true);

  const page2 = page;
  await page2.goto(STORY);
  await page2.locator('[data-chronology-ready="1"]').waitFor({ state: "visible" });
  const afterDelete = await engine(page.request);
  expect(afterDelete.totals.records).toBe(before.totals.records + 2);
  expect(afterDelete.totals.deletes).toBe(before.totals.deletes + 1);
  await expect(page2.locator("[data-chronology-ready]")).toHaveAttribute(
    "data-chronology-deletes",
    String(afterDelete.totals.deletes),
  );
  const deleteRow = page2.locator('[data-chronology-row-op="delete"]').first();
  await expect(deleteRow).toHaveAttribute("data-chronology-row-subject", "Prova ARC-4");
});

test("ARC-4: il registro vuoto si dichiara e non inventa righe", async ({ page }) => {
  await page.goto(EMPTY_STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  const panel = page.locator('[data-chronology-ready="1"]');
  await panel.waitFor({ state: "visible" });
  await expect(panel).toHaveAttribute("data-chronology-empty", "1");
  await expect(panel).toHaveAttribute("data-chronology-records", "0");
  await expect(page.locator("[data-chronology-empty-note]")).toContainText("Il registro è vuoto");
  await expect(page.locator("[data-chronology-row]")).toHaveCount(0);
  await expect(page.locator("[data-chronology-days-empty]")).toBeVisible();
  await expect(page.locator("[data-chronology-entity]")).toHaveCount(7);
});
