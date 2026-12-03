import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";

test("la story Card passa axe in chiaro e scuro", async ({ page }) => {
  for (const theme of ["light", "dark"] as const) {
    await page.goto(`/?story=componenti--card--base&theme=${theme}`);
    await expect(page.getByRole("heading", { name: "Budget" })).toBeVisible();

    const results = await new AxeBuilder({ page }).analyze();
    expect(
      results.violations,
      results.violations.map((v) => `${v.id}: ${v.help}`).join("\n"),
    ).toEqual([]);
  }
});
