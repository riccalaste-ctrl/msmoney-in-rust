import { expect, test, type Page } from "@playwright/test";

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

  await page.keyboard.press("PageDown");
  await expect.poll(async () => Number(await activeRow(page)) || 0).toBeGreaterThan(5);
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
