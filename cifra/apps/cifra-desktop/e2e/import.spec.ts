import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Locator, type Page } from "@playwright/test";

test.describe.configure({ mode: "serial" });

const STORY = "/?mode=preview&story=schermate--importazione&theme=light&density=comfortable";

async function openImport(page: Page, installClock = true) {
  if (installClock) {
    await page.clock.install({ time: new Date("2026-12-03T12:00:00Z") });
  }
  await page.goto(STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await page.evaluate(async () => {
    await document.fonts.ready;
  });
  await expect(page.getByRole("heading", { name: "Importa un estratto conto" })).toBeVisible();
  await waitForEngineBundle(page);
}

/** La storia parte dal bundle demo e poi adotta quello del motore Rust. */
async function waitForEngineBundle(page: Page) {
  const response = await page.request.get("/api/bundle");
  expect(response.ok()).toBe(true);
  const bundle = (await response.json()) as {
    accounts: { id: string; name: string }[];
  };
  const account = bundle.accounts.find((entry) => entry.name === "Conto corrente");
  expect(account).toBeDefined();
  await expect(page.getByLabel("Conto di destinazione")).toHaveValue(account!.id);
}

function card(page: Page, title: string): Locator {
  // Il template a procedura contiene le carte: si cercano i pannelli veri,
  // non ogni `section` che si trova ad avere quel titolo dentro.
  return page
    .locator("section.panel")
    .filter({ has: page.getByRole("heading", { name: title }) });
}

function stat(cardLocator: Locator, label: string): Locator {
  return cardLocator.getByText(label, { exact: true }).locator("..");
}

async function loadSample(page: Page, button: string, heading: string) {
  await page.getByRole("button", { name: button }).click();
  await expect(page.getByRole("heading", { name: heading })).toBeVisible({
    timeout: 20_000,
  });
}

function loadCsvSample(page: Page) {
  return loadSample(page, "Carica l'estratto di esempio", "Mappatura delle colonne");
}

async function expectNoBlockingAxe(page: Page) {
  const results = await new AxeBuilder({ page }).analyze();
  const blocking = results.violations.filter(
    (violation) => violation.impact === "serious" || violation.impact === "critical",
  );
  expect(
    blocking,
    blocking
      .map((violation) => `${violation.id}: ${violation.help} — ${violation.nodes.length} nodi`)
      .join("\n"),
  ).toEqual([]);
}

async function entryCount(page: Page): Promise<number> {
  const response = await page.request.get("/api/bundle");
  expect(response.ok()).toBe(true);
  const bundle = (await response.json()) as { state: { entries: number } };
  return bundle.state.entries;
}

test("M1-08: profilo banca, anteprima, conferma e undo dell'import CSV", async ({ page }) => {
  test.setTimeout(180_000);
  await openImport(page);

  const baselineEntries = await entryCount(page);

  await loadCsvSample(page);
  const mappingCard = card(page, "Mappatura delle colonne");
  const previewCard = card(page, "Movimenti da importare");

  await expect(stat(previewCard, "righe individuate")).toContainText("10");
  await expect(stat(previewCard, "Nuovi")).toContainText("9");
  await expect(stat(previewCard, "Duplicati")).toContainText("0");
  await expect(stat(previewCard, "Scartati")).toContainText("1");
  await expect(stat(previewCard, "Entrate del file")).toContainText("2.150,00");
  await expect(stat(previewCard, "Uscite del file")).toContainText("1.182,80");
  await expect(stat(previewCard, "Saldo del file")).toContainText("967,20");
  await expect(previewCard.getByRole("table", { name: "Righe scartate" })).toContainText(
    "Riga illeggibile",
  );
  await expectNoBlockingAxe(page);

  // La mappatura è modificabile e l'anteprima resta sporca finché non si ricalcola.
  const commitButton = page.getByRole("button", { name: "Importa 9 movimenti" });
  await expect(commitButton).toBeEnabled();
  await mappingCard.getByLabel("Inverti i segni").check();
  await expect(commitButton).toBeDisabled();
  await mappingCard.getByRole("button", { name: "Ricalcola anteprima" }).click();
  await expect(commitButton).toBeEnabled();
  await expect(stat(previewCard, "Entrate del file")).toContainText("1.182,80");
  await expect(stat(previewCard, "Uscite del file")).toContainText("-2.150,00");
  await mappingCard.getByLabel("Inverti i segni").uncheck();
  await mappingCard.getByRole("button", { name: "Ricalcola anteprima" }).click();
  await expect(stat(previewCard, "Entrate del file")).toContainText("2.150,00");
  await expect(stat(previewCard, "Uscite del file")).toContainText("1.182,80");

  await mappingCard.getByLabel("Nome del profilo").fill("Banca E2E");
  await commitButton.click();

  const doneCard = card(page, "Import completato");
  await expect(doneCard).toBeVisible({ timeout: 20_000 });
  await expect(doneCard.locator("dd").nth(0)).toHaveText("9");
  await expect(doneCard.locator("dd").nth(1)).toHaveText("0");
  await expect(doneCard.locator("dd").nth(2)).toHaveText("1");
  await expect.poll(() => entryCount(page)).toBe(baselineEntries + 9);

  const batchesCard = card(page, "Batch di import");
  await expect(batchesCard).toContainText("estratto-novembre-2026.csv");
  await expect(batchesCard).toContainText("Confermato");
  await expectNoBlockingAxe(page);

  // Il secondo passaggio ritrova il profilo salvato e non duplica nulla.
  await openImport(page, false);
  await loadCsvSample(page);
  const reusedPreview = card(page, "Movimenti da importare");
  await expect(page.getByText("Profilo applicato")).toBeVisible();
  await expect(page.getByText("Banca E2E", { exact: true })).toBeVisible();
  await expect(stat(reusedPreview, "Nuovi")).toContainText("0");
  await expect(stat(reusedPreview, "Duplicati")).toContainText("9");
  await expect(page.getByRole("button", { name: "Conferma: nessun nuovo movimento" })).toBeVisible();

  // L'undo in blocco riporta registro, saldi e batch allo stato precedente.
  const reusedBatches = card(page, "Batch di import");
  await reusedBatches.getByRole("button", { name: "Annulla batch" }).first().click();
  await expect(page.getByRole("status")).toContainText("9 movimenti rimossi");
  await expect(reusedBatches).toContainText("Annullato");
  await expect(page.getByRole("heading", { name: "Mappatura delle colonne" })).toHaveCount(0);
  await expect.poll(() => entryCount(page)).toBe(baselineEntries);
});

test("M1-08: import QIF e OFX con anteprima, commit e undo", async ({ page }) => {
  test.setTimeout(180_000);
  await openImport(page);
  const baselineEntries = await entryCount(page);

  await loadSample(page, "Carica un esempio QIF", "Mappatura del formato");
  const qifPreview = card(page, "Movimenti da importare");
  await expect(stat(qifPreview, "righe individuate")).toContainText("4");
  await expect(stat(qifPreview, "Nuovi")).toContainText("3");
  await expect(stat(qifPreview, "Duplicati")).toContainText("0");
  await expect(stat(qifPreview, "Scartati")).toContainText("1");
  await expect(stat(qifPreview, "Entrate del file")).toContainText("1.250,00");
  await expect(stat(qifPreview, "Uscite del file")).toContainText("25,70");
  await expectNoBlockingAxe(page);
  await page.getByRole("button", { name: "Importa 3 movimenti" }).click();

  let doneCard = card(page, "Import completato");
  await expect(doneCard).toBeVisible({ timeout: 20_000 });
  await expect(doneCard.locator("dd").nth(0)).toHaveText("3");
  await expect.poll(() => entryCount(page)).toBe(baselineEntries + 3);
  await doneCard.getByRole("button", { name: "Annulla questo import" }).click();
  await expect(page.getByRole("status")).toContainText("3 movimenti rimossi");
  await expect.poll(() => entryCount(page)).toBe(baselineEntries);

  await loadSample(page, "Carica un esempio OFX", "Mappatura del formato");
  const ofxPreview = card(page, "Movimenti da importare");
  await expect(stat(ofxPreview, "righe individuate")).toContainText("3");
  await expect(stat(ofxPreview, "Nuovi")).toContainText("2");
  await expect(stat(ofxPreview, "Duplicati")).toContainText("0");
  await expect(stat(ofxPreview, "Scartati")).toContainText("1");
  await expect(stat(ofxPreview, "Entrate del file")).toContainText("350,00");
  await expect(stat(ofxPreview, "Uscite del file")).toContainText("23,00");
  await expectNoBlockingAxe(page);
  await page.getByRole("button", { name: "Importa 2 movimenti" }).click();

  doneCard = card(page, "Import completato");
  await expect(doneCard).toBeVisible({ timeout: 20_000 });
  await expect(doneCard.locator("dd").nth(0)).toHaveText("2");
  await expect.poll(() => entryCount(page)).toBe(baselineEntries + 2);
  await doneCard.getByRole("button", { name: "Annulla questo import" }).click();
  await expect(page.getByRole("status")).toContainText("2 movimenti rimossi");
  await expect.poll(() => entryCount(page)).toBe(baselineEntries);
});

test("CNT-4: i numeri dell'anteprima sono quelli del motore", async ({ page }) => {
  test.setTimeout(180_000);
  await openImport(page);
  await loadCsvSample(page);
  const previewCard = card(page, "Movimenti da importare");

  const csv = await (await page.request.get("/esempi/estratto-novembre-2026.csv")).text();
  const bundle = (await (await page.request.get("/api/bundle")).json()) as {
    accounts: { id: string; name: string }[];
  };
  const account = bundle.accounts.find((entry) => entry.name === "Conto corrente");
  expect(account).toBeDefined();
  const response = await page.request.post("/api/import/preview", {
    data: {
      account_id: account!.id,
      file_name: "estratto-novembre-2026.csv",
      content: csv,
      mapping: null,
    },
  });
  expect(response.ok()).toBe(true);
  const engine = (await response.json()) as {
    row_count: number;
    new_count: number;
    duplicate_count: number;
    rejected_count: number;
    totals: { income: { text: string }; expenses: { text: string }; balance: { text: string } };
  };

  // Stessi numeri del motore, non solo «nessun errore».
  await expect(stat(previewCard, "righe individuate")).toContainText(String(engine.row_count));
  await expect(stat(previewCard, "Nuovi")).toContainText(String(engine.new_count));
  await expect(stat(previewCard, "Duplicati")).toContainText(String(engine.duplicate_count));
  await expect(stat(previewCard, "Scartati")).toContainText(String(engine.rejected_count));
  await expect(stat(previewCard, "Entrate del file")).toContainText(engine.totals.income.text);
  await expect(stat(previewCard, "Uscite del file")).toContainText(engine.totals.expenses.text);
  await expect(stat(previewCard, "Saldo del file")).toContainText(engine.totals.balance.text);
});
