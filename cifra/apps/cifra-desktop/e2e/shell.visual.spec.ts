import { expect, test, type Browser } from "@playwright/test";

import { screenStories } from "./stories";

const themes = ["light", "dark"] as const;
const densities = ["comfortable", "compact"] as const;
const viewports = [
  { width: 1366, height: 768 },
  { width: 1920, height: 1080 },
] as const;
const scales = [1, 1.5] as const;

async function openStory(
  browser: Browser,
  story: string,
  theme: (typeof themes)[number],
  density: (typeof densities)[number],
  viewport: (typeof viewports)[number],
  scale: (typeof scales)[number],
) {
  const context = await browser.newContext({
    viewport,
    deviceScaleFactor: scale,
    colorScheme: theme,
  });
  const page = await context.newPage();
  // Le scadenze della Fatturazione usano il giorno corrente: la matrice
  // deve restare riproducibile anche domani e in CI.
  await page.clock.install({ time: new Date("2026-12-03T12:00:00Z") });
  await page.goto(
    `http://127.0.0.1:61000/?story=${story}&theme=${theme}&density=${density}&mode=preview`,
    { waitUntil: "domcontentloaded" },
  );
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0, { timeout: 5_000 });
  await page.evaluate(async () => {
    await document.fonts.ready;
  });
  // Le animazioni di ingresso durano 200 ms; lo screenshot parte a layout fermo.
  await page.waitForTimeout(400);

  if (!story.includes("accesso")) {
    const layout = await page.evaluate(() => {
      const footer = document.querySelector("footer");
      return {
        scrollWidth: document.documentElement.scrollWidth,
        innerWidth: window.innerWidth,
        footerBottom: footer ? footer.getBoundingClientRect().bottom : null,
        innerHeight: window.innerHeight,
      };
    });
    expect(layout.scrollWidth, `${story}: overflow orizzontale`).toBeLessThanOrEqual(
      layout.innerWidth + 1,
    );
    expect(layout.footerBottom, `${story}: barra di stato fuori dalla finestra`).not.toBeNull();
    expect(layout.footerBottom!).toBeLessThanOrEqual(layout.innerHeight + 1);
  }
  return { context, page };
}

for (const story of screenStories) {
  test(`${story} rispetta la matrice visiva`, async ({ browser }) => {
    test.setTimeout(300_000);
    for (const theme of themes) {
      for (const density of densities) {
        for (const viewport of viewports) {
          for (const scale of scales) {
            const { context, page } = await openStory(
              browser,
              story,
              theme,
              density,
              viewport,
              scale,
            );
            try {
              await expect(page).toHaveScreenshot(
                `m1-05/${story}_${theme}_${density}_${viewport.width}x${viewport.height}_${scale}x.png`,
                {
                  animations: "disabled",
                  caret: "hide",
                  maxDiffPixelRatio: 0.002,
                  timeout: 15_000,
                },
              );
            } finally {
              await context.close();
            }
          }
        }
      }
    }
  });
}
