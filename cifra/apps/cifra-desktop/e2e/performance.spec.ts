import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--performance&theme=light&density=comfortable";
const INDEX_STORY =
  "/?mode=preview&story=schermate--performance-indice&theme=dark&density=comfortable";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--performance-vuota&theme=light&density=compact";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EngineReport {
  from: string;
  to: string;
  twr: string | null;
  twr_annualized: string | null;
  mwr: string | null;
  net_return: string | null;
  real_return: string | null;
  inflation: string | null;
  cost_impact: string | null;
  start_value: Money;
  end_value: Money;
  net_flows: Money;
  income: Money;
  fees: Money;
  attribution: Record<string, Money>;
  benchmark: {
    name: string;
    benchmark_return: string | null;
    difference: string | null;
    partial: boolean;
  } | null;
  periods: {
    start: string;
    end: string;
    twr: string | null;
    benchmark_return: string | null;
    difference: string | null;
  }[];
  rule: string;
  missing: string[];
}

/** Percentuale attesa dalla frazione grezza del motore (2 decimali, it-IT). */
function expectedPercent(text: string | null): string {
  if (text === null) return "—";
  const value = Number(text) * 100;
  const formatted = new Intl.NumberFormat("it-IT", {
    minimumFractionDigits: 0,
    maximumFractionDigits: 2,
    useGrouping: true,
  }).format(value);
  return `${formatted.replace("-", "−")} %`;
}

function compact(text: string): string {
  return text.replace(/[\s\u00a0]/g, "").replace(/−/g, "-");
}

async function openPerformance(
  page: Page,
  story = STORY,
): Promise<{ report: EngineReport }> {
  const live = story === STORY;
  const response = live
    ? page.waitForResponse((item) => item.url().includes("/api/portfolio/performance"))
    : null;
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(
    page.getByRole("heading", { name: "Performance e attribuzione", exact: true }),
  ).toBeVisible();
  await page.locator('[data-performance-ready="1"]').waitFor({ state: "visible" });
  if (!response) return { report: null as unknown as EngineReport };
  const body = (await (await response).json()) as EngineReport;
  return { report: body };
}

async function expectNoHorizontalScroll(page: Page) {
  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
  expect(overflow, "la performance non deve scorrere in orizzontale").toBeLessThanOrEqual(0);
}

test("INV-4: TWR, attribuzione e mesi sono quelli del motore", async ({ page }) => {
  test.setTimeout(180_000);
  await page.setViewportSize({ width: 1366, height: 768 });
  const { report } = await openPerformance(page);

  const root = page.locator('[data-performance-ready="1"]');
  await expect(root).toHaveAttribute("data-performance-from", report.from);
  await expect(root).toHaveAttribute("data-performance-to", report.to);

  const twr = page.locator("[data-performance-twr]");
  await expect(twr).toHaveAttribute("data-performance-twr", report.twr ?? "");
  const twrText = await twr.getAttribute("data-performance-twr-text");
  expect(compact(twrText ?? "")).toBe(compact(expectedPercent(report.twr)));

  const rawByKey: Record<string, string | null> = {
    twr_annualized: report.twr_annualized,
    xirr: report.mwr,
    net: report.net_return,
    real: report.real_return,
    inflation: report.inflation,
    cost_impact: report.cost_impact,
  };
  for (const [key, raw] of Object.entries(rawByKey)) {
    const row = page.locator(`[data-performance-metric="${key}"]`);
    await expect(row).toHaveAttribute("data-performance-raw", raw ?? "");
    if (raw !== null) {
      expect(compact(await row.innerText())).toContain(compact(expectedPercent(raw)));
      expect(Number(raw)).toBeLessThanOrEqual(1);
    }
  }

  for (const [key, value] of Object.entries({
    start_value: report.start_value,
    end_value: report.end_value,
    net_flows: report.net_flows,
    income: report.income,
    fees: report.fees,
  })) {
    const row = page.locator(`[data-performance-metric="${key}"]`);
    expect(compact(await row.innerText())).toContain(compact(value.text));
  }

  for (const key of [
    "net_flows",
    "price_effect",
    "income",
    "fx_effect",
    "costs",
    "taxes",
    "residual",
  ]) {
    const value = report.attribution[key];
    const row = page.locator(`[data-performance-attribution="${key}"]`);
    await expect(row).toHaveAttribute("data-performance-amount", String(value.minor));
    expect(compact(await row.innerText())).toContain(compact(value.text));
  }
  await expect(page.locator('[data-performance-attribution="residual"]')).toHaveAttribute(
    "data-performance-amount",
    "0",
  );

  if (report.benchmark) {
    const benchmark = page.locator("[data-performance-benchmark]");
    await expect(benchmark).toHaveAttribute("data-performance-benchmark", report.benchmark.name);
    await expect(benchmark).toHaveAttribute(
      "data-performance-difference",
      report.benchmark.difference ?? "",
    );
    expect(compact(await benchmark.innerText())).toContain(
      compact(expectedPercent(report.benchmark.difference)),
    );
  } else {
    await expect(page.locator('[data-performance-benchmark-missing="1"]')).toContainText(
      "Nessun indice importato",
    );
  }

  const rows = page.locator("[data-performance-month]");
  await expect(rows).toHaveCount(report.periods.length);
  for (const month of report.periods) {
    const row = page.locator(`[data-performance-month="${month.start}"]`);
    await expect(row).toHaveAttribute("data-performance-month-end", month.end);
    await expect(row).toHaveAttribute("data-performance-month-twr", month.twr ?? "");
    await expect(row).toHaveAttribute(
      "data-performance-month-benchmark",
      month.benchmark_return ?? "",
    );
    if (month.twr !== null) {
      expect(compact(await row.innerText())).toContain(compact(expectedPercent(month.twr)));
    }
  }

  await expect(page.locator(".ed-aside")).toContainText(report.rule);
  for (const line of report.missing) {
    await expect(page.locator(".ed-aside")).toContainText(line);
  }
  await expectNoHorizontalScroll(page);
});

test("INV-4: con un indice importato la storia mostra scostamento e mesi", async ({ page }) => {
  await page.setViewportSize({ width: 1366, height: 768 });
  await openPerformance(page, INDEX_STORY);
  const benchmark = page.locator("[data-performance-benchmark]");
  await expect(benchmark).toHaveAttribute("data-performance-benchmark", "Indice globale demo");
  await expect(benchmark).toContainText("1,9 %");
  await expect(page.locator("[data-performance-month]")).toHaveCount(2);
  await expectNoHorizontalScroll(page);
});

test("INV-4: senza capitale e senza indice la pagina dichiara i limiti", async ({ page }) => {
  await page.setViewportSize({ width: 1366, height: 768 });
  await openPerformance(page, EMPTY_STORY);
  await expect(page.locator("[data-performance-twr]")).toHaveAttribute(
    "data-performance-twr-text",
    "—",
  );
  await expect(page.locator('[data-performance-benchmark-missing="1"]')).toContainText(
    "Nessun indice importato",
  );
  await expect(page.locator(".ed-aside")).toContainText("Capitale iniziale nullo");
  await expectNoHorizontalScroll(page);
});

test("INV-4: nessuna violazione seria o critica", async ({ page }) => {
  test.setTimeout(180_000);
  await page.setViewportSize({ width: 1366, height: 768 });
  await openPerformance(page);
  const results = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
    .analyze();
  const blocking = results.violations.filter(
    (violation) => violation.impact === "serious" || violation.impact === "critical",
  );
  expect(blocking.map((violation) => violation.id)).toEqual([]);
});
