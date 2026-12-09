import { readFileSync } from "node:fs";
import { expect, test, type Page } from "@playwright/test";
import type { DemoBundle } from "../src/bindings.specta";

const demo = JSON.parse(
  readFileSync(new URL("../src/demo/demo.json", import.meta.url), "utf8"),
) as DemoBundle;

test.describe.configure({ mode: "serial" });

const BASE = "/?mode=preview";

async function openStory(page: Page, story: string) {
  await page.clock.install({ time: new Date("2026-12-03T12:00:00Z") });
  await page.goto(`${BASE}&story=${story}&theme=light&density=comfortable`);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await page.evaluate(async () => {
    await document.fonts.ready;
  });
}

/** Porta il focus sulla griglia usando soltanto Tab, come farebbe un utente. */
async function focusGrid(page: Page) {
  for (let index = 0; index < 120; index += 1) {
    await page.keyboard.press("Tab");
    const onGrid = await page.evaluate(
      () => document.activeElement?.hasAttribute("data-ledger-scroll") ?? false,
    );
    if (onGrid) return;
  }
  throw new Error("La griglia del Registro non è raggiungibile con Tab");
}

function activeRow(page: Page): Promise<string | null> {
  return page
    .locator("[data-ledger-scroll]")
    .getAttribute("data-active-row");
}

async function tabTo(page: Page, selector: string, root = page) {
  const target = root.locator(selector).first();
  for (let index = 0; index < 12; index += 1) {
    if (await target.evaluate((element) => element === document.activeElement)) return target;
    await page.keyboard.press("Tab");
  }
  throw new Error(`Campo non raggiunto con Tab: ${selector}`);
}

async function renderedRows(page: Page): Promise<number> {
  return page.locator("[data-ledger-row]").count();
}

test("M1-06a: 100k righe virtualizzate e navigabili da tastiera", async ({ page }) => {
  test.setTimeout(180_000);
  await openStory(page, "schermate--registro100k");

  await expect(page.getByText("100.000 movimenti")).toBeVisible({ timeout: 30_000 });
  expect(await renderedRows(page)).toBeLessThan(1500);

  await focusGrid(page);
  await page.keyboard.press("End");
  await expect.poll(() => activeRow(page), { timeout: 10_000 }).toBe("99999");
  expect(await renderedRows(page)).toBeLessThan(1500);

  await page.keyboard.press("Home");
  await expect.poll(() => activeRow(page), { timeout: 10_000 }).toBe("0");

  // Pagina giù deve coprire la finestra visibile: la soglia si misura sulla
  // griglia reale, non su un numero fisso legato al vecchio layout.
  const visibleRows = await page.evaluate(() => {
    const element = document.querySelector("[data-ledger-scroll]");
    return element ? Math.floor(element.clientHeight / 36) : 0;
  });
  expect(visibleRows).toBeGreaterThan(2);
  await page.keyboard.press("PageDown");
  await expect
    .poll(async () => Number(await activeRow(page)) || 0)
    .toBeGreaterThanOrEqual(Math.max(2, visibleRows - 2));
  await page.keyboard.press("PageUp");
  await expect.poll(() => activeRow(page), { timeout: 10_000 }).toBe("0");

  await page.keyboard.press("ArrowDown");
  await expect.poll(() => activeRow(page), { timeout: 10_000 }).toBe("1");
  await page.keyboard.press("ArrowUp");
  await expect.poll(() => activeRow(page), { timeout: 10_000 }).toBe("0");

  // F2 apre l'editor in linea; Esc lo annulla senza toccare l'archivio.
  await page.keyboard.press("F2");
  await expect(page.locator('input[aria-label="Data"]').first()).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(page.locator('input[aria-label="Data"]')).toHaveCount(0);
});

