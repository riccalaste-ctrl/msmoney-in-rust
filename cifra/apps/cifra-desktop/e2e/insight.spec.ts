import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

test.describe.configure({ mode: "serial" });

const STORY = "/?mode=preview&story=schermate--insight&theme=light&density=comfortable";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--insight-vuoto&theme=light&density=comfortable";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EngineInsight {
  id: string;
  kind: string;
  title: string;
  detail: string;
  because: string;
  amount: Money;
}

interface EngineKindTotal {
  kind: string;
  count: number;
  total: Money;
}

interface EngineInsights {
  from: string;
  to: string;
  label: string;
  items: EngineInsight[];
  kinds: EngineKindTotal[];
  subscriptions_monthly: Money;
  anomalies_total: Money;
  concentration_total: Money;
  total_amount: Money;
  total: number;
  silenced: string[];
  missing: string | null;
  rule: string;
}

function compact(text: string): string {
  return text.replace(/[\s\u00a0]/g, "");
}

function subject(title: string): string {
  const index = title.indexOf(": ");
  return index < 0 ? title : title.slice(index + 2);
}

async function windowOf(page: Page): Promise<{ from: string; to: string }> {
  const box = page.locator('[data-insights-ready="1"]');
  await box.waitFor({ state: "visible" });
  const from = await box.getAttribute("data-insights-from");
  const to = await box.getAttribute("data-insights-to");
  expect(from).toBeTruthy();
  expect(to).toBeTruthy();
  return { from: from!, to: to! };
}

async function engineInsights(page: Page): Promise<EngineInsights> {
  const request = await windowOf(page);
  const response = await page.request.post("/api/insights", { data: request });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineInsights;
}

