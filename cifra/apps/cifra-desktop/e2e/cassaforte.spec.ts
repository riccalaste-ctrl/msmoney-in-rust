import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--archivio-cassaforte&theme=light&density=comfortable";
const FULL_STORY =
  "/?mode=preview&story=schermate--archivio-cassaforte-piena&theme=dark&density=comfortable";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--archivio-cassaforte-vuota&theme=light&density=compact";

interface EngineTotals {
  count: number;
  expired: number;
  expiring: number;
  unlinked: number;
  total_bytes: number;
}

interface EngineVault {
  as_of: string;
  docs: { id: string; title: string; status: string; size_bytes: number }[];
  totals: EngineTotals;
  empty: boolean;
}

async function engine(request: APIRequestContext, asOf: string): Promise<EngineVault> {
  const iso = asOf.split("/").reverse().join("-");
  const response = await request.post("/api/archive/vault", { data: { as_of: iso } });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineVault;
}

async function openStory(page: Page, story = STORY): Promise<EngineVault | null> {
  test.setTimeout(180_000);
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  const ready = page.locator('[data-vault-ready="1"]');
  await ready.waitFor({ state: "visible" });
  if (story !== STORY) return null;
  return engine(page.request, (await ready.getAttribute("data-vault-as-of"))!);
}

test("ARC-2: totali e righe sono quelli del motore", async ({ page }) => {
  const data = (await openStory(page))!;
  const ready = page.locator("[data-vault-ready]");
  await expect(ready).toHaveAttribute("data-vault-count", String(data.totals.count));
  await expect(ready).toHaveAttribute("data-vault-expired", String(data.totals.expired));
  await expect(ready).toHaveAttribute("data-vault-expiring", String(data.totals.expiring));
  await expect(ready).toHaveAttribute("data-vault-unlinked", String(data.totals.unlinked));
  await expect(ready).toHaveAttribute("data-vault-bytes", String(data.totals.total_bytes));
  await expect(page.locator("[data-vault-row]")).toHaveCount(data.docs.length);
  for (const doc of data.docs) {
    const row = page.locator(`[data-vault-row="${doc.id}"]`);
    await expect(row).toHaveAttribute("data-vault-row-status", doc.status);
    await expect(row).toHaveAttribute("data-vault-row-bytes", String(doc.size_bytes));
  }
});

test("ARC-2: un allegato si carica, si scarica identico e si rimuove", async ({ page }) => {
  const before = (await openStory(page))!;
  const content = "%PDF-1.7 documento di prova della cassaforte";
  const size = Buffer.byteLength(content, "utf8");

  await page.locator("[data-vault-file]").setInputFiles({
    name: "prova-cassaforte.pdf",
    mimeType: "application/pdf",
    buffer: Buffer.from(content, "utf8"),
  });
  await page.locator("[data-vault-title]").fill("Documento di prova");
  await page.locator("[data-vault-save]").click();

  const row = page.locator("[data-vault-row]").filter({ hasText: "Documento di prova" });
  await expect(row).toHaveCount(1);
  await expect(row).toHaveAttribute("data-vault-row-bytes", String(size));
  await expect(page.locator("[data-vault-ready]")).toHaveAttribute(
    "data-vault-count",
    String(before.totals.count + 1),
  );

  const [download] = await Promise.all([
    page.waitForEvent("download"),
    row.locator("[data-vault-download]").click(),
  ]);
  expect(download.suggestedFilename()).toBe("prova-cassaforte.pdf");
  const stream = await download.createReadStream();
  const chunks: Buffer[] = [];
  for await (const chunk of stream) chunks.push(Buffer.from(chunk));
  expect(Buffer.concat(chunks).toString("utf8")).toBe(content);

  await row.locator("[data-vault-remove]").click();
  await expect(page.locator("[data-vault-row]").filter({ hasText: "Documento di prova" })).toHaveCount(
    0,
  );
  await expect(page.locator("[data-vault-ready]")).toHaveAttribute(
    "data-vault-count",
    String(before.totals.count),
  );
});

test("ARC-2: la storia completa mostra scaduto, in scadenza e senza data", async ({ page }) => {
  await openStory(page, FULL_STORY);
  const ready = page.locator("[data-vault-ready]");
  await expect(ready).toHaveAttribute("data-vault-count", "5");
  await expect(ready).toHaveAttribute("data-vault-expired", "1");
  await expect(page.locator('[data-vault-row-status="expired"]')).toHaveCount(1);
  await expect(page.locator('[data-vault-row-status="expiring"]')).toHaveCount(1);
  await expect(page.locator('[data-vault-row-status="undated"]')).toHaveCount(1);
  await expect(page.locator("[data-vault-upcoming]")).toHaveCount(2);
  await expect(page.getByText("Vita — Prova Vita").first()).toBeVisible();
});

test("ARC-2: la cassaforte vuota dichiara il vuoto", async ({ page }) => {
  await openStory(page, EMPTY_STORY);
  const ready = page.locator("[data-vault-ready]");
  await expect(ready).toHaveAttribute("data-vault-empty", "1");
  await expect(page.locator("[data-vault-empty-note]")).toContainText(
    "La cassaforte è vuota: allega un contratto",
  );
  await expect(page.locator("[data-vault-row]")).toHaveCount(0);
  await expect(page.locator("[data-vault-upcoming-empty]")).toBeVisible();
});
