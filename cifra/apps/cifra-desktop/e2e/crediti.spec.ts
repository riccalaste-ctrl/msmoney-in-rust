import { expect, test, type APIRequestContext, type Locator, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--crediti&theme=light&density=comfortable";
const FULL_STORY = "/?mode=preview&story=schermate--crediti-pieno&theme=dark&density=comfortable";
const EMPTY_STORY = "/?mode=preview&story=schermate--crediti-vuoto&theme=light&density=compact";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EnginePoint {
  valued_on: string;
  value: Money;
  change: Money | null;
  days_since_previous: number | null;
}

interface EngineCredit {
  label: string;
  initial_on: string;
  initial_value: Money;
  current_on: string;
  current_value: Money;
  points: EnginePoint[];
  change: Money;
  change_percent: string | null;
  days: number;
  years: string | null;
  average_linear_rate_per_year: Money | null;
  single_valuation: boolean;
}

interface EngineCredits {
  as_of: string;
  base: string;
  credits: EngineCredit[];
  totals: {
    initial: Money;
    current: Money;
    change: Money;
    change_percent: string | null;
  };
  rule: string;
  missing: string[];
  empty: boolean;
}

async function engine(request: APIRequestContext, asOf: string): Promise<EngineCredits> {
  const response = await request.post("/api/wealth/credits", { data: { as_of: asOf } });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineCredits;
}

async function openStory(page: Page, story = STORY): Promise<EngineCredits | null> {
  test.setTimeout(180_000);
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  const ready = page.locator('[data-credits-ready="1"]');
  await ready.waitFor({ state: "visible" });
  if (story !== STORY) return null;
  const asOf = await ready.getAttribute("data-credits-as-of");
  return engine(page.request, asOf!.split("/").reverse().join("-"));
}

async function checkCredit(page: Page, credit: EngineCredit) {
  const card = page.locator(`[data-credits-credit="${credit.label}"]`);
  await expect(card).toHaveAttribute(
    "data-credits-credit-initial-minor",
    String(credit.initial_value.minor),
  );
  await expect(card).toHaveAttribute("data-credits-credit-initial-on", credit.initial_on);
  await expect(card).toHaveAttribute(
    "data-credits-credit-current-minor",
    String(credit.current_value.minor),
  );
  await expect(card).toHaveAttribute("data-credits-credit-current-on", credit.current_on);
  await expect(card).toHaveAttribute(
    "data-credits-credit-change-minor",
    String(credit.change.minor),
  );
  await expect(card).toHaveAttribute(
    "data-credits-credit-change-percent",
    credit.change_percent ?? "",
  );
  await expect(card).toHaveAttribute(
    "data-credits-credit-rate-minor",
    credit.average_linear_rate_per_year ? String(credit.average_linear_rate_per_year.minor) : "",
  );
  await expect(card).toHaveAttribute("data-credits-credit-days", String(credit.days));
  await expect(card).toHaveAttribute("data-credits-credit-years", credit.years ?? "");
  await expect(card).toHaveAttribute("data-credits-credit-points", String(credit.points.length));
  await expect(card).toHaveAttribute(
    "data-credits-credit-single",
    credit.single_valuation ? "1" : "0",
  );
  for (const point of credit.points) {
    const row = card.locator(`[data-credits-point="${point.valued_on}"]`);
    await expect(row).toHaveAttribute(
      "data-credits-point-value-minor",
      String(point.value.minor),
    );
    await expect(row).toHaveAttribute(
      "data-credits-point-change-minor",
      point.change ? String(point.change.minor) : "",
    );
    await expect(row).toHaveAttribute(
      "data-credits-point-days",
      point.days_since_previous === null ? "" : String(point.days_since_previous),
    );
  }
}

async function checkTotals(ready: Locator, data: EngineCredits) {
  await expect(ready).toHaveAttribute(
    "data-credits-totals-initial-minor",
    String(data.totals.initial.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-credits-totals-current-minor",
    String(data.totals.current.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-credits-totals-change-minor",
    String(data.totals.change.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-credits-totals-change-percent",
    data.totals.change_percent ?? "",
  );
  await expect(ready).toHaveAttribute("data-credits-count", String(data.credits.length));
  await expect(ready).toHaveAttribute("data-credits-empty", data.empty ? "1" : "0");
}

test("PAT-8 crediti: cifre, curve e totali sono quelli del motore", async ({ page }) => {
  const data = (await openStory(page))!;
  const ready = page.locator("[data-credits-ready]");
  await checkTotals(ready, data);
  for (const credit of data.credits) {
    await checkCredit(page, credit);
  }
  await expect(page.locator("[data-credits-rule]")).toContainText("senza stime di recuperabilità");
  await expect(page.locator("[data-credits-missing]")).toContainText("Veicoli e beni durevoli");
  await expect(page.locator("[data-credits-missing]")).toContainText("recuperabilità");
  // Il demo non semina crediti: la storia live è vuota.
  expect(data.empty).toBe(true);
  expect(data.credits).toEqual([]);
  await expect(page.locator("[data-credits-empty-note]")).toContainText(
    "Nessun credito in archivio",
  );
  await expect(page.locator("[data-credits-missing]")).toContainText("Nessun credito registrato.");
});

test("PAT-8 crediti: la storia piena dichiara i totali del golden §3", async ({ page }) => {
  await openStory(page, FULL_STORY);
  const ready = page.locator("[data-credits-ready]");
  await expect(ready).toHaveAttribute("data-credits-totals-initial-minor", "700000");
  await expect(ready).toHaveAttribute("data-credits-totals-current-minor", "300000");
  await expect(ready).toHaveAttribute("data-credits-totals-change-minor", "-400000");
  await expect(ready).toHaveAttribute(
    "data-credits-totals-change-percent",
    "-0.5714285714285714285714285714",
  );
  await expect(ready).toHaveAttribute("data-credits-count", "2");
  await expect(ready).toHaveAttribute("data-credits-empty", "0");

  const marco = page.locator('[data-credits-credit="Prestito a Marco"]');
  await expect(marco).toHaveAttribute("data-credits-credit-initial-minor", "500000");
  await expect(marco).toHaveAttribute("data-credits-credit-initial-on", "01/01/2025");
  await expect(marco).toHaveAttribute("data-credits-credit-current-minor", "100000");
  await expect(marco).toHaveAttribute("data-credits-credit-current-on", "30/11/2026");
  await expect(marco).toHaveAttribute("data-credits-credit-change-minor", "-400000");
  await expect(marco).toHaveAttribute("data-credits-credit-change-percent", "-0.8");
  await expect(marco).toHaveAttribute("data-credits-credit-rate-minor", "-209312");
  await expect(marco).toHaveAttribute("data-credits-credit-days", "698");
  await expect(marco).toHaveAttribute(
    "data-credits-credit-years",
    "1.911019849418206707734428474",
  );
  await expect(marco).toHaveAttribute("data-credits-credit-points", "4");
  await expect(marco.locator('[data-credits-point="30/06/2025"]')).toHaveAttribute(
    "data-credits-point-change-minor",
    "-100000",
  );
  await expect(marco.locator('[data-credits-point="30/06/2025"]')).toHaveAttribute(
    "data-credits-point-days",
    "180",
  );
  await expect(marco.locator('[data-credits-point="31/12/2025"]')).toHaveAttribute(
    "data-credits-point-change-minor",
    "-150000",
  );
  await expect(marco.locator('[data-credits-point="31/12/2025"]')).toHaveAttribute(
    "data-credits-point-days",
    "184",
  );
  await expect(marco.locator('[data-credits-point="30/11/2026"]')).toHaveAttribute(
    "data-credits-point-change-minor",
    "-150000",
  );
  await expect(marco.locator('[data-credits-point="30/11/2026"]')).toHaveAttribute(
    "data-credits-point-days",
    "334",
  );

  const anticipo = page.locator('[data-credits-credit="Anticipo fornitore"]');
  await expect(anticipo).toHaveAttribute("data-credits-credit-initial-minor", "200000");
  await expect(anticipo).toHaveAttribute("data-credits-credit-initial-on", "01/03/2025");
  await expect(anticipo).toHaveAttribute("data-credits-credit-current-minor", "200000");
  await expect(anticipo).toHaveAttribute("data-credits-credit-change-minor", "0");
  await expect(anticipo).toHaveAttribute("data-credits-credit-change-percent", "0");
  await expect(anticipo).toHaveAttribute("data-credits-credit-rate-minor", "0");
  await expect(anticipo).toHaveAttribute("data-credits-credit-days", "639");
  await expect(anticipo).toHaveAttribute("data-credits-credit-points", "2");

  await expect(page.getByText("1.000,00 €").first()).toBeVisible();
  await expect(page.getByText("-4.000,00 €").first()).toBeVisible();
  await expect(page.getByText("-80 %").first()).toBeVisible();
  await expect(page.getByText("-2.093,12 €").first()).toBeVisible();
  await expect(page.getByText("-57,14 %").first()).toBeVisible();
  await expect(page.locator("[data-credits-rule]")).toContainText("senza stime di recuperabilità");
  await expect(page.locator("[data-credits-missing]")).toContainText("Veicoli e beni durevoli");
  await expect(page.locator("[data-credits-missing]")).toContainText("recuperabilità");
  await expect(page.locator("[data-credits-missing]")).toContainText("stesso nome");
});

test("PAT-8 crediti: l'archivio vuoto dichiara l'assenza di crediti", async ({ page }) => {
  await openStory(page, EMPTY_STORY);
  const ready = page.locator("[data-credits-ready]");
  await expect(ready).toHaveAttribute("data-credits-count", "0");
  await expect(ready).toHaveAttribute("data-credits-empty", "1");
  await expect(ready).toHaveAttribute("data-credits-totals-change-minor", "0");
  await expect(ready).toHaveAttribute("data-credits-totals-change-percent", "");
  await expect(page.locator("[data-credits-empty-note]")).toContainText(
    "Nessun credito in archivio",
  );
  await expect(page.locator("[data-credits-missing]")).toContainText("Nessun credito registrato.");
  await expect(page.locator("[data-credits-credit]")).toHaveCount(0);
});
