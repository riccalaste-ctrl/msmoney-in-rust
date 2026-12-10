import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--scorciatoie&theme=light&density=comfortable";

async function fresh(page: Page): Promise<void> {
  test.setTimeout(180_000);
  await page.goto(STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await page.evaluate(() => window.localStorage.clear());
  await page.reload();
  await page.locator('[data-shortcut-status="1"]').waitFor({ state: "visible" });
}

test("IMP-6: la tavola mostra i tasti in uso e lo stato", async ({ page }) => {
  await fresh(page);
  await expect(page.locator('[data-shortcut-row="palette"]')).toContainText("Ctrl+K");
  await expect(page.locator('[data-shortcut-row="privacy"]')).toContainText("Ctrl+Shift+P");
  await expect(page.locator('[data-shortcut-combo="theme"]')).toHaveText("Ctrl+Shift+T");
  await expect(page.locator('[data-shortcut-status="1"]')).toContainText(
    "4 scorciatoie attive, 0 personalizzate.",
  );
});

test("IMP-6: un tasto modificato vale subito e resta dopo il ricaricamento", async ({ page }) => {
  await fresh(page);
  await page.locator('[data-shortcut-edit="theme"]').click();
  await expect(page.locator('[data-shortcut-edit="theme"]')).toContainText("Premi i tasti…");
  await page.keyboard.press("Control+Shift+Y");
  await expect(page.locator('[data-shortcut-combo="theme"]')).toHaveText("Ctrl+Shift+Y");
  await expect(page.locator('[data-shortcut-status="1"]')).toContainText("1 personalizzate.");

  const saved = await page.evaluate(() => window.localStorage.getItem("cifra.shortcuts"));
  expect(saved).toContain("Ctrl+Shift+Y");

  await page.reload();
  await page.locator('[data-shortcut-status="1"]').waitFor({ state: "visible" });
  await expect(page.locator('[data-shortcut-combo="theme"]')).toHaveText("Ctrl+Shift+Y");

  // Il tasto nuovo comanda davvero: cambia il tema della shell.
  const before = await page.evaluate(() => document.documentElement.dataset.theme);
  await page.keyboard.press("Control+Shift+Y");
  await expect
    .poll(async () => page.evaluate(() => document.documentElement.dataset.theme))
    .not.toBe(before);
});

test("IMP-6: due azioni con gli stessi tasti vengono rifiutate", async ({ page }) => {
  await fresh(page);
  await page.locator('[data-shortcut-edit="privacy"]').click();
  await page.keyboard.press("Control+K");
  await expect(page.locator('[data-shortcut-error="1"]')).toContainText("usano gli stessi tasti");
  await expect(page.locator('[data-shortcut-combo="privacy"]')).toHaveText("Ctrl+Shift+P");
});

test("IMP-6: il ripristino riporta i tasti predefiniti", async ({ page }) => {
  await fresh(page);
  await page.locator('[data-shortcut-edit="density"]').click();
  await page.keyboard.press("Control+Alt+M");
  await expect(page.locator('[data-shortcut-combo="density"]')).toHaveText("Ctrl+Alt+M");
  await page.locator('[data-shortcut-reset="1"]').click();
  await expect(page.locator('[data-shortcut-combo="density"]')).toHaveText("Ctrl+Shift+D");
  await expect(page.locator('[data-shortcut-status="1"]')).toContainText("0 personalizzate.");
});

test("IMP-6: nessun blocco grave in chiaro e in scuro", async ({ page }) => {
  for (const theme of ["light", "dark"]) {
    test.setTimeout(120_000);
    await page.goto(`/?mode=preview&story=schermate--scorciatoie&theme=${theme}&density=comfortable`);
    await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
    await page.locator('[data-shortcut-status="1"]').waitFor({ state: "visible" });
    await page.evaluate(async () => {
      await document.fonts.ready;
    });
    const results = await new AxeBuilder({ page }).analyze();
    const blocking = results.violations.filter(
      (violation) => violation.impact === "serious" || violation.impact === "critical",
    );
    expect(
      blocking,
      `${theme}: ${blocking.map((violation) => `${violation.id}: ${violation.help}`).join(" | ")}`,
    ).toEqual([]);
  }
});
