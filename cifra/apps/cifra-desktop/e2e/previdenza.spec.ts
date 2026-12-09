import { expect, test, type APIRequestContext, type Locator, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--previdenza&theme=light&density=comfortable";
const FULL_STORY = "/?mode=preview&story=schermate--previdenza-pieno&theme=dark&density=comfortable";
const EMPTY_STORY = "/?mode=preview&story=schermate--previdenza-vuoto&theme=light&density=compact";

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

interface EngineHolding {
  label: string;
  section: string;
  initial_on: string;
  initial_value: Money;
  current_on: string;
  current_value: Money;
  points: EnginePoint[];
  growth: Money;
  growth_percent: string | null;
  days: number;
  years: string | null;
  average_linear_rate_per_year: Money | null;
  single_valuation: boolean;
}

interface EnginePension {
  as_of: string;
  base: string;
  tfr: EngineHolding[];
  pension_funds: EngineHolding[];
  totals: {
    initial: Money;
    current: Money;
    growth: Money;
    growth_percent: string | null;
  };
  public_pension: { monthly: Money; from_age: number; source: string } | null;
  rule: string;
  missing: string[];
  empty: boolean;
}

async function engine(request: APIRequestContext, asOf: string): Promise<EnginePension> {
  const response = await request.post("/api/wealth/pension", { data: { as_of: asOf } });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EnginePension;
}

async function openStory(page: Page, story = STORY): Promise<EnginePension | null> {
  test.setTimeout(180_000);
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  const ready = page.locator('[data-pension-ready="1"]');
  await ready.waitFor({ state: "visible" });
  if (story !== STORY) return null;
  const asOf = await ready.getAttribute("data-pension-as-of");
  return engine(page.request, asOf!.split("/").reverse().join("-"));
}

async function checkHolding(page: Page, holding: EngineHolding) {
  const card = page.locator(`[data-pension-holding="${holding.section}:${holding.label}"]`);
  await expect(card).toHaveAttribute(
    "data-pension-holding-initial-minor",
    String(holding.initial_value.minor),
  );
  await expect(card).toHaveAttribute("data-pension-holding-initial-on", holding.initial_on);
  await expect(card).toHaveAttribute(
    "data-pension-holding-current-minor",
    String(holding.current_value.minor),
  );
  await expect(card).toHaveAttribute("data-pension-holding-current-on", holding.current_on);
  await expect(card).toHaveAttribute(
    "data-pension-holding-growth-minor",
    String(holding.growth.minor),
  );
  await expect(card).toHaveAttribute(
    "data-pension-holding-growth-percent",
    holding.growth_percent ?? "",
  );
  await expect(card).toHaveAttribute(
    "data-pension-holding-rate-minor",
    holding.average_linear_rate_per_year ? String(holding.average_linear_rate_per_year.minor) : "",
  );
  await expect(card).toHaveAttribute("data-pension-holding-days", String(holding.days));
  await expect(card).toHaveAttribute("data-pension-holding-years", holding.years ?? "");
  await expect(card).toHaveAttribute("data-pension-holding-points", String(holding.points.length));
  await expect(card).toHaveAttribute(
    "data-pension-holding-single",
    holding.single_valuation ? "1" : "0",
  );
  for (const point of holding.points) {
    const row = card.locator(`[data-pension-point="${point.valued_on}"]`);
    await expect(row).toHaveAttribute(
      "data-pension-point-value-minor",
      String(point.value.minor),
    );
    await expect(row).toHaveAttribute(
      "data-pension-point-change-minor",
      point.change ? String(point.change.minor) : "",
    );
    await expect(row).toHaveAttribute(
      "data-pension-point-days",
      point.days_since_previous === null ? "" : String(point.days_since_previous),
    );
  }
}

async function checkTotals(ready: Locator, data: EnginePension) {
  await expect(ready).toHaveAttribute(
    "data-pension-totals-initial-minor",
    String(data.totals.initial.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-pension-totals-current-minor",
    String(data.totals.current.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-pension-totals-growth-minor",
    String(data.totals.growth.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-pension-totals-growth-percent",
    data.totals.growth_percent ?? "",
  );
  await expect(ready).toHaveAttribute("data-pension-tfr-count", String(data.tfr.length));
  await expect(ready).toHaveAttribute(
    "data-pension-funds-count",
    String(data.pension_funds.length),
  );
  await expect(ready).toHaveAttribute("data-pension-empty", data.empty ? "1" : "0");
  await expect(ready).toHaveAttribute(
    "data-pension-public-present",
    data.public_pension ? "1" : "0",
  );
  await expect(ready).toHaveAttribute(
    "data-pension-public-monthly-minor",
    data.public_pension ? String(data.public_pension.monthly.minor) : "",
  );
  await expect(ready).toHaveAttribute(
    "data-pension-public-from-age",
    data.public_pension ? String(data.public_pension.from_age) : "",
  );
}

test("PAT-5 previdenza: cifre, curve e totali sono quelli del motore", async ({ page }) => {
  const data = (await openStory(page))!;
  const ready = page.locator("[data-pension-ready]");
  await checkTotals(ready, data);
  for (const holding of data.tfr) {
    await checkHolding(page, holding);
  }
  await page.getByRole("button", { name: "Fondo pensione" }).click();
  for (const holding of data.pension_funds) {
    await checkHolding(page, holding);
  }
  if (data.pension_funds.length === 0) {
    await expect(page.locator("[data-pension-section-empty]")).toContainText(
      "Nessun bene in questa sezione.",
    );
  }
  if (data.public_pension) {
    await expect(page.locator("[data-pension-public-row]")).toContainText(
      "Pensione pubblica stimata",
    );
  } else {
    await expect(page.locator("[data-pension-public-missing]")).toContainText(
      "Pensione pubblica stimata non inserita",
    );
  }
  await expect(page.locator("[data-pension-rule]")).toContainText("senza stime né proiezioni");
});

test("PAT-5 previdenza: la storia piena dichiara i totali del golden §3", async ({ page }) => {
  await openStory(page, FULL_STORY);
  const ready = page.locator("[data-pension-ready]");
  await expect(ready).toHaveAttribute("data-pension-totals-initial-minor", "1800000");
  await expect(ready).toHaveAttribute("data-pension-totals-current-minor", "2770000");
  await expect(ready).toHaveAttribute("data-pension-totals-growth-minor", "970000");
  await expect(ready).toHaveAttribute(
    "data-pension-totals-growth-percent",
    "0.5388888888888888888888888889",
  );
  await expect(ready).toHaveAttribute("data-pension-tfr-count", "1");
  await expect(ready).toHaveAttribute("data-pension-funds-count", "1");
  await expect(ready).toHaveAttribute("data-pension-empty", "0");
  await expect(ready).toHaveAttribute("data-pension-public-present", "1");
  await expect(ready).toHaveAttribute("data-pension-public-monthly-minor", "180000");
  await expect(ready).toHaveAttribute("data-pension-public-from-age", "67");

  const tfr = page.locator('[data-pension-holding="tfr:TFR maturato"]');
  await expect(tfr).toHaveAttribute("data-pension-holding-initial-minor", "1000000");
  await expect(tfr).toHaveAttribute("data-pension-holding-initial-on", "01/01/2024");
  await expect(tfr).toHaveAttribute("data-pension-holding-current-minor", "1730000");
  await expect(tfr).toHaveAttribute("data-pension-holding-current-on", "30/11/2026");
  await expect(tfr).toHaveAttribute("data-pension-holding-growth-minor", "730000");
  await expect(tfr).toHaveAttribute("data-pension-holding-growth-percent", "0.73");
  await expect(tfr).toHaveAttribute("data-pension-holding-rate-minor", "250594");
  await expect(tfr).toHaveAttribute("data-pension-holding-days", "1064");
  await expect(tfr).toHaveAttribute(
    "data-pension-holding-years",
    "2.913073237508555783709787817",
  );
  await expect(tfr).toHaveAttribute("data-pension-holding-points", "4");
  await expect(tfr.locator('[data-pension-point="31/12/2024"]')).toHaveAttribute(
    "data-pension-point-change-minor",
    "240000",
  );
  await expect(tfr.locator('[data-pension-point="31/12/2025"]')).toHaveAttribute(
    "data-pension-point-change-minor",
    "270000",
  );
  await expect(tfr.locator('[data-pension-point="30/11/2026"]')).toHaveAttribute(
    "data-pension-point-change-minor",
    "220000",
  );
  await expect(tfr.locator('[data-pension-point="30/11/2026"]')).toHaveAttribute(
    "data-pension-point-days",
    "334",
  );

  await expect(page.getByText("17.300,00 €").first()).toBeVisible();
  await expect(page.getByText("+7.300,00 €").first()).toBeVisible();
  await expect(page.getByText("+73 %").first()).toBeVisible();
  await expect(page.getByText("1.800,00 €").first()).toBeVisible();
  await expect(page.getByText("67 anni").first()).toBeVisible();
  await expect(page.locator("[data-pension-public-row]")).toContainText(
    "inserita dall'utente nella simulazione FIRE",
  );
  await expect(page.locator("[data-pension-missing]")).toContainText(
    "Versamenti, rendimento e costi del fondo pensione",
  );
  await expect(page.locator("[data-pension-missing]")).toContainText("stesso nome");

  await page.getByRole("button", { name: "Fondo pensione" }).click();
  const fund = page.locator('[data-pension-holding="fondo_pensione:Fondo pensione"]');
  await expect(fund).toHaveAttribute("data-pension-holding-initial-minor", "800000");
  await expect(fund).toHaveAttribute("data-pension-holding-current-minor", "1040000");
  await expect(fund).toHaveAttribute("data-pension-holding-growth-minor", "240000");
  await expect(fund).toHaveAttribute("data-pension-holding-growth-percent", "0.30");
  await expect(fund).toHaveAttribute("data-pension-holding-rate-minor", "82387");
  await expect(fund).toHaveAttribute("data-pension-holding-points", "3");
  await expect(fund.locator('[data-pension-point="31/12/2025"]')).toHaveAttribute(
    "data-pension-point-change-minor",
    "160000",
  );
  await expect(fund.locator('[data-pension-point="31/12/2025"]')).toHaveAttribute(
    "data-pension-point-days",
    "730",
  );
});

test("PAT-5 previdenza: l'archivio vuoto dichiara l'assenza di beni", async ({ page }) => {
  await openStory(page, EMPTY_STORY);
  const ready = page.locator("[data-pension-ready]");
  await expect(ready).toHaveAttribute("data-pension-tfr-count", "0");
  await expect(ready).toHaveAttribute("data-pension-funds-count", "0");
  await expect(ready).toHaveAttribute("data-pension-empty", "1");
  await expect(ready).toHaveAttribute("data-pension-totals-growth-minor", "0");
  await expect(ready).toHaveAttribute("data-pension-public-present", "0");
  await expect(page.locator("[data-pension-empty-note]")).toContainText(
    "Nessun TFR né fondo pensione in archivio",
  );
  await expect(page.locator("[data-pension-public-missing]")).toContainText(
    "Pensione pubblica stimata non inserita",
  );
  await expect(page.locator("[data-pension-holding]")).toHaveCount(0);
});
