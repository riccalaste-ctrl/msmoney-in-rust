import { expect, test, type Page } from "@playwright/test";

async function openStressStory(page: Page) {
  await page.clock.install({ time: new Date("2026-12-03T12:00:00Z") });
  await page.goto(
    "/?mode=preview&story=schermate--registro100k&theme=light&density=comfortable",
  );
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await page.evaluate(async () => {
    await document.fonts.ready;
  });
}

test("M1-06a: 100k righe scorrono a 60 fps", async ({ page }) => {
  test.setTimeout(180_000);
  await openStressStory(page);
  await expect(page.getByText("100.000 movimenti")).toBeVisible({ timeout: 30_000 });
  expect(await page.locator("[data-ledger-row]").count()).toBeLessThan(1500);

  // 90 frame di scroll reale: il 50° percentile deve stare dentro il budget
  // di 16,7 ms (60 fps) e il p95 non deve superare due frame.
  const timings = await page.evaluate(async () => {
    const scroller = document.querySelector<HTMLElement>("[data-ledger-scroll]");
    if (!scroller) throw new Error("griglia assente");
    scroller.scrollTop = 0;
    await new Promise<void>((resolve) => requestAnimationFrame(() => resolve()));
    return await new Promise<number[]>((resolve) => {
      const frames: number[] = [];
      let previous = performance.now();
      let count = 0;
      const step = (now: number) => {
        frames.push(now - previous);
        previous = now;
        count += 1;
        scroller.scrollTop += 400;
        if (count < 90) requestAnimationFrame(step);
        else resolve(frames);
      };
      requestAnimationFrame(step);
    });
  });
  const sorted = [...timings].sort((left, right) => left - right);
  const median = sorted[Math.floor(sorted.length / 2)]!;
  const p95 = sorted[Math.floor(sorted.length * 0.95)]!;
  console.log(`M1-06a scroll frame: mediana ${median.toFixed(2)} ms, p95 ${p95.toFixed(2)} ms`);
  expect(median).toBeLessThanOrEqual(17.5);
  expect(p95).toBeLessThanOrEqual(34);
});
