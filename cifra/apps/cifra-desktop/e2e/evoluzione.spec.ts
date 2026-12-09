import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--evoluzione&theme=light&density=comfortable";
const FULL_STORY = "/?mode=preview&story=schermate--evoluzione-pieno&theme=dark&density=comfortable";
const EMPTY_STORY = "/?mode=preview&story=schermate--evoluzione-vuoto&theme=light&density=compact";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EngineMonth {
  month: string;
  end: string;
  savings: Money;
  market: Money;
  fx: Money;
  revaluations: Money;
  delta_net: Money;
  residual: Money;
  net_end: Money;
  savings_share: string | null;
  market_share: string | null;
  fx_share: string | null;
  revaluations_share: string | null;
}

interface EngineTotals {
  savings: Money;
  market: Money;
  fx: Money;
  revaluations: Money;
  delta_net: Money;
  residual: Money;
}

interface EngineEvolution {
  as_of: string;
  starting_net: Money;
  ending_net: Money;
  total_change: Money;
  total_change_percent: string | null;
  months: EngineMonth[];
  totals: EngineTotals;
  milestones: { threshold: Money; month: string; reached_on: string; net: Money }[];
  max_net: Money;
  max_on: string;
  window_months: number;
  window_shortened: boolean;
  missing: string[];
  empty: boolean;
}

async function engine(request: APIRequestContext, asOf: string): Promise<EngineEvolution> {
  const response = await request.post("/api/wealth/evolution", { data: { as_of: asOf } });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineEvolution;
}

async function openStory(page: Page, story = STORY): Promise<EngineEvolution | null> {
  test.setTimeout(180_000);
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  const ready = page.locator('[data-evolution-ready="1"]');
  await ready.waitFor({ state: "visible" });
  if (story !== STORY) return null;
  const asOf = await ready.getAttribute("data-evolution-as-of");
  return engine(page.request, asOf!.split("/").reverse().join("-"));
}

