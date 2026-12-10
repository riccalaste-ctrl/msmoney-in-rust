import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

test.describe.configure({ mode: "serial" });

const STORY = "/?mode=preview&story=schermate--attivita&theme=light&density=comfortable";
const FULL_STORY =
  "/?mode=preview&story=schermate--attivita-piena&theme=dark&density=comfortable";
const LOSS_STORY =
  "/?mode=preview&story=schermate--attivita-in-perdita&theme=light&density=compact";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--attivita-vuota&theme=light&density=compact";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EngineActivitySummary {
  from: string;
  to: string;
  previous_from: string;
  previous_to: string;
  as_of: string;
  base: string;
  totals: { revenue: Money; costs: Money; margin: Money; margin_pct: string | null };
  previous: { revenue: Money; costs: Money; margin: Money; margin_pct: string | null };
  revenue_delta: { delta: Money; delta_pct: string | null };
  costs_delta: { delta: Money; delta_pct: string | null };
  margin_delta: { delta: Money; delta_pct: string | null };
  margin_delta_pp: string | null;
  revenue_by_category: { name: string; total: Money; share: string | null }[];
  costs_by_category: { name: string; total: Money; share: string | null }[];
  receivables: {
    outstanding: Money;
    overdue: Money;
    paid_in_period: Money;
    open_count: number;
    overdue_count: number;
    paid_count: number;
    excluded_count: number;
    lines: {
      number: string;
      customer: string;
      due_on: string;
      amount: Money;
      overdue: boolean;
      days_overdue: number;
    }[];
  };
  upcoming: {
    expected_in: Money;
    expected_out: Money;
    balance: Money;
    entries: { date: string; name: string; source: string; amount: Money }[];
    beyond_count: number;
  };
  trend: { label: string; revenue: Money; costs: Money; margin: Money }[];
  trend_totals: { revenue: Money; costs: Money; margin: Money; margin_pct: string | null };
  average_monthly_margin: Money;
  activity_categories: string[];
  rule: string;
  missing: string[];
  empty: boolean;
}

async function engine(
  request: APIRequestContext,
  body: Record<string, unknown>,
): Promise<EngineActivitySummary> {
  const response = await request.post("/api/activity/summary", { data: body });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineActivitySummary;
}

async function openStory(page: Page, story = STORY): Promise<void> {
  test.setTimeout(180_000);
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  const ready = page.locator('[data-activity-ready="1"]');
  await ready.waitFor({ state: "visible" });
}

/** Periodo e as_of letti dalla pagina: il confronto col motore usa gli stessi. */
async function periodFromPage(page: Page): Promise<{ from: string; to: string; as_of: string }> {
  const ready = page.locator("[data-activity-ready]");
  const period = (await ready.getAttribute("data-activity-period"))!;
  const [from, to] = period.split(" – ");
  const asOf = (await ready.getAttribute("data-activity-as-of"))!;
  return { from: from!, to: to!, as_of: asOf };
}

