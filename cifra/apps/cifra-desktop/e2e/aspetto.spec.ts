import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--aspetto&theme=light&density=comfortable";

async function open(page: Page): Promise<void> {
  test.setTimeout(180_000);
  await page.goto(STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await page.locator('[data-appearance-ready="1"]').waitFor({ state: "visible" });
}

async function fresh(page: Page): Promise<void> {
  await open(page);
  await page.evaluate(() => window.localStorage.clear());
  await page.reload();
  await page.locator('[data-appearance-ready="1"]').waitFor({ state: "visible" });
}

test("IMP-5: le scelte cambiano la pagina e restano dopo il ricaricamento", async ({ page }) => {
  await fresh(page);
  // Predefiniti: data italiana, numeri italiani, testo normale.
  await expect(page.locator('[data-appearance-sample="date"]')).toHaveText("30/11/2026");
  await expect(page.locator('[data-appearance-sample="number"]')).toHaveText("1.234.567,89");
  expect(await page.evaluate(() => document.documentElement.dataset.textSize)).toBeUndefined();

  await page.locator('[data-appearance-option="dateStyle:iso"]').click();
  await expect(page.locator('[data-appearance-sample="date"]')).toHaveText("2026-11-30");
  expect(await page.evaluate(() => window.localStorage.getItem("cifra.dateStyle"))).toBe("iso");

  await page.locator('[data-appearance-option="numberStyle:en"]').click();
  await expect(page.locator('[data-appearance-sample="number"]')).toHaveText("1,234,567.89");
  await expect(page.locator('[data-appearance-sample="percent"]')).toHaveText("12.34 %");
  expect(await page.evaluate(() => window.localStorage.getItem("cifra.numberStyle"))).toBe("en");

  await page.locator('[data-appearance-option="textSize:large"]').click();
  expect(await page.evaluate(() => document.documentElement.dataset.textSize)).toBe("large");
  // La scala è applicata al corpo: le misure in px crescono davvero.
  expect(
    await page.evaluate(() => getComputedStyle(document.body).zoom || "1"),
  ).not.toBe("1");

  await page.reload();
  await page.locator('[data-appearance-ready="1"]').waitFor({ state: "visible" });
  await expect(page.locator('[data-appearance-sample="date"]')).toHaveText("2026-11-30");
  await expect(page.locator('[data-appearance-sample="number"]')).toHaveText("1,234,567.89");
  await expect(page.locator('[data-appearance-option="dateStyle:iso"]')).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  await expect(page.locator('[data-appearance-option="textSize:large"]')).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  expect(await page.evaluate(() => document.documentElement.dataset.textSize)).toBe("large");
});

test("IMP-5: tema e densità arrivano alla radice del documento", async ({ page }) => {
  await fresh(page);
  await page.locator('[data-appearance-option="theme:dark"]').click();
  expect(await page.evaluate(() => document.documentElement.dataset.theme)).toBe("dark");
  await page.locator('[data-appearance-option="density:compact"]').click();
  expect(await page.evaluate(() => document.documentElement.dataset.density)).toBe("compact");
  // La storia impone tema e densità dalla URL della matrice: la preferenza
  // salvata si verifica nel deposito locale, che è quello che la shell rilegge
  // all'avvio senza URL.
  expect(await page.evaluate(() => window.localStorage.getItem("cifra.theme"))).toBe("dark");
  expect(await page.evaluate(() => window.localStorage.getItem("cifra.density"))).toBe("compact");
});

test("IMP-5: nessun blocco grave in chiaro e in scuro", async ({ page }) => {
  for (const theme of ["light", "dark"]) {
    test.setTimeout(120_000);
    await page.goto(`/?mode=preview&story=schermate--aspetto&theme=${theme}&density=comfortable`);
    await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
    await page.locator('[data-appearance-ready="1"]').waitFor({ state: "visible" });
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