test("PAT-2 evoluzione: cifre, tavola e totali sono quelli del motore", async ({ page }) => {
  const data = (await openStory(page))!;
  const ready = page.locator("[data-evolution-ready]");
  await expect(ready).toHaveAttribute("data-evolution-start-minor", String(data.starting_net.minor));
  await expect(ready).toHaveAttribute("data-evolution-end-minor", String(data.ending_net.minor));
  await expect(ready).toHaveAttribute("data-evolution-change-minor", String(data.total_change.minor));
  await expect(ready).toHaveAttribute(
    "data-evolution-change-percent",
    data.total_change_percent ?? "",
  );
  await expect(ready).toHaveAttribute("data-evolution-months", String(data.months.length));
  await expect(ready).toHaveAttribute("data-evolution-max-minor", String(data.max_net.minor));
  await expect(ready).toHaveAttribute("data-evolution-max-on", data.max_on);
  await expect(ready).toHaveAttribute("data-evolution-milestones", String(data.milestones.length));
  await expect(ready).toHaveAttribute("data-evolution-empty", data.empty ? "1" : "0");
  await expect(ready).toHaveAttribute(
    "data-evolution-totals-savings-minor",
    String(data.totals.savings.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-evolution-totals-market-minor",
    String(data.totals.market.minor),
  );
  await expect(ready).toHaveAttribute("data-evolution-totals-fx-minor", String(data.totals.fx.minor));
  await expect(ready).toHaveAttribute(
    "data-evolution-totals-revaluations-minor",
    String(data.totals.revaluations.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-evolution-totals-delta-minor",
    String(data.totals.delta_net.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-evolution-totals-residual-minor",
    String(data.totals.residual.minor),
  );

  for (const month of data.months) {
    const row = page.locator(`[data-evolution-month="${month.month}"]`);
    await expect(row).toHaveAttribute("data-evolution-net-minor", String(month.net_end.minor));
    await expect(row).toHaveAttribute("data-evolution-delta-minor", String(month.delta_net.minor));
    await expect(row).toHaveAttribute(
      "data-evolution-savings-minor",
      String(month.savings.minor),
    );
    await expect(row).toHaveAttribute("data-evolution-market-minor", String(month.market.minor));
    await expect(row).toHaveAttribute("data-evolution-fx-minor", String(month.fx.minor));
    await expect(row).toHaveAttribute(
      "data-evolution-revaluations-minor",
      String(month.revaluations.minor),
    );
    await expect(row).toHaveAttribute(
      "data-evolution-residual-minor",
      String(month.residual.minor),
    );
    await expect(row).toHaveAttribute(
      "data-evolution-savings-share",
      month.savings_share ?? "",
    );
    await expect(row).toHaveAttribute(
      "data-evolution-market-share",
      month.market_share ?? "",
    );
  }

  for (const milestone of data.milestones) {
    const item = page.locator(`[data-evolution-milestone="${milestone.threshold.minor}"]`);
    await expect(item).toHaveAttribute("data-evolution-milestone-month", milestone.month);
    await expect(item).toHaveAttribute(
      "data-evolution-milestone-net-minor",
      String(milestone.net.minor),
    );
  }
});

test("PAT-2 evoluzione: la storia piena dichiara i totali del demo", async ({ page }) => {
  await openStory(page, FULL_STORY);
  const ready = page.locator("[data-evolution-ready]");
  await expect(ready).toHaveAttribute("data-evolution-start-minor", "12928460");
  await expect(ready).toHaveAttribute("data-evolution-end-minor", "20513541");
  await expect(ready).toHaveAttribute("data-evolution-change-minor", "7585081");
  await expect(ready).toHaveAttribute(
    "data-evolution-change-percent",
    "0.5866964046761949992497172904",
  );
  await expect(ready).toHaveAttribute("data-evolution-months", "23");
  await expect(ready).toHaveAttribute("data-evolution-max-minor", "20513541");
  await expect(ready).toHaveAttribute("data-evolution-max-on", "30/11/2026");
  await expect(ready).toHaveAttribute("data-evolution-milestones", "0");
  await expect(ready).toHaveAttribute("data-evolution-totals-savings-minor", "1317481");
  await expect(ready).toHaveAttribute("data-evolution-totals-market-minor", "2667600");
  await expect(ready).toHaveAttribute("data-evolution-totals-fx-minor", "0");
  await expect(ready).toHaveAttribute("data-evolution-totals-revaluations-minor", "3600000");
  await expect(ready).toHaveAttribute("data-evolution-totals-residual-minor", "0");
  await expect(page.locator('[data-evolution-month="2026-09"]')).toHaveAttribute(
    "data-evolution-savings-minor",
    "96985",
  );
  await expect(page.locator('[data-evolution-month="2026-09"]')).toHaveAttribute(
    "data-evolution-market-minor",
    "13200",
  );
  await expect(page.locator('[data-evolution-month="2026-09"]')).toHaveAttribute(
    "data-evolution-delta-minor",
    "110185",
  );
  await expect(page.locator('[data-evolution-month="2026-10"]')).toHaveAttribute(
    "data-evolution-savings-minor",
    "50777",
  );
  await expect(page.locator('[data-evolution-month="2026-10"]')).toHaveAttribute(
    "data-evolution-delta-minor",
    "63977",
  );
  await expect(page.locator('[data-evolution-month="2026-11"]')).toHaveAttribute(
    "data-evolution-savings-minor",
    "15068",
  );
  await expect(page.locator('[data-evolution-month="2026-11"]')).toHaveAttribute(
    "data-evolution-revaluations-minor",
    "1950000",
  );
  await expect(page.locator('[data-evolution-month="2026-11"]')).toHaveAttribute(
    "data-evolution-delta-minor",
    "1978268",
  );
  await expect(page.getByText("129.284,60 €").first()).toBeVisible();
  await expect(page.getByText("205.135,41 €").first()).toBeVisible();
  await expect(page.getByText("+58,67 %").first()).toBeVisible();
  await expect(page.locator("[data-evolution-missing]")).toContainText(
    "Finestra accorciata a 23 mesi",
  );
  await expect(page.locator("[data-evolution-milestones-empty]")).toContainText(
    "Nessuna pietra miliare superata nel periodo.",
  );
  await expect(page.locator("[data-evolution-shares-note]")).toContainText(
    "Le percentuali sono quote della variazione netta del mese.",
  );
});

test("PAT-2 evoluzione: l'archivio vuoto dichiara l'assenza di mesi", async ({ page }) => {
  await openStory(page, EMPTY_STORY);
  const ready = page.locator("[data-evolution-ready]");
  await expect(ready).toHaveAttribute("data-evolution-months", "0");
  await expect(ready).toHaveAttribute("data-evolution-empty", "1");
  await expect(ready).toHaveAttribute("data-evolution-change-minor", "0");
  await expect(page.locator("[data-evolution-empty-note]")).toContainText(
    "Nessun dato nel periodo: l'evoluzione è vuota.",
  );
  await expect(page.locator("[data-evolution-month]")).toHaveCount(0);
  await expect(page.locator("[data-evolution-milestones-empty]")).toBeVisible();
});