/** La pagina e il motore, con lo stesso periodo del selettore globale. */
async function expectScreenMatchesEngine(page: Page): Promise<EngineActivitySummary> {
  const { from, to, as_of } = await periodFromPage(page);
  const data = await engine(page.request, { from, to, as_of });
  const ready = page.locator("[data-activity-ready]");
  await expect(ready).toHaveAttribute("data-activity-as-of", data.as_of);
  await expect(ready).toHaveAttribute("data-activity-empty", data.empty ? "1" : "0");
  await expect(ready).toHaveAttribute(
    "data-activity-revenue-minor",
    String(data.totals.revenue.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-activity-costs-minor",
    String(data.totals.costs.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-activity-margin-minor",
    String(data.totals.margin.minor),
  );
  await expect(ready).toHaveAttribute("data-activity-margin-pct", data.totals.margin_pct ?? "");
  await expect(ready).toHaveAttribute(
    "data-activity-previous-period",
    `${data.previous_from} – ${data.previous_to}`,
  );
  await expect(page.locator("[data-activity-category]")).toHaveCount(
    data.revenue_by_category.length + data.costs_by_category.length,
  );
  for (const row of [...data.revenue_by_category, ...data.costs_by_category]) {
    const cell = page.locator(`[data-activity-category="${row.name}"]`);
    await expect(cell).toHaveAttribute("data-activity-category-minor", String(row.total.minor));
    await expect(cell).toHaveAttribute("data-activity-category-share", row.share ?? "");
  }
  await expect(page.locator("[data-activity-invoice]")).toHaveCount(data.receivables.lines.length);
  for (const line of data.receivables.lines) {
    const row = page.locator(`[data-activity-invoice="${line.number}"]`);
    await expect(row).toHaveAttribute("data-activity-invoice-minor", String(line.amount.minor));
    await expect(row).toHaveAttribute(
      "data-activity-invoice-status",
      line.overdue ? "overdue" : "open",
    );
    await expect(row).toHaveAttribute(
      "data-activity-invoice-days-overdue",
      String(line.days_overdue),
    );
  }
  await expect(page.locator("[data-activity-upcoming]")).toHaveCount(data.upcoming.entries.length);
  await expect(page.locator("[data-activity-month]")).toHaveCount(data.trend.length);
  for (const month of data.trend) {
    const row = page.locator(`[data-activity-month="${month.label}"]`);
    await expect(row).toHaveAttribute(
      "data-activity-month-revenue-minor",
      String(month.revenue.minor),
    );
    await expect(row).toHaveAttribute(
      "data-activity-month-costs-minor",
      String(month.costs.minor),
    );
    await expect(row).toHaveAttribute(
      "data-activity-month-margin-minor",
      String(month.margin.minor),
    );
  }
  await expect(page.locator("[data-activity-rule]")).toContainText(data.rule.slice(0, 40));
  return data;
}

test("ATT-1 riepilogo: la pagina live è quella del motore (demo senza tag: vuota)", async ({
  page,
}) => {
  await openStory(page);
  const data = await expectScreenMatchesEngine(page);
  // Il seed del demo non ha categorie taggate `attività`: la pagina live è
  // vuota, ma le tre fatture del seed sono lette come escluse.
  expect(data.empty).toBe(true);
  expect(data.activity_categories).toEqual([]);
  expect(data.totals.revenue.minor).toBe(0);
  expect(data.totals.costs.minor).toBe(0);
  expect(data.totals.margin_pct).toBeNull();
  expect(data.receivables.open_count).toBe(0);
  expect(data.receivables.excluded_count).toBe(3);
  expect(data.receivables.outstanding.minor).toBe(0);
  expect(data.missing.join(" ")).toContain("Nessuna categoria taggata");
  expect(data.missing.join(" ")).toContain("Niente IVA");
});

test("ATT-1 riepilogo: la storia piena dichiara i valori del golden A §15.1", async ({
  page,
}) => {
  await openStory(page, FULL_STORY);
  const ready = page.locator("[data-activity-ready]");
  await expect(ready).toHaveAttribute("data-activity-revenue-minor", "640000");
  await expect(ready).toHaveAttribute("data-activity-costs-minor", "230000");
  await expect(ready).toHaveAttribute("data-activity-margin-minor", "410000");
  await expect(ready).toHaveAttribute("data-activity-margin-pct", "64.06");
  await expect(ready).toHaveAttribute(
    "data-activity-previous-period",
    "02/10/2026 – 31/10/2026",
  );

  const materiali = page.locator('[data-activity-category="Materiali"]');
  await expect(materiali).toHaveAttribute("data-activity-category-minor", "125000");
  await expect(materiali).toHaveAttribute("data-activity-category-share", "54.35");
  const servizi = page.locator('[data-activity-category="Servizi professionali"]');
  await expect(servizi).toHaveAttribute("data-activity-category-minor", "105000");
  await expect(servizi).toHaveAttribute("data-activity-category-share", "45.65");

  const overdue = page.locator('[data-activity-invoice="2026-0011"]');
  await expect(overdue).toHaveAttribute("data-activity-invoice-minor", "185000");
  await expect(overdue).toHaveAttribute("data-activity-invoice-status", "overdue");
  await expect(overdue).toHaveAttribute("data-activity-invoice-days-overdue", "5");

  const canone = page.locator('[data-activity-upcoming="Canone studio"]');
  await expect(canone).toHaveAttribute("data-activity-upcoming-minor", "-65000");
  await expect(canone).toHaveAttribute("data-activity-upcoming-date", "01/12/2026");

  const ottobre = page.locator('[data-activity-month="Ottobre 2026"]');
  await expect(ottobre).toHaveAttribute("data-activity-month-revenue-minor", "580000");
  await expect(ottobre).toHaveAttribute("data-activity-month-margin-minor", "375000");
  const novembre = page.locator('[data-activity-month="Novembre 2026"]');
  await expect(novembre).toHaveAttribute("data-activity-month-revenue-minor", "640000");
  await expect(novembre).toHaveAttribute("data-activity-month-margin-minor", "410000");
});

test("ATT-1 riepilogo: il mese in perdita dichiara margine negativo", async ({ page }) => {
  await openStory(page, LOSS_STORY);
  const ready = page.locator("[data-activity-ready]");
  await expect(ready).toHaveAttribute("data-activity-margin-minor", "-65000");
  await expect(ready).toHaveAttribute("data-activity-margin-pct", "-54.17");
  await expect(page.locator("[data-activity-loss]")).toContainText("In perdita");
});

test("ATT-1 riepilogo: senza attività la pagina dichiara lo stato vuoto", async ({ page }) => {
  await openStory(page, EMPTY_STORY);
  const ready = page.locator("[data-activity-ready]");
  await expect(ready).toHaveAttribute("data-activity-empty", "1");
  await expect(ready).toHaveAttribute("data-activity-revenue-minor", "0");
  await expect(ready).toHaveAttribute("data-activity-margin-pct", "");
  await expect(page.locator("[data-activity-empty-note]")).toContainText(
    "Nessuna attività classificata in questo periodo",
  );
});