test("M1-06b: modifica in linea, nuova riga, undo/redo e duplicazione da tastiera", async ({
  page,
}) => {
  test.setTimeout(180_000);
  await openStory(page, "schermate--registro");

  await focusGrid(page);
  // La griglia dichiara la riga attiva solo dopo il primo render con il focus:
  // senza questa attesa F2 può arrivare prima che il cursore sia esposto.
  await expect(page.locator("[data-ledger-scroll]")).toHaveAttribute(
    "data-active-row",
    "0",
  );
  const payee = page.locator("#ledger-row-0 td").nth(1);
  const original = (await payee.textContent())?.trim() ?? "";

  await page.keyboard.press("F2");
  await expect(page.locator('input[aria-label="Data"]').first()).toBeFocused();
  const payeeInput = await tabTo(page, 'input[aria-label="Beneficiario"]');
  await expect(payeeInput).toBeFocused();
  await payeeInput.fill("M1-06 e2e");
  await page.keyboard.press("Enter");

  await expect(page.getByText("Movimento aggiornato.")).toBeVisible({ timeout: 15_000 });
  await expect(page.locator("#ledger-row-0 td").nth(1)).toContainText("M1-06 e2e");

  // Ctrl+Z annulla davvero sul motore Rust, Ctrl+Y ripristina.
  await focusGrid(page);
  await page.keyboard.press("Control+z");
  await expect(page.getByText("Movimento annullato.")).toBeVisible({ timeout: 15_000 });
  await expect(page.locator("#ledger-row-0 td").nth(1)).not.toContainText("M1-06 e2e");
  await focusGrid(page);
  await page.keyboard.press("Control+y");
  await expect(page.getByText("Movimento ripristinato.")).toBeVisible({ timeout: 15_000 });
  await expect(page.locator("#ledger-row-0 td").nth(1)).toContainText("M1-06 e2e");

  // Ctrl+D crea una copia, poi l'undo riporta il registro allo stato precedente.
  await focusGrid(page);
  await page.keyboard.press("Control+d");
  await expect(page.getByText("Movimento duplicato.")).toBeVisible({ timeout: 15_000 });
  await focusGrid(page);
  await page.keyboard.press("Control+z");
  await expect(page.getByText("Movimento annullato.")).toBeVisible({ timeout: 15_000 });

  // Ctrl+Invio salva la riga e apre subito una nuova riga vuota; Invio la crea.
  await focusGrid(page);
  await page.keyboard.press("F2");
  await expect(page.locator('input[aria-label="Data"]').first()).toBeFocused();
  await page.keyboard.press("Control+Enter");
  const draftRow = page.locator("tr[data-draft]");
  await expect(draftRow).toBeVisible({ timeout: 15_000 });
  await expect(draftRow.locator('input[aria-label="Data"]')).toBeFocused();
  await tabTo(page, 'input[aria-label="Beneficiario"]', draftRow);
  await page.keyboard.type("M1-06 nuovo");
  await tabTo(page, 'input[aria-label="Descrizione"]', draftRow);
  await page.keyboard.type("riga di prova");
  await tabTo(page, 'input[aria-label="Importo"]', draftRow);
  await page.keyboard.type("12,34");
  await page.keyboard.press("Enter");

  await expect(page.getByText("Movimento creato.")).toBeVisible({ timeout: 15_000 });
  await focusGrid(page);
  await page.keyboard.press("Control+z");
  await expect(page.getByText("Movimento annullato.")).toBeVisible({ timeout: 15_000 });

  // Riporta anche la modifica iniziale allo stato originale.
  await focusGrid(page);
  await page.keyboard.press("Control+z");
  await expect(page.getByText("Movimento annullato.")).toBeVisible({ timeout: 15_000 });
  await focusGrid(page);
  await page.keyboard.press("Control+z");
  await expect
    .poll(async () => (await page.locator("#ledger-row-0 td").nth(1).textContent())?.trim())
    .toBe(original || "—");
});

test("M3-01: il trasferimento parziale dalla UI invia la quantità e lascia vuoto il totale", async ({
  page,
}) => {
  test.setTimeout(180_000);
  const bundle = structuredClone(demo);
  const second = structuredClone(
    bundle.accounts.find((account) => account.kind === "security")!,
  );
  second.id = "e2e-security-destination";
  second.name = "Conto titoli destinazione";
  bundle.accounts.push(second);

  await page.route("**/api/bundle", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(bundle),
    }),
  );
  let submitted: Record<string, unknown> | null = null;
  await page.route("**/api/securities/operation", async (route) => {
    submitted = route.request().postDataJSON() as Record<string, unknown>;
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(bundle),
    });
  });

  await openStory(page, "schermate--operazioni");
  // Il modulo di registrazione vive nel pannello a fisarmonica della pagina.
  await page.locator("[data-operations-register] > summary").click();
  await page.getByLabel("Tipo di operazione").selectOption("transfer");
  const transferQuantity = page.getByLabel(/Quantità da trasferire/);
  await expect(transferQuantity).toBeVisible();
  await expect(transferQuantity).not.toHaveAttribute("required");
  await transferQuantity.fill("2,5");
  await page.getByRole("button", { name: "Registra operazione" }).click();

  await expect(page.getByText("Operazione registrata.")).toBeVisible({ timeout: 15_000 });
  expect(submitted).toMatchObject({
    kind: "transfer",
    quantity: "2.5",
    destination_account_id: "e2e-security-destination",
  });

  // Con il campo vuoto il payload usa null: il motore trasferisce l'intera
  // posizione, mentre «2,5» è il caso parziale.
  await transferQuantity.fill("");
  await page.getByRole("button", { name: "Registra operazione" }).click();
  await expect.poll(() => submitted?.quantity).toBeNull();
});

