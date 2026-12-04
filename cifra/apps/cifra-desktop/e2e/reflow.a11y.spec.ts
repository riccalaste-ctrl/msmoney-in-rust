import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";

import { screenStories } from "./stories";

// 1366×768 al 200% equivale a un viewport CSS di 683×384: è la condizione in
// cui il reflow deve restare a una sola colonna senza scorrimento orizzontale
// della pagina (le tabelle possono scorrere dentro la propria regione).
const ZOOMED = { width: 683, height: 384 };

for (const story of screenStories) {
  test(`M5-04: ${story} resta usabile al 200%`, async ({ page }) => {
    test.setTimeout(60_000);
    await page.clock.install({ time: new Date("2026-12-03T12:00:00Z") });
    await page.setViewportSize(ZOOMED);
    await page.goto(`/?mode=preview&story=${story}&theme=light&density=comfortable`);
    await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
    await expect(page.locator("vite-error-overlay")).toHaveCount(0);
    await page.evaluate(async () => {
      await document.fonts.ready;
    });

    const overflow = await page.evaluate(() => {
      const root = document.documentElement;
      window.scrollTo(10_000, 0);
      const scrolled = window.scrollX;
      window.scrollTo(0, 0);
      const offenders = [...document.querySelectorAll<HTMLElement>("body *")]
        .filter((element) => {
          if (element.closest('[role="region"]')) return false;
          const style = getComputedStyle(element);
          if (style.position === "fixed" || style.display === "none") return false;
          return element.getBoundingClientRect().right > root.clientWidth + 1;
        })
        .slice(0, 8)
        .map((element) => {
          const rect = element.getBoundingClientRect();
          return `${element.tagName.toLowerCase()}.${element.className.toString().slice(0, 80)} right=${Math.round(rect.right)}`;
        });
      return { clientWidth: root.clientWidth, scrolled, offenders };
    });
    expect(overflow.clientWidth).toBeLessThanOrEqual(683);
    expect(
      overflow.scrolled,
      `la pagina scorre in orizzontale: ${overflow.offenders.join(" | ")}`,
    ).toBe(0);

    const results = await new AxeBuilder({ page }).analyze();
    const blocking = results.violations.filter(
      (violation) => violation.impact === "serious" || violation.impact === "critical",
    );
    expect(
      blocking,
      blocking.map((violation) => `${violation.id}: ${violation.help}`).join("\n"),
    ).toEqual([]);
  });
}
