import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--panoramica&theme=light&density=comfortable";
const EMPTY_STORY = "/?mode=preview&story=schermate--quadro-vuoto&theme=light&density=comfortable";
const DEFICIT_STORY =
  "/?mode=preview&story=schermate--quadro-disavanzo&theme=light&density=comfortable";
const BENCHMARK_STORY =
  "/?mode=preview&story=schermate--quadro-benchmark&theme=dark&density=comfortable";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EngineNote {
  kind: string;
  title: string;
  text: string;
}

interface EngineOverview {
  period_start: string;
  period_end: string;
  net_worth: { net: Money; assets: Money; liabilities: Money };
  statement: {
    total_income: Money;
    total_expenses: Money;
    net: Money;
    savings_rate: string;
  };
  budgets: { name: string; remaining: Money }[];
  insights: { id: string; title: string; detail: string; because: string; amount: Money }[];
  upcoming: { id: string; name: string; amount: Money; due_on: string }[];
  annotations: EngineNote[];
  empty: boolean;
  year: {
    start: string;
    end: string;
    start_value: Money;
    end_value: Money;
    net_flows: Money;
    return_rate: string | null;
    benchmark_name: string | null;
    benchmark_return: string | null;
    difference: string | null;
    note: string;
  };
  rule: string;
}

function compact(text: string): string {
  return text.replace(/[\s\u00a0]/g, "");
}

async function openQuadro(page: Page, story = STORY) {
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(page.getByRole("heading", { name: "Il quadro", exact: true })).toBeVisible();
  await page.locator('[data-quadro-ready="1"]').waitFor({ state: "visible" });
}

/**
 * Il quadro mostra i numeri della busta restituita dal motore per lo stesso
 * periodo: si confrontano le cifre, le annotazioni scritte in Rust, le
 * scadenze, i budget, l'anno e la regola, non solo la loro presenza.
 */
async function engineOverview(page: Page): Promise<EngineOverview> {
  const window = await page.locator('[data-quadro-ready="1"]').getAttribute("data-quadro-period");
  expect(window).toBeTruthy();
  const [start, end] = window!.split("|");
  const response = await page.request.get("/api/bundle");
  expect(response.ok()).toBe(true);
  const bundle = (await response.json()) as {
    periods: { start: string; end: string; overview: EngineOverview }[];
  };
  const entry = bundle.periods.find((period) => period.start === start && period.end === end);
  expect(entry, `periodo ${start}–${end} assente nella busta`).toBeTruthy();
  return entry!.overview;
}

async function expectNoHorizontalScroll(page: Page) {
  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
  expect(overflow, "il quadro non deve scorrere in orizzontale").toBeLessThanOrEqual(0);
}