async function openInsights(page: Page) {
  await page.goto(STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(page.getByRole("heading", { name: "Insight", exact: true })).toBeVisible();
  await page.locator('[data-insights-ready="1"]').waitFor({ state: "visible" });
}

/**
 * Confronta la pagina con la risposta del motore: conteggi, totali per tipo,
 * ogni osservazione con importo e motivazione, le silenziate e la regola.
 */
async function expectScreenMatchesEngine(page: Page) {
  const engine = await engineInsights(page);

  const count = page.locator('[data-insights-ready="1"]');
  await expect(count).toHaveAttribute("data-insights-count", String(engine.total));
  await expect(count).toHaveAttribute(
    "data-insights-silenced-count",
    String(engine.silenced.length),
  );

  expect(compact(await page.locator("[data-insights-total]").innerText())).toContain(
    String(engine.total),
  );
  // Ogni tipo presente mostra il totale del motore; un tipo assente lo dichiara
  // invece di mostrare uno zero calcolato.
  const tileOf: Record<string, string> = {
    subscription: "[data-insights-subs]",
    anomaly: "[data-insights-anomalies]",
    concentration: "[data-insights-concentration]",
  };
  for (const [kind, selector] of Object.entries(tileOf)) {
    const text = compact(await page.locator(selector).innerText());
    const row = engine.kinds.find((entry) => entry.kind === kind);
    if (row) {
      expect(text).toContain(compact(row.total.text));
    } else {
      expect(text).toContain("nessuna");
    }
  }
  await expect(count).toHaveAttribute("data-insights-label", engine.label);

  // Un gruppo per tipo presente, con il conteggio del motore.
  await expect(page.locator("[data-insight-group]")).toHaveCount(engine.kinds.length);
  await expect(page.locator("[data-insight]")).toHaveCount(engine.items.length);
  for (const kindRow of engine.kinds) {
    const group = page.locator(`[data-insight-group="${kindRow.kind}"]`);
    await expect(group).toHaveCount(1);
    await expect(group).toHaveAttribute("data-insight-group-count", String(kindRow.count));
    expect(compact(await group.innerText())).toContain(compact(kindRow.total.text));
    await expect(group.locator("[data-insight]")).toHaveCount(kindRow.count);
  }

  for (const item of engine.items) {
    const row = page.locator(`[data-insight="${item.id}"]`);
    await expect(row).toHaveCount(1);
    await expect(row).toHaveAttribute("data-insight-kind", item.kind);
    const text = compact(await row.innerText());
    expect(text).toContain(compact(subject(item.title)));
    expect(text).toContain(compact(item.amount.text));
    expect(text).toContain(compact(item.because));
    if (item.kind === "subscription") expect(text).toContain("addebiti");
    await expect(row.locator(`[data-insight-silence="${item.id}"]`)).toHaveCount(1);
  }

  // Silenziate e dichiarazione di assenza.
  if (engine.silenced.length > 0) {
    expect(compact(await page.locator("[data-insights-silenced]").innerText())).toContain(
      String(engine.silenced.length),
    );
    await expect(page.locator("[data-insights-restore]")).toHaveCount(1);
  } else {
    await expect(page.locator("[data-insights-silenced]")).toHaveCount(0);
    await expect(page.locator("[data-insights-restore]")).toHaveCount(0);
  }
  if (engine.missing) {
    await expect(page.locator("[data-insights-empty]")).toBeVisible();
    await expect(page.locator("[data-insight]")).toHaveCount(0);
  } else {
    await expect(page.locator("[data-insights-empty]")).toHaveCount(0);
  }

  expect(compact(await page.locator("[data-insights-rule]").innerText())).toBe(
    compact(engine.rule),
  );
  return engine;
}

test("FLU-9: le osservazioni coincidono col motore e si silenziano senza perdite", async ({
  page,
}) => {
  test.setTimeout(300_000);
  await openInsights(page);
  const baseline = await expectScreenMatchesEngine(page);
  expect(baseline.total).toBeGreaterThan(0);
  expect(baseline.missing).toBeNull();
  expect(baseline.silenced).toEqual([]);

  const results = await new AxeBuilder({ page }).analyze();
  const blocking = results.violations.filter(
    (violation) => violation.impact === "serious" || violation.impact === "critical",
  );
  expect(blocking, blocking.map((violation) => violation.id).join(",")).toEqual([]);

  // Silenziamento reale dalla pagina: l'osservazione esce dai conteggi.
  const target = baseline.items[0]!;
  await page.locator(`[data-insight-silence="${target.id}"]`).click();
  await expect(page.locator('[data-insights-ready="1"]')).toHaveAttribute(
    "data-insights-silenced-count",
    "1",
  );
  await page.reload();
  await page.locator('[data-insights-ready="1"]').waitFor({ state: "visible" });
  const silenced = await expectScreenMatchesEngine(page);
  expect(silenced.silenced).toContain(target.id);
  expect(silenced.total).toBe(baseline.total - 1);
  expect(silenced.items.some((item) => item.id === target.id)).toBe(false);

  // Ripristino: l'archivio torna esattamente allo stato iniziale.
  await page.locator("[data-insights-restore]").click();
  await expect(page.locator('[data-insights-ready="1"]')).toHaveAttribute(
    "data-insights-silenced-count",
    "0",
  );
  await page.reload();
  await page.locator('[data-insights-ready="1"]').waitFor({ state: "visible" });
  const restored = await expectScreenMatchesEngine(page);
  expect(restored.silenced).toEqual([]);
  expect(restored.total).toBe(baseline.total);
  expect(restored.total_amount).toEqual(baseline.total_amount);
  expect(restored.items.map((item) => item.id)).toEqual(baseline.items.map((item) => item.id));
});

test("FLU-9: senza osservazioni la pagina dichiara l'assenza invece di inventarne", async ({
  page,
}) => {
  test.setTimeout(120_000);
  await page.goto(EMPTY_STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.getByRole("heading", { name: "Insight", exact: true })).toBeVisible();

  await expect(page.locator("[data-insights-empty]")).toBeVisible();
  await expect(page.locator("[data-insight]")).toHaveCount(0);
  await expect(page.locator("[data-insight-group]")).toHaveCount(0);
  await expect(page.locator("[data-insights-restore]")).toHaveCount(0);
  expect(compact(await page.locator("[data-insights-empty]").innerText())).toContain(
    compact("Nessuna osservazione sui movimenti"),
  );
  expect(compact(await page.locator("[data-insights-missing]").innerText())).toContain(
    compact("nessuna osservazione sui movimenti del periodo"),
  );
  expect(compact(await page.locator("[data-insights-rule]").innerText())).toContain(
    compact("soglia scelta nelle impostazioni"),
  );
});