test("M1-07: split, calcolo in linea, autocomplete e filtri salvabili", async ({ page }) => {
  test.setTimeout(180_000);
  await openStory(page, "schermate--registro");

  const newEntry = page.getByRole("button", { name: "Nuovo movimento" });
  await newEntry.click();
  let draft = page.locator("tr[data-draft]");
  await expect(draft).toBeVisible();

  // Autocomplete categoria/beneficiario dallo storico, senza testi hardcoded.
  await expect(draft.locator('input[aria-label="Categoria"]')).toHaveAttribute(
    "list",
    "ledger-categories",
  );
  await expect(draft.locator('input[aria-label="Beneficiario"]')).toHaveAttribute(
    "list",
    "ledger-payees",
  );
  expect(await page.locator("#ledger-categories option").count()).toBeGreaterThan(5);
  expect(await page.locator("#ledger-payees option").count()).toBeGreaterThan(0);

  await draft.locator('input[aria-label="Beneficiario"]').fill("M1-07 split");
  await draft.locator('input[aria-label="Importo"]').fill("-42,00");
  await draft.getByRole("button", { name: "Dividi" }).click();
  const splitEditor = page.locator("tr[data-split-editor]");
  await expect(splitEditor).toBeVisible();
  const splitCategories = splitEditor.locator('input[aria-label^="Categoria quota"]');
  const splitAmounts = splitEditor.locator('input[aria-label^="Importo quota"]');
  await splitCategories.nth(0).fill("Spesa alimentare");
  await splitAmounts.nth(0).fill("-12,00");
  await splitCategories.nth(1).fill("Trasporti");
  await splitAmounts.nth(1).fill("-30,00");
  await expect(splitEditor.getByRole("status")).toContainText("Differenza: 0");
  await splitAmounts.nth(1).press("Enter");

  await expect(page.getByText("Movimento creato.")).toBeVisible({ timeout: 15_000 });
  const splitRow = page.locator("[data-ledger-row]").filter({ hasText: "M1-07 split" }).first();
  await expect(splitRow).toBeVisible();
  await expect(splitRow.locator("td").nth(2)).toContainText("+1");

  // Il calcolo in linea è eseguito dal motore Rust, non da JS.
  await newEntry.click();
  draft = page.locator("tr[data-draft]");
  await draft.locator('input[aria-label="Beneficiario"]').fill("M1-07 calcolo");
  await draft.locator('input[aria-label="Importo"]').fill("=10+2,34");
  await draft.locator('input[aria-label="Importo"]').press("Enter");
  await expect(page.getByText("Movimento creato.")).toBeVisible({ timeout: 15_000 });
  const calcRow = page.locator("[data-ledger-row]").filter({ hasText: "M1-07 calcolo" }).first();
  await expect(calcRow).toContainText("12,34");

  // Riporta subito l'archivio e2e allo stato iniziale: gli altri test
  // Playwright condividono lo stesso dev server e non devono vedere le righe.
  await focusGrid(page);
  await page.keyboard.press("Control+z");
  await expect(page.getByText("Movimento annullato.")).toBeVisible({ timeout: 15_000 });
  await focusGrid(page);
  await page.keyboard.press("Control+z");
  await expect(page.getByText("Movimento annullato.")).toBeVisible({ timeout: 15_000 });
  await expect(page.locator("[data-ledger-row]").filter({ hasText: "M1-07 split" })).toHaveCount(0);
  await expect(page.locator("[data-ledger-row]").filter({ hasText: "M1-07 calcolo" })).toHaveCount(0);

  // Filtro per categoria e salvataggio con nome; resta dopo il reload.
  await page.getByLabel("Categoria", { exact: true }).selectOption("Spesa alimentare");
  const visibleCategories = page.locator("[data-ledger-row] td:nth-child(3)");
  await expect
    .poll(async () => {
      const texts = await visibleCategories.allTextContents();
      return texts.length > 0 && texts.every((text) => text.includes("Spesa alimentare"));
    })
    .toBe(true);

  await page.getByLabel("Nome del filtro").fill("M1-07 filtro");
  await page.getByRole("button", { name: "Salva filtro" }).click();
  await expect(page.getByText("Filtro salvato.")).toBeVisible({ timeout: 15_000 });

  await page.reload();
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  const savedFilter = page.getByLabel("Filtro salvato");
  await expect(savedFilter.locator("option", { hasText: "M1-07 filtro" })).toHaveCount(1);
  await savedFilter.selectOption({ label: "M1-07 filtro" });
  await expect
    .poll(async () => {
      const texts = await page
        .locator("[data-ledger-row] td:nth-child(3)")
        .allTextContents();
      return texts.length > 0 && texts.every((text) => text.includes("Spesa alimentare"));
    })
    .toBe(true);

  await page.getByRole("button", { name: "Elimina filtro" }).click();
  await expect(page.getByText("Filtro eliminato.")).toBeVisible({ timeout: 15_000 });
  await expect(savedFilter.locator("option", { hasText: "M1-07 filtro" })).toHaveCount(0);
});

