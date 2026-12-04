import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";

test("la story Card passa axe in chiaro e scuro", async ({ page }) => {
  test.setTimeout(60_000);
  for (const theme of ["light", "dark"] as const) {
    await page.goto(`/?story=componenti--card--base&theme=${theme}`);
    await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
    await expect(page.getByRole("heading", { name: "Budget" })).toBeVisible();
    await expect(page.locator("vite-error-overlay")).toHaveCount(0, { timeout: 5_000 });
    await page.evaluate(async () => {
      await document.fonts.ready;
    });

    const results = await new AxeBuilder({ page }).analyze();
    expect(
      results.violations,
      results.violations.map((v) => `${v.id}: ${v.help}`).join("\n"),
    ).toEqual([]);
  }
});