test("OGG-1: il quadro mostra esattamente i numeri del motore", async ({ page }) => {
  test.setTimeout(180_000);
  await page.setViewportSize({ width: 1366, height: 768 });
  await openQuadro(page);
  const engine = await engineOverview(page);
  expect(engine.empty).toBe(false);

  const quadro = page.locator('[data-quadro-ready="1"]');
  await expect(quadro).toHaveAttribute("data-quadro-annotations", String(engine.annotations.length));
  await expect(quadro).toHaveAttribute("data-quadro-upcoming", String(engine.upcoming.length));
  await expect(quadro).toHaveAttribute("data-quadro-budget", String(engine.budgets.length));
  await expect(quadro).toHaveAttribute("data-quadro-net", engine.net_worth.net.text);
  await expect(quadro).toHaveAttribute("data-quadro-saved", engine.statement.net.text);
  await expect(quadro).toHaveAttribute("data-quadro-return", engine.year.return_rate ?? "");
  await expect(quadro).toHaveAttribute("data-quadro-benchmark", engine.year.benchmark_name ?? "");
  await expect(quadro).toHaveAttribute("data-quadro-difference", engine.year.difference ?? "");

  // Il rendiconto: entrate, uscite, risparmio con la doppia sottolineatura sul
  // patrimonio netto, tutti con gli importi già formattati dal motore.
  const statement = page.locator("[data-quadro-statement]");
  expect(compact(await statement.innerText())).toContain(compact(engine.statement.total_income.text));
  expect(compact(await statement.innerText())).toContain(
    compact(engine.statement.total_expenses.text),
  );
  expect(compact(await statement.innerText())).toContain(compact(engine.net_worth.net.text));
  await expect(page.locator("[data-quadro-statement] .ed-double")).toHaveCount(1);

  // Le annotazioni sono quelle scritte dal motore, una per tipo, con il testo
  // completo (importi compresi) e non solo il titolo.
  await expect(page.locator("[data-quadro-note]")).toHaveCount(engine.annotations.length);
  for (const note of engine.annotations) {
    const row = page.locator(`[data-quadro-note="${note.kind}"]`);
    await expect(row).toHaveCount(1);
    const text = compact(await row.innerText());
    expect(text).toContain(compact(note.title));
    expect(text).toContain(compact(note.text));
  }

  // Scadenze: le prime sei righe coincidono con quelle del motore.
  for (const item of engine.upcoming.slice(0, 6)) {
    const row = page.getByText(item.name, { exact: true }).first();
    await expect(row).toBeVisible();
    const line = await row.locator("xpath=..").innerText();
    expect(compact(line)).toContain(compact(item.amount.text));
  }

  // Anno di calendario: rendimento, valori e nota delle ipotesi.
  const year = page.locator("[data-quadro-year]");
  if (engine.year.return_rate) {
    expect(compact(await year.innerText())).toContain(compact(engine.year.return_rate));
  } else {
    expect(compact(await year.innerText())).toBe("—");
  }
  const page_text = compact(await page.locator("body").innerText());
  expect(page_text).toContain(compact(engine.year.start_value.text));
  expect(page_text).toContain(compact(engine.year.end_value.text));
  expect(page_text).toContain(compact(engine.rule));

  // A margine: al massimo tre osservazioni, con il testo del motore.
  const insights = page.locator("[data-quadro-insight]");
  await expect(insights).toHaveCount(Math.min(3, engine.insights.length));
  if (engine.insights.length > 0) {
    const first = engine.insights[0]!;
    const text = compact(await insights.first().innerText());
    expect(text).toContain(compact(first.title));
    expect(text).toContain(compact(first.because));
    expect(text).toContain(compact(first.amount.text));
  }

  await expectNoHorizontalScroll(page);

  const results = await new AxeBuilder({ page }).analyze();
  const blocking = results.violations.filter(
    (violation) => violation.impact === "serious" || violation.impact === "critical",
  );
  expect(blocking, blocking.map((violation) => violation.id).join(",")).toEqual([]);
});

test("OGG-1: senza movimenti il quadro dichiara il vuoto e resta leggibile", async ({ page }) => {
  test.setTimeout(120_000);
  await page.setViewportSize({ width: 1366, height: 768 });
  await openQuadro(page, EMPTY_STORY);

  await expect(page.locator('[data-quadro-empty="1"]')).toHaveCount(1);
  const box = page.locator("[data-quadro-empty-box]");
  await expect(box).toBeVisible();
  expect(compact(await box.innerText())).toContain(compact("Il periodo non ha movimenti."));
  await expect(page.locator("[data-quadro-note]")).toHaveCount(0);
  await expect(page.locator('svg[role="group"]')).toHaveCount(0);
  // La regola e le ipotesi restano visibili anche senza dati.
  expect(compact(await page.locator("[data-quadro-rule]").innerText())).toContain(
    compact("nessun giudizio e nessuna previsione"),
  );
  await expectNoHorizontalScroll(page);
});

test("OGG-1: il disavanzo mostra il risparmio negativo con il segno", async ({ page }) => {
  test.setTimeout(120_000);
  await page.setViewportSize({ width: 1366, height: 768 });
  await openQuadro(page, DEFICIT_STORY);

  const statement = compact(await page.locator("[data-quadro-statement]").innerText());
  expect(statement).toContain(compact("-400,00€"));
  await expect(page.locator('[data-quadro-annotations="3"]')).toHaveCount(1);
  expect(compact(await page.locator('[data-quadro-note="expense_share"]').innerText())).toContain(
    compact("113,3% delle entrate"),
  );
  await expectNoHorizontalScroll(page);
});

test("OGG-1: con un benchmark lo scostamento negativo è l'unico colore", async ({ page }) => {
  test.setTimeout(120_000);
  await page.setViewportSize({ width: 1366, height: 768 });
  await openQuadro(page, BENCHMARK_STORY);

  const year = page.locator("[data-quadro-year]");
  expect(compact(await year.innerText())).toBe(compact("7,4%"));
  const text = compact(await page.locator("body").innerText());
  expect(text).toContain(compact("MSCI World (demo)"));
  expect(text).toContain(compact("9,1%"));
  expect(text).toContain(compact("-1,7%"));
  const difference = page.locator(".text-terra").filter({ hasText: "1,7" });
  await expect(difference).toHaveCount(1);
  await expectNoHorizontalScroll(page);
});
