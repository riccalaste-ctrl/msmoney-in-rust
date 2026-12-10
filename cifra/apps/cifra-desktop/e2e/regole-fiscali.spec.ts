import { expect, test, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--regole-in-vigore&theme=light&density=comfortable";
const CATALOGO_STORY =
  "/?mode=preview&story=schermate--regole-in-vigore-catalogo&theme=dark&density=comfortable";

async function open(page: Page, story: string): Promise<void> {
  test.setTimeout(180_000);
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await page.locator('[data-tax-rules-ready="1"]').waitFor({ state: "visible" });
}

test("FIS-7: il catalogo arriva dal motore con la fonte accanto a ogni numero", async ({ page }) => {
  await open(page, STORY);
  const panel = page.locator('[data-tax-rules-ready="1"]');

  await expect(panel).toHaveAttribute("data-tax-rules-total", "10");
  await expect(panel).toHaveAttribute("data-tax-rules-groups", "4");
  await expect(panel).toHaveAttribute("data-tax-rules-years", "2025,2026");

  // Quattro aree, tutte presenti anche quando una è corta.
  await expect(page.locator("[data-tax-rules-group]")).toHaveCount(4);
  await expect(page.locator("[data-tax-rules-group='crypto']")).toHaveAttribute(
    "data-tax-rules-group-rows",
    "1",
  );
  await expect(page.locator("[data-tax-rules-group='deductions']")).toHaveAttribute(
    "data-tax-rules-group-rows",
    "4",
  );

  // Il numero 2026 è il 33%, con la fonte ufficiale in pagina.
  await expect(page.locator("[data-tax-rule='Secondo scaglione al 33% per il 2026']")).toContainText(
    "13.700",
  );
  await expect(
    page.locator("[data-tax-rule-source^='Legge 30 dicembre 2025, n. 199 (Bilancio 2026)']"),
  ).toBeVisible();
  await expect(page.locator("[data-tax-rules-rule]")).toContainText("non sostituisce il commercialista");
  await expect(page.locator("[data-tax-rules-missing-line]").first()).toContainText(
    "non verificate",
  );
});

test("FIS-7: anche la storia su fixture mostra il catalogo completo", async ({ page }) => {
  await open(page, CATALOGO_STORY);
  await expect(page.locator('[data-tax-rules-ready="1"]')).toHaveAttribute("data-tax-rules-total", "10");
  await expect(page.locator("[data-tax-rule]")).toHaveCount(10);
  await expect(page.locator("[data-tax-rules-count]")).toContainText("10 regole");
});
