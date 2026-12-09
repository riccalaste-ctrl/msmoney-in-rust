import { expect, test } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";

const stories = ["t1-tavola", "t2-registro", "t3-scheda", "t4-simulatore", "t5-rendiconto", "t6-procedura"];
for (const story of stories) {
  test(`${story}: tastiera e struttura`, async ({ page }) => {
    await page.goto(`/?story=template-editoriali--${story}&mode=preview`);
    const main = page.locator("main.ed-page");
    await main.waitFor();
    const expected: Record<string, string[]> = {
      "t1-tavola": ["Chiudi le note"],
      "t2-registro": ["Filtro", "Registro di esempio"],
      "t3-scheda": ["Panoramica", "Storico", "Documenti", "Note", "Chiudi le note"],
      "t4-simulatore": ["Orizzonte (anni)", "Ripristina", "Chiudi le note"],
      "t5-rendiconto": ["Chiudi le note"],
      "t6-procedura": ["Continua"],
    };
    for (const name of expected[story]) {
      await page.keyboard.press("Tab");
      const focused = page.locator(":focus");
      await expect(focused).toHaveAccessibleName(name);
      expect(await focused.evaluate(element => {
        const style = getComputedStyle(element);
        return element.matches(":focus-visible") && (style.outlineStyle !== "none" || style.boxShadow !== "none");
      }), `${name}: focus visibile`).toBe(true);
    }
    for (const name of expected[story].slice(0, -1).reverse()) {
      await page.keyboard.press("Shift+Tab");
      await expect(page.locator(":focus")).toHaveAccessibleName(name);
    }
    const structure = await main.evaluate(element => {
      const headings = [...element.querySelectorAll("h1,h2,h3,h4,h5,h6")].map(heading => Number(heading.tagName[1]));
      return { headings, unnamedNavs: [...element.querySelectorAll("nav")].filter(nav => !nav.getAttribute("aria-label") && !nav.getAttribute("aria-labelledby")).length };
    });
    expect(structure.headings[0]).toBe(1);
    for (let i = 1; i < structure.headings.length; i++) expect(structure.headings[i] - structure.headings[i - 1]).toBeLessThanOrEqual(1);
    expect(structure.unnamedNavs).toBe(0);
  });

  test(`${story}: matrice visiva e accessibilità`, async ({ browser }) => {
    for (const theme of ["light", "dark"]) for (const density of ["comfortable", "compact"]) {
      for (const viewport of [{ width: 1366, height: 768 }, { width: 1920, height: 1080 }]) for (const scale of [1, 1.5]) {
        const context = await browser.newContext({ viewport, deviceScaleFactor: scale, colorScheme: theme as "light" | "dark" });
        const page = await context.newPage();
        await page.goto(`/?story=template-editoriali--${story}&theme=${theme}&density=${density}&mode=preview`);
        await page.locator(".ed-page").waitFor();
        await page.evaluate(() => document.fonts.ready);
        await expect(page.locator("main.ed-page")).toHaveCount(1);
        await expect(page.locator("main.ed-page h1")).toHaveCount(1);
        await expect(page).toHaveScreenshot(`${story}-${theme}-${density}-${viewport.width}x${viewport.height}-${scale}x.png`, { animations: "disabled", maxDiffPixelRatio: 0 });
        if (viewport.width === 1366 && scale === 1) {
          const result = await new AxeBuilder({ page }).include(".ed-page").analyze();
          expect(result.violations.filter(v => v.impact === "serious" || v.impact === "critical"), JSON.stringify(result.violations)).toEqual([]);
        }
        await context.close();
      }
    }
    const context = await browser.newContext({ viewport: { width: 683, height: 384 } });
    const page = await context.newPage();
    await page.goto(`/?story=template-editoriali--${story}&mode=preview`);
    await page.locator(".ed-page").waitFor();
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth + 1)).toBe(true);
    const result = await new AxeBuilder({ page }).include(".ed-page").analyze();
    expect(result.violations.filter(v => v.impact === "serious" || v.impact === "critical"), JSON.stringify(result.violations)).toEqual([]);
    if (story === "t2-registro") {
      await page.getByLabel("Filtro").fill("200");
      await expect(page.getByText("Movimento sintetico 200")).toBeVisible();
      await expect(page.getByText("Movimento sintetico 1", { exact: true })).toHaveCount(0);
    }
    if (story === "t3-scheda") {
      await page.getByRole("button", { name: "Storico" }).click();
      await expect(page.getByText("Nessuna variazione registrata nell’esempio.")).toBeVisible();
    }
    if (story === "t4-simulatore") {
      await page.getByLabel("Orizzonte (anni)").fill("20");
      await page.getByRole("button", { name: "Ripristina" }).click();
      await expect(page.getByLabel("Orizzonte (anni)")).toHaveValue("10");
    }
    if (story === "t6-procedura") {
      await page.getByRole("button", { name: "Continua" }).click();
      await expect(page.getByRole("heading", { name: "Controllo" })).toBeVisible();
      await page.getByRole("button", { name: "Indietro" }).click();
      await expect(page.getByRole("heading", { name: "Preparazione" })).toBeVisible();
    }
    await context.close();
  });
}