const ENGINE = "http://127.0.0.1:8787";

/** Chiede al motore la somma degli stessi posting e restituisce il testo mostrabile. */
async function engineTotal(
  request: import("@playwright/test").APIRequestContext,
  postingIds: string[],
): Promise<{ count: number; text: string }> {
  const response = await request.post(`${ENGINE}/api/ledger/selection`, {
    data: { posting_ids: postingIds },
  });
  expect(response.ok()).toBeTruthy();
  const selection = await response.json();
  expect(selection.count).toBe(postingIds.length);
  return {
    count: selection.count,
    text: selection.totals.length > 0
      ? selection.totals.map((total: { text: string }) => total.text).join(" · ")
      : "—",
  };
}

test("CNT-2: selezione multipla e somma calcolata dal motore", async ({ page, request }) => {
  test.setTimeout(180_000);
  // La pagina mostra prima i dati dimostrativi e poi quelli dell'archivio:
  // il test deve lavorare sulle righe del motore, non su quelle di partenza.
  const bundleReady = page.waitForResponse("**/api/bundle");
  await openStory(page, "schermate--registro");
  await bundleReady;
  // Due frame perché la sostituzione del bundle arrivi al DOM.
  await page.evaluate(
    () => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))),
  );

  const rows = page.locator("[data-ledger-row]");
  await expect(rows.first()).toBeVisible({ timeout: 30_000 });

  // Clic, Ctrl+clic e Shift+clic: il clic sceglie una riga, Ctrl la aggiunge,
  // Shift estende dall'ancora l'intervallo (2, 3, 4).
  await rows.nth(0).click();
  await rows.nth(2).click({ modifiers: ["Control"] });
  await rows.nth(4).click({ modifiers: ["Shift"] });
  const count = page.locator("[data-selection-count]");
  await expect(count).toHaveAttribute("data-selection-count", "3");

  const selectedIds = await page.evaluate(() =>
    [...document.querySelectorAll("[data-ledger-row][data-selected='true']")]
      .map((row) => row.getAttribute("data-posting-id"))
      .filter((id): id is string => Boolean(id)),
  );
  expect(selectedIds).toHaveLength(3);

  // Il numero mostrato è il risultato del comando del motore, non di una somma JS.
  const expected = await engineTotal(request, selectedIds);
  await expect(page.locator("[data-selection-total]")).toHaveAttribute(
    "data-selection-total",
    expected.text,
  );

  // Tastiera, da selezione vuota: Spazio prende la riga attiva, Shift+frecce
  // estende, Ctrl+A prende tutto quello che la griglia ha in finestra.
  await page.keyboard.press("Escape");
  await expect(count).toHaveAttribute("data-selection-count", "0");
  await focusGrid(page);
  await page.keyboard.press(" ");
  await expect(count).toHaveAttribute("data-selection-count", "1");
  await page.keyboard.press("Shift+ArrowDown");
  await expect(count).toHaveAttribute("data-selection-count", "2");
  await page.keyboard.press("Control+a");
  const rendered = await rows.count();
  await expect
    .poll(async () => Number(await count.getAttribute("data-selection-count")))
    .toBe(rendered);
  const allIds = await page.evaluate(() =>
    [...document.querySelectorAll("[data-ledger-row]")]
      .map((row) => row.getAttribute("data-posting-id"))
      .filter((id): id is string => Boolean(id)),
  );
  const allExpected = await engineTotal(request, allIds);
  await expect(page.locator("[data-selection-total]")).toHaveAttribute(
    "data-selection-total",
    allExpected.text,
  );

  await page.keyboard.press("Escape");
  await expect(count).toHaveAttribute("data-selection-count", "0");
  await expect(page.getByText("Nessun movimento selezionato")).toBeVisible();

  // Filtro per conto e ricerca: riducono davvero le righe mostrate.
  const accountCells = page.locator("[data-ledger-row] td:nth-child(5)");
  const accountName = (await accountCells.first().textContent())?.trim() ?? "";
  await page.getByLabel("Conto", { exact: true }).selectOption({ label: accountName });
  await expect
    .poll(async () => {
      const texts = await accountCells.allTextContents();
      return texts.length > 0 && texts.every((text) => text.trim() === accountName);
    })
    .toBe(true);

  const beforeSearch = await rows.count();
  await page.getByLabel("Cerca per descrizione, categoria o beneficiario").fill("Stipendio");
  await expect.poll(async () => rows.count()).toBeLessThan(beforeSearch);
  expect(await rows.count()).toBeGreaterThan(0);
});
