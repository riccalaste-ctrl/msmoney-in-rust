import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";

import { allStories } from "./stories";

const themes = ["light", "dark"] as const;

// Banco sintetico del benchmark M1-06a: non è una schermata di prodotto e
// non entra nella matrice axe, che copre solo le storie in `allStories`.
const stressStory = "schermate--registro100k";

test("la copertura axe elenca tutte le storie Ladle", async ({ request }) => {
  const response = await request.get("/meta.json");
  expect(response.ok()).toBe(true);
  const meta = (await response.json()) as { stories: Record<string, unknown> };
  expect(Object.keys(meta.stories).filter((story) => story !== stressStory).sort()).toEqual(
    [...allStories].sort(),
  );
});

for (const story of allStories) {
  test(`${story} non ha violazioni axe serie o critiche`, async ({ page }) => {
    // Le storie che leggono il motore (Panoramica, Cronologia, Ricerca) sono le
    // più pesanti: due scansioni axe complete possono superare i 60 s quando la
    // matrice visiva occupa la CPU.
    test.setTimeout(120_000);
    await page.clock.install({ time: new Date("2026-12-03T12:00:00Z") });
    for (const theme of themes) {
      await page.goto(`/?story=${story}&theme=${theme}&mode=preview`);
      await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
      // L'overlay degli errori Vite non fa parte della storia e non deve
      // finire nella scansione axe né restare sopra il layout.
      await expect(page.locator("vite-error-overlay")).toHaveCount(0, { timeout: 5_000 });
      await page.evaluate(async () => {
        await document.fonts.ready;
      });
      await page.waitForTimeout(250);

      const results = await new AxeBuilder({ page }).analyze();
      const blocking = results.violations.filter(
        (violation) => violation.impact === "serious" || violation.impact === "critical",
      );
      expect(
        blocking,
        [
          `${story} (${theme}):`,
          ...blocking.map((violation) => `${violation.id}: ${violation.help} — ${violation.nodes.length} nodi`),
        ].join("\n"),
      ).toEqual([]);
    }
  });
}
