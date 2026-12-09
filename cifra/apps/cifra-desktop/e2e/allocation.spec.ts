import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

const STORY =
  "/?mode=preview&story=schermate--allocazione&theme=light&density=comfortable";
const FULL_STORY =
  "/?mode=preview&story=schermate--allocazione-piena&theme=dark&density=comfortable";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--allocazione-vuota&theme=light&density=compact";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EngineSlice {
  label: string;
  value: Money;
  weight: string;
}

interface EngineDimension {
  dimension: string;
  label: string;
  method: string;
  slices: EngineSlice[];
}

interface EngineAllocation {
  as_of: string;
  base: string;
  total_value: Money;
  dimensions: EngineDimension[];
  concentration: { hhi: string; effective_positions: string; positions: number };
  missing: string[];
  empty: boolean;
  rule: string;
  issuer_note: string;
}

function compact(text: string): string {
  return text.replace(/[\s\u00a0]/g, "").toLowerCase();
}

/** Percentuale attesa dalla frazione grezza (1 decimale, it-IT). */
function expectedPercent(raw: string): string {
  const formatted = new Intl.NumberFormat("it-IT", {
    minimumFractionDigits: 0,
    maximumFractionDigits: 1,
    useGrouping: true,
  }).format(Number(raw) * 100);
  return `${formatted.replace("-", "−")} %`;
}

async function openAllocation(
  page: Page,
  story = STORY,
): Promise<{ report: EngineAllocation | null }> {
  const live = story === STORY;
  const response = live
    ? page.waitForResponse((item) => item.url().includes("/api/portfolio/allocation"))
    : null;
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(
    page.getByRole("heading", { name: "Allocazione", exact: true }),
  ).toBeVisible();
  await page.locator('[data-allocation-ready="1"]').waitFor({ state: "visible" });
  if (!response) return { report: null };
  return { report: (await (await response).json()) as EngineAllocation };
}

async function expectNoHorizontalScroll(page: Page) {
  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
  expect(overflow, "l'allocazione non deve scorrere in orizzontale").toBeLessThanOrEqual(0);
}

test("INV-5: dimensioni, pesi e HHI sono quelli del motore", async ({ page }) => {
  test.setTimeout(180_000);
  await page.setViewportSize({ width: 1366, height: 768 });
  const { report } = await openAllocation(page);
  expect(report).not.toBeNull();
  const engine = report as EngineAllocation;

  const root = page.locator('[data-allocation-ready="1"]');
  await expect(root).toHaveAttribute("data-allocation-as-of", engine.as_of);
  await expect(page.locator("[data-allocation-hhi]")).toHaveAttribute(
    "data-allocation-hhi",
    engine.concentration.hhi,
  );
  await expect(page.locator("[data-allocation-hhi]")).toContainText(
    engine.concentration.hhi.replace(".", ","),
  );

  const dimensions = page.locator("[data-allocation-dimension]");
  await expect(dimensions).toHaveCount(engine.dimensions.length);
  for (const group of engine.dimensions) {
    const section = page.locator(`[data-allocation-dimension="${group.dimension}"]`);
    await expect(section).toHaveAttribute("data-allocation-method", group.method);
    await expect(section).toHaveAttribute(
      "data-allocation-slices",
      String(group.slices.length),
    );
    for (const slice of group.slices) {
      const row = page.locator(
        `[data-allocation-slice="${group.dimension}:${slice.label}"]`,
      );
      await expect(row).toHaveAttribute("data-allocation-weight", slice.weight);
      await expect(row).toHaveAttribute("data-allocation-value", String(slice.value.minor));
      expect(compact(await row.innerText())).toContain(compact(expectedPercent(slice.weight)));
      expect(compact(await row.innerText())).toContain(compact(slice.value.text));
      const weight = Number(slice.weight);
      expect(weight).toBeGreaterThanOrEqual(0);
      expect(weight).toBeLessThanOrEqual(1.000_001);
    }
  }

  for (const dimension of ["asset_class", "region", "currency", "sector", "issuer"]) {
    await expect(page.locator(`[data-allocation-dimension="${dimension}"]`)).toBeVisible();
  }
  await expect(page.locator('[data-allocation-issuer-note="1"]')).toBeVisible();
  await expect(page.locator(".ed-aside")).toContainText(engine.rule);
  await expectNoHorizontalScroll(page);
});

test("INV-5: la storia piena mostra look-through, emittente e concentrazione", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1366, height: 768 });
  await openAllocation(page, FULL_STORY);
  await expect(page.locator('[data-allocation-method="look-through"]').first()).toBeVisible();
  await expect(page.locator('[data-allocation-dimension="issuer"]')).toContainText(
    "Repubblica Italiana",
  );
  await expect(page.locator("[data-allocation-hhi]")).toContainText("0,5633");
  await expectNoHorizontalScroll(page);
});

test("INV-5: senza posizioni l'allocazione è dichiarata, non stimata", async ({ page }) => {
  await page.setViewportSize({ width: 1366, height: 768 });
  await openAllocation(page, EMPTY_STORY);
  await expect(page.locator("[data-allocation-empty]")).toHaveAttribute(
    "data-allocation-empty",
    "1",
  );
  await expect(page.locator('[data-allocation-empty-text="1"]')).toContainText(
    "Nessuna posizione valorizzata",
  );
  await expect(page.locator(".ed-aside")).toContainText("Dati mancanti");
  await expectNoHorizontalScroll(page);
});

test("INV-5: nessuna violazione seria o critica", async ({ page }) => {
  test.setTimeout(180_000);
  await page.setViewportSize({ width: 1366, height: 768 });
  await openAllocation(page);
  const results = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
    .analyze();
  const blocking = results.violations.filter(
    (violation) => violation.impact === "serious" || violation.impact === "critical",
  );
  expect(blocking.map((violation) => violation.id)).toEqual([]);
});
