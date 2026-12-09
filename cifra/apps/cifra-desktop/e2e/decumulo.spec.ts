import { expect, test, type APIRequestContext, type Locator, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--decumulo&theme=light&density=comfortable";
const FULL_STORY = "/?mode=preview&story=schermate--decumulo-pieno&theme=dark&density=comfortable";
const DEPLETION_STORY =
  "/?mode=preview&story=schermate--decumulo-esaurimento&theme=light&density=comfortable";
const EMPTY_STORY = "/?mode=preview&story=schermate--decumulo-vuoto&theme=light&density=compact";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface Buckets {
  liquid: Money;
  invested: Money;
  pension: Money;
}

interface EngineYear {
  year: number;
  age: number | null;
  start: Money;
  target_spending: Money;
  withdrawal_rate: string | null;
  guardrail: string;
  effective_spending: Money;
  pension: Money;
  need: Money;
  total_return: Money;
  withdrawal: Money;
  withdrawal_by_bucket: Buckets;
  end: Money;
  end_by_bucket: Buckets;
  shortfall: Money;
}

interface EnginePlan {
  as_of: string;
  base: string;
  years: EngineYear[];
  totals: {
    effective_spending_total: Money;
    pension_total: Money;
    withdrawal_total: Money;
    return_total: Money;
    final_capital: Money;
    average_withdrawal: Money;
    average_effective_spending: Money;
    depletion_year: number | null;
    guard_high_years: number;
    guard_low_years: number;
  };
  annuity: {
    rate: string;
    annual_annuity: Money;
    average_withdrawal: Money;
    average_effective_spending: Money;
    final_capital: Money;
    years_covered: number;
  } | null;
  assumptions: {
    liquid: Money;
    invested: Money;
    pension: Money;
    net_worth: Money;
    non_withdrawable: Money;
    annual_expenses: Money;
    pension_monthly: Money;
    pension_start_year: number | null;
    net_return_percent: string;
    inflation_percent: string;
    horizon_years: number;
    guard_high_percent: string;
    guard_low_percent: string;
    cut_percent: string;
    boost_percent: string;
    order: string[];
    annuity_rate_percent: string | null;
    current_age: number | null;
  };
  rule: string;
  missing: string[];
  empty: boolean;
}

async function engine(
  request: APIRequestContext,
  body: Record<string, unknown>,
): Promise<EnginePlan> {
  const response = await request.post("/api/planning/decumulation", { data: body });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EnginePlan;
}

async function openStory(page: Page, story = STORY): Promise<void> {
  test.setTimeout(180_000);
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  const ready = page.locator('[data-decumulation-ready="1"]');
  await ready.waitFor({ state: "visible" });
}

async function inputValue(page: Page, label: string): Promise<string> {
  return page.locator("label", { hasText: label }).locator("input").inputValue();
}

async function selectValue(page: Page, label: string): Promise<string> {
  return page.locator("label", { hasText: label }).locator("select").inputValue();
}

/** La richiesta che la pagina ha appena inviato, letta dai campi del form. */
async function formRequest(page: Page, asOf: string): Promise<Record<string, unknown>> {
  const text = async (label: string): Promise<string | null> => {
    const value = (await inputValue(page, label)).trim();
    return value === "" ? null : value;
  };
  const number = async (label: string): Promise<number | null> => {
    const value = (await inputValue(page, label)).trim();
    if (value === "") return null;
    const parsed = Number(value.replace(",", "."));
    return Number.isFinite(parsed) ? parsed : null;
  };
  return {
    as_of: asOf,
    liquid: await text("Liquidità"),
    invested: await text("Investimenti"),
    pension: await text("Previdenza"),
    annual_expenses: await inputValue(page, "Spesa annua desiderata"),
    pension_monthly: await text("Pensione mensile"),
    pension_start_year: await number("Anno di inizio pensione"),
    net_return_percent: await inputValue(page, "Rendimento netto atteso %"),
    inflation_percent: await inputValue(page, "Inflazione %"),
    horizon_years: Number(await inputValue(page, "Orizzonte (anni)")),
    guard_high_percent: await inputValue(page, "Soglia di guardia alta %"),
    guard_low_percent: await inputValue(page, "Soglia di guardia bassa %"),
    cut_percent: await inputValue(page, "Taglio in caso di soglia alta %"),
    boost_percent: await inputValue(page, "Aumento in caso di soglia bassa %"),
    order: [
      await selectValue(page, "1° comparto"),
      await selectValue(page, "2° comparto"),
      await selectValue(page, "3° comparto"),
    ],
    annuity_rate_percent: await text("Tasso di rendita % (facoltativo)"),
    current_age: await number("Età oggi (facoltativa)"),
  };
}

async function checkYear(page: Page, year: EngineYear) {
  const row = page.locator(`[data-decumulation-year="${year.year}"]`);
  await expect(row).toHaveAttribute("data-decumulation-year-age", String(year.age ?? ""));
  await expect(row).toHaveAttribute(
    "data-decumulation-year-start-minor",
    String(year.start.minor),
  );
  await expect(row).toHaveAttribute(
    "data-decumulation-year-end-minor",
    String(year.end.minor),
  );
  await expect(row).toHaveAttribute(
    "data-decumulation-year-withdrawal-minor",
    String(year.withdrawal.minor),
  );
  await expect(row).toHaveAttribute(
    "data-decumulation-year-shortfall-minor",
    String(year.shortfall.minor),
  );
  await expect(row).toHaveAttribute("data-decumulation-year-guardrail", year.guardrail);
}

async function checkTotals(ready: Locator, data: EnginePlan) {
  await expect(ready).toHaveAttribute(
    "data-decumulation-final-minor",
    String(data.totals.final_capital.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-decumulation-depletion-year",
    data.totals.depletion_year === null ? "" : String(data.totals.depletion_year),
  );
  await expect(ready).toHaveAttribute("data-decumulation-years", String(data.years.length));
  await expect(ready).toHaveAttribute(
    "data-decumulation-empty",
    data.empty ? "1" : "0",
  );
}

test("PIA-6 decumulo: piano, totali e ipotesi sono quelli del motore", async ({ page }) => {
  await openStory(page);
  const ready = page.locator("[data-decumulation-ready]");
  const asOf = (await ready.getAttribute("data-decumulation-as-of"))!
    .split("/")
    .reverse()
    .join("-");
  const data = await engine(page.request, await formRequest(page, asOf));
  await checkTotals(ready, data);
  for (const year of [data.years[0]!, data.years[5]!, data.years[data.years.length - 1]!]) {
    await checkYear(page, year);
  }
  // I comparti effettivi e il patrimonio netto sono quelli del motore.
  expect(data.assumptions.net_worth.minor).toBeGreaterThan(0);
  expect(data.assumptions.non_withdrawable.minor).toBeGreaterThanOrEqual(0);
  expect(
    data.assumptions.liquid.minor +
      data.assumptions.invested.minor +
      data.assumptions.pension.minor +
      data.assumptions.non_withdrawable.minor,
  ).toBe(data.assumptions.net_worth.minor);
  // Il demo non semina `fire_config`: la pensione è assente e lo si dichiara.
  expect(data.missing.join(" ")).toContain("Pensione pubblica stimata non inserita");
  expect(data.missing.join(" ")).toContain("non prelevabile");
  await expect(page.locator("[data-decumulation-rule]")).toContainText(
    "soglie di guardia tagliano o aumentano la spesa",
  );
  await expect(page.locator("[data-decumulation-missing]")).toContainText(
    "Pensione pubblica stimata non inserita",
  );
  await expect(page.locator("[data-decumulation-curve]")).toHaveCount(1);
});

test("PIA-6 decumulo: la storia piena dichiara i totali del golden A §3.1", async ({
  page,
}) => {
  await openStory(page, FULL_STORY);
  const ready = page.locator("[data-decumulation-ready]");
  await expect(ready).toHaveAttribute("data-decumulation-final-minor", "44516388");
  await expect(ready).toHaveAttribute("data-decumulation-depletion-year", "");
  await expect(ready).toHaveAttribute("data-decumulation-years", "30");
  await expect(ready).toHaveAttribute("data-decumulation-empty", "0");

  const first = page.locator('[data-decumulation-year="1"]');
  await expect(first).toHaveAttribute("data-decumulation-year-age", "40");
  await expect(first).toHaveAttribute("data-decumulation-year-start-minor", "30000000");
  await expect(first).toHaveAttribute("data-decumulation-year-end-minor", "29040000");
  await expect(first).toHaveAttribute("data-decumulation-year-withdrawal-minor", "2160000");
  await expect(first).toHaveAttribute("data-decumulation-year-shortfall-minor", "0");
  await expect(first).toHaveAttribute("data-decumulation-year-guardrail", "alto");

  const sixth = page.locator('[data-decumulation-year="6"]');
  await expect(sixth).toHaveAttribute("data-decumulation-year-end-minor", "24918003");

  const last = page.locator('[data-decumulation-year="30"]');
  await expect(last).toHaveAttribute("data-decumulation-year-end-minor", "44516388");
  await expect(last).toHaveAttribute("data-decumulation-year-shortfall-minor", "0");

  await expect(page.locator("[data-decumulation-annuity]")).toHaveAttribute(
    "data-decumulation-annuity-annual-minor",
    "1500000",
  );
  await expect(page.locator("[data-decumulation-annuity]")).toHaveAttribute(
    "data-decumulation-annuity-years",
    "30",
  );
  await expect(page.getByText("445.163,88 €").first()).toBeVisible();
  await expect(page.getByText("876.270,49 €").first()).toBeVisible();
  await expect(page.getByText("15.000,00 €").first()).toBeVisible();
  await expect(page.locator("[data-decumulation-rule]")).toContainText(
    "soglie di guardia tagliano o aumentano la spesa",
  );
});

test("PIA-6 decumulo: la storia di esaurimento dichiara anno 10 e scoperto", async ({
  page,
}) => {
  await openStory(page, DEPLETION_STORY);
  const ready = page.locator("[data-decumulation-ready]");
  await expect(ready).toHaveAttribute("data-decumulation-depletion-year", "10");
  await expect(ready).toHaveAttribute("data-decumulation-final-minor", "0");
  await expect(ready).toHaveAttribute("data-decumulation-years", "30");

  const tenth = page.locator('[data-decumulation-year="10"]');
  await expect(tenth).toHaveAttribute("data-decumulation-year-end-minor", "0");
  await expect(tenth).toHaveAttribute("data-decumulation-year-withdrawal-minor", "1147287");
  await expect(tenth).toHaveAttribute("data-decumulation-year-shortfall-minor", "1434113");

  const eleventh = page.locator('[data-decumulation-year="11"]');
  await expect(eleventh).toHaveAttribute("data-decumulation-year-shortfall-minor", "2925587");
  await expect(page.locator("[data-decumulation-depletion-note]")).toContainText(
    "Capitale esaurito nell'anno 10",
  );
});

test("PIA-6 decumulo: l'archivio vuoto dichiara l'assenza di capitale", async ({ page }) => {
  await openStory(page, EMPTY_STORY);
  const ready = page.locator("[data-decumulation-ready]");
  await expect(ready).toHaveAttribute("data-decumulation-empty", "1");
  await expect(ready).toHaveAttribute("data-decumulation-final-minor", "0");
  await expect(ready).toHaveAttribute("data-decumulation-depletion-year", "1");
  await expect(page.locator("[data-decumulation-empty-note]")).toContainText(
    "Capitale iniziale zero",
  );
});
