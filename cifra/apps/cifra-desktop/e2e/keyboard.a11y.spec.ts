import { expect, test, type Page } from "@playwright/test";

import { screenStories } from "./stories";

async function openStory(page: Page, story: string) {
  await page.clock.install({ time: new Date("2026-12-03T12:00:00Z") });
  await page.goto(`/?mode=preview&story=${story}&theme=light&density=comfortable`);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await page.evaluate(async () => {
    await document.fonts.ready;
  });
  await page.waitForTimeout(250);
}

for (const story of screenStories) {
  test(`M5-04: ${story} è percorribile da tastiera con focus visibile`, async ({ page }) => {
    test.setTimeout(60_000);
    await openStory(page, story);

    const stops = new Map<string, { name: string; indicator: boolean }>();
    for (let step = 0; step < 80; step += 1) {
      await page.keyboard.press("Tab");
      const focused = await page.evaluate(() => {
        const element = document.activeElement as HTMLElement | null;
        if (!element || element === document.body || element === document.documentElement) return null;
        const style = getComputedStyle(element);
        const path: number[] = [];
        let node: HTMLElement | null = element;
        while (node && node !== document.body) {
          path.unshift([...(node.parentElement?.children ?? [])].indexOf(node));
          node = node.parentElement;
        }
        const name = (
          element.getAttribute("aria-label") ??
          element.getAttribute("title") ??
          element.textContent ??
          (element as HTMLInputElement).placeholder ??
          ""
        )
          .replace(/\s+/g, " ")
          .trim()
          .slice(0, 80);
        return {
          key: `${element.tagName}:${element.id}:${path.join(".")}:${name}`,
          name,
          indicator:
            (style.outlineStyle !== "none" && Number.parseFloat(style.outlineWidth) > 0) ||
            style.boxShadow !== "none",
        };
      });
      if (!focused) break;
      if (stops.has(focused.key)) break;
      stops.set(focused.key, focused);
    }

    expect(stops.size, "la schermata deve avere almeno 4 fermate da tastiera").toBeGreaterThanOrEqual(4);
    for (const [key, stop] of stops) {
      expect(stop.indicator, `focus non visibile su: ${key}`).toBe(true);
    }
  });
}
