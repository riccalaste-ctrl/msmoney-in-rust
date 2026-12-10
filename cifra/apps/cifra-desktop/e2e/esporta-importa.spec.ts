import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

const STORY =
  "/?mode=preview&story=schermate--archivio-esporta-importa&theme=light&density=comfortable";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--archivio-trasferimento-vuoto&theme=dark&density=comfortable";
/** Archivio pulito dedicato: nessun altro progetto scrive qui. */
const CLEAN = "http://127.0.0.1:8789";
const PASS = "passphrase-di-prova-e2e-2026";
const AS_OF = "2026-12-10";

interface Count {
  key: string;
  label: string;
  count: number;
}

interface EngineTransfer {
  as_of: string;
  archive: Count[];
  exports: unknown[];
  max_bytes: number;
  rule: string;
  missing: string[];
}

interface EnginePreview {
  key_mode: string;
  created_at: string;
  sha256: string;
  sections: { key: string; total: number; new: number; existing: number; by_name: number; orphan: number }[];
  total: number;
  new: number;
  existing: number;
  conflicts: number;
  warnings: string[];
  empty: boolean;
}

function total(counts: Count[]): number {
  return counts.reduce((sum, row) => sum + row.count, 0);
}

async function engine(request: APIRequestContext, base: string): Promise<EngineTransfer> {
  const response = await request.post(`${base}/api/archive/transfer`, { data: { as_of: AS_OF } });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineTransfer;
}

async function preview(
  request: APIRequestContext,
  content: Buffer,
): Promise<EnginePreview> {
  const response = await request.post(`${CLEAN}/api/archive/transfer/preview`, {
    data: { as_of: AS_OF, content_base64: content.toString("base64"), passphrase: PASS },
  });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EnginePreview;
}

async function exportedSha(request: APIRequestContext): Promise<string> {
  const response = await request.post(`${CLEAN}/api/archive/transfer/export`, {
    data: {
      as_of: AS_OF,
      file_name: "ritorno",
      key_mode: "passphrase",
      passphrase: PASS,
    },
  });
  expect(response.ok()).toBe(true);
  const file = (await response.json()) as { sha256: string; counts: Count[] };
  return file.sha256;
}

/** Intestazione in chiaro del contenitore: marca, versione, modalità, conteggi. */
function header(bytes: Buffer): {
  format: string;
  version: number;
  key_mode: string;
  sha256: string;
  counts: Count[];
} {
  expect(bytes.subarray(0, 8).toString("latin1")).toBe("CIFRAEXP");
  const length = bytes.readUInt32LE(9);
  return JSON.parse(bytes.subarray(13, 13 + length).toString("utf8"));
}

async function openStory(page: Page): Promise<void> {
  test.setTimeout(240_000);
  await page.goto(STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await page.locator('[data-transfer-ready="1"]').waitFor({ state: "visible" });
}

test("ARC-3: esporta dall'app, reimporta su un archivio pulito, i dati tornano identici", async ({
  page,
}) => {
  await openStory(page);
  const source = await engine(page.request, "http://127.0.0.1:8787");
  const sourceTotal = total(source.archive);
  expect(sourceTotal).toBeGreaterThan(0);
  await expect(page.locator("[data-transfer-archive-total]")).toHaveAttribute(
    "data-transfer-archive-total",
    String(sourceTotal),
  );

  // 1. Esportazione vera dalla pagina, con passphrase: il file si scarica.
  await page.locator("[data-transfer-key-mode]").selectOption("passphrase");
  await page.locator("[data-transfer-export-pass]").fill(PASS);
  await page.locator("[data-transfer-export-name]").fill("giro-e2e");
  const [download] = await Promise.all([
    page.waitForEvent("download"),
    page.locator("[data-transfer-export]").click(),
  ]);
  expect(download.suggestedFilename()).toBe("giro-e2e.cifraexp");
  const stream = await download.createReadStream();
  const chunks: Buffer[] = [];
  for await (const chunk of stream) chunks.push(Buffer.from(chunk));
  const bytes = Buffer.concat(chunks);

  // Il file è un contenitore sigillato: intestazione in chiaro con i conteggi,
  // corpo cifrato che non contiene i nomi dei conti in chiaro.
  const info = header(bytes);
  expect(info.format).toBe("cifra-export");
  expect(info.version).toBe(1);
  expect(info.key_mode).toBe("passphrase");
  expect(info.sha256).toHaveLength(64);
  expect(total(info.counts)).toBe(sourceTotal);
  const sealedBody = bytes.subarray(13 + bytes.readUInt32LE(9));
  expect(sealedBody.toString("latin1")).not.toContain("Conto corrente");

  // 2. Anteprima nel secondo archivio, pulito: tutto è nuovo.
  const before = await engine(page.request, CLEAN);
  expect(total(before.archive)).toBe(0);
  const plan = await preview(page.request, bytes);
  expect(plan.empty).toBe(false);
  expect(plan.existing).toBe(0);
  expect(plan.new).toBe(sourceTotal);
  expect(plan.total).toBe(sourceTotal);

  // 3. Anteprima anche dalla pagina, sullo stesso file: la UI legge il pacchetto.
  await page.locator("[data-transfer-file]").setInputFiles({
    name: "giro-e2e.cifraexp",
    mimeType: "application/octet-stream",
    buffer: bytes,
  });
  await page.locator("[data-transfer-import-pass]").fill(PASS);
  await page.locator("[data-transfer-preview-button]").click();
  await expect(page.locator("[data-transfer-preview-card]")).toBeVisible();
  await expect(page.locator("[data-transfer-preview-summary]")).toBeVisible();

  // 4. Importazione vera nell'archivio pulito (via API: è lo stesso motore).
  const imported = await page.request.post(`${CLEAN}/api/archive/transfer/import`, {
    data: { as_of: AS_OF, content_base64: bytes.toString("base64"), passphrase: PASS },
  });
  expect(imported.ok()).toBe(true);
  const outcome = (await imported.json()) as { total_applied: number; plan: EnginePreview };
  expect(outcome.total_applied).toBe(plan.new);
  expect(outcome.plan.new).toBe(outcome.total_applied);

  // 5. I dati sono gli stessi: conteggi identici e stessa impronta del payload.
  const after = await engine(page.request, CLEAN);
  expect(after.archive.map((row) => `${row.key}=${row.count}`)).toEqual(
    source.archive.map((row) => `${row.key}=${row.count}`),
  );
  expect(await exportedSha(page.request)).toBe(info.sha256);
  const withJob = await engine(page.request, CLEAN);
  expect(withJob.exports).toHaveLength(1);

  // 6. Reimportare lo stesso pacchetto non aggiunge nulla: è idempotente.
  const again = await preview(page.request, bytes);
  expect(again.new).toBe(0);
  expect(again.existing).toBe(sourceTotal);
});

test("ARC-3: la pagina vuota dichiara il vuoto e i pacchetto senza elementi", async ({ page }) => {
  await page.goto(EMPTY_STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  const ready = page.locator('[data-transfer-ready="1"]');
  await ready.waitFor({ state: "visible" });
  await expect(ready).toHaveAttribute("data-transfer-archive-total", "0");
  await expect(ready).toHaveAttribute("data-transfer-exports", "0");
  await expect(page.locator("[data-transfer-exports-empty]")).toBeVisible();
  await expect(page.locator("[data-transfer-preview-empty]")).toHaveAttribute(
    "data-transfer-preview-empty",
    "1",
  );
  await expect(page.locator("[data-transfer-warning]").first()).toContainText("nulla da importare");
  await expect(page.locator("[data-transfer-apply]")).toBeDisabled();
});
