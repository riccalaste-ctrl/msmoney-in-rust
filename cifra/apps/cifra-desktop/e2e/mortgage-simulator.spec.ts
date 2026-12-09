import { expect, test, type APIRequestContext, type Locator, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--simulatore-mutui&theme=light&density=comfortable";
const FULL_STORY = "/?mode=preview&story=schermate--simulatore-mutui-pieno&theme=dark&density=comfortable";
const SURROGA_STORY =
  "/?mode=preview&story=schermate--simulatore-mutui-surroga&theme=light&density=comfortable";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--simulatore-mutui-vuoto&theme=light&density=compact";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EngineScenario {
  kind: string;
  payment: Money;
  months: number;
  interest_remaining: Money;
  total_due: Money;
  saving: Money;
  months_saved: number;
  breakeven_month: number | null;
  payment_delta: Money;
}

interface EngineComparison {
  as_of: string;
  base: string;
  loan_id: string | null;
  loan_name: string | null;
  scenarios: EngineScenario[];
  invest: {
    amount: Money;
    future_value: Money;
    gain: Money;
    prepay_saving: Money;
    outcome: string;
  } | null;
  assumptions: {
    prepay_amount: Money;
    prepay_mode: string;
    subrogation_rate_percent: string | null;
    subrogation_months: number | null;
    subrogation_costs: Money;
    new_rate_percent: string | null;
    expected_return_percent: string;
  };
  schedule: {
    index: number;
    due_on: string;
    payment: Money;
    interest: Money;
    principal: Money;
    balance: Money;
    paid: boolean;
  }[];
  total_installments: number;
  truncated: boolean;
  rule: string;
  missing: string[];
  empty: boolean;
}

async function engine(
  request: APIRequestContext,
  body: Record<string, unknown>,
): Promise<EngineComparison> {
  const response = await request.post("/api/planning/mortgage-simulator", { data: body });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineComparison;
}

async function openStory(page: Page, story = STORY): Promise<void> {
  test.setTimeout(180_000);
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  const ready = page.locator('[data-mortgage-simulator-ready="1"]');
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
    loan_id: await selectValue(page, "Debito"),
    prepay_amount: await text("Importo da estinguere"),
    prepay_mode: await selectValue(page, "Modalità estinzione parziale"),
    subrogation_rate_percent: await text("Nuovo TAN di surroga %"),
    subrogation_months: await number("Nuova durata di surroga (mesi)"),
    subrogation_costs: await text("Costi di surroga"),
    new_rate_percent: await text("Nuovo TAN (tasso variabile) %"),
    expected_return_percent: await text("Rendimento netto atteso %"),
  };
}

async function checkScenario(page: Page, scenario: EngineScenario) {
  const row = page.locator(`[data-mortgage-scenario="${scenario.kind}"]`);
  await expect(row).toHaveAttribute(
    "data-mortgage-scenario-payment-minor",
    String(scenario.payment.minor),
  );
  await expect(row).toHaveAttribute("data-mortgage-scenario-months", String(scenario.months));
  await expect(row).toHaveAttribute(
    "data-mortgage-scenario-interest-minor",
    String(scenario.interest_remaining.minor),
  );
  await expect(row).toHaveAttribute(
    "data-mortgage-scenario-total-minor",
    String(scenario.total_due.minor),
  );
  await expect(row).toHaveAttribute(
    "data-mortgage-scenario-saving-minor",
    String(scenario.saving.minor),
  );
  await expect(row).toHaveAttribute(
    "data-mortgage-scenario-months-saved",
    String(scenario.months_saved),
  );
  await expect(row).toHaveAttribute(
    "data-mortgage-scenario-breakeven-month",
    scenario.breakeven_month === null ? "" : String(scenario.breakeven_month),
  );
}

async function checkSummary(ready: Locator, data: EngineComparison) {
  await expect(ready).toHaveAttribute(
    "data-mortgage-simulator-scenarios",
    String(data.scenarios.length),
  );
  await expect(ready).toHaveAttribute(
    "data-mortgage-simulator-empty",
    data.empty ? "1" : "0",
  );
  await expect(ready).toHaveAttribute("data-mortgage-simulator-loan", data.loan_name ?? "");
}

test("PIA-7 simulatore mutui: confronto, ipotesi e piano sono quelli del motore", async ({
  page,
}) => {
  await openStory(page);
  const ready = page.locator("[data-mortgage-simulator-ready]");
  const asOf = (await ready.getAttribute("data-mortgage-simulator-as-of"))!
    .split("/")
    .reverse()
    .join("-");
  const data = await engine(page.request, await formRequest(page, asOf));
  await checkSummary(ready, data);
  expect(data.loan_name).toBe("Mutuo casa");
  for (const scenario of data.scenarios) {
    await checkScenario(page, scenario);
  }
  if (data.invest) {
    const invest = page.locator("[data-mortgage-invest]");
    await expect(invest).toHaveAttribute("data-mortgage-invest-outcome", data.invest.outcome);
    await expect(invest).toHaveAttribute(
      "data-mortgage-invest-future-minor",
      String(data.invest.future_value.minor),
    );
    await expect(invest).toHaveAttribute(
      "data-mortgage-invest-gain-minor",
      String(data.invest.gain.minor),
    );
  }
  // Il piano residuo è quello di PAT-6: rata 1 pagata, ultima da pagare.
  const first = page.locator('[data-mortgage-installment="1"]');
  await expect(first).toHaveAttribute("data-mortgage-installment-paid", "1");
  const last = page.locator(`[data-mortgage-installment="${data.total_installments}"]`);
  await expect(last).toHaveAttribute("data-mortgage-installment-paid", "0");
  await expect(last).toHaveAttribute("data-mortgage-installment-balance-minor", "0");
  await expect(page.locator("[data-mortgage-simulator-rule]")).toContainText(
    "I costi di surroga sono quelli inseriti da te",
  );
  await expect(page.locator("[data-mortgage-simulator-missing]")).toContainText(
    "Tasse e penali non calcolate",
  );
});

test("PIA-7 simulatore mutui: la storia piena dichiara gli scenari del golden A §3.1", async ({
  page,
}) => {
  await openStory(page, FULL_STORY);
  const ready = page.locator("[data-mortgage-simulator-ready]");
  await expect(ready).toHaveAttribute("data-mortgage-simulator-scenarios", "4");
  await expect(ready).toHaveAttribute("data-mortgage-simulator-empty", "0");
  await expect(ready).toHaveAttribute("data-mortgage-simulator-loan", "Mutuo casa");

  const base = page.locator('[data-mortgage-scenario="base"]');
  await expect(base).toHaveAttribute("data-mortgage-scenario-payment-minor", "101639");
  await expect(base).toHaveAttribute("data-mortgage-scenario-months", "216");
  await expect(base).toHaveAttribute("data-mortgage-scenario-interest-minor", "5281723");

  const partial = page.locator('[data-mortgage-scenario="partial"]');
  await expect(partial).toHaveAttribute("data-mortgage-scenario-months", "183");
  await expect(partial).toHaveAttribute("data-mortgage-scenario-saving-minor", "1403432");
  await expect(partial).toHaveAttribute("data-mortgage-scenario-months-saved", "33");

  const full = page.locator('[data-mortgage-scenario="full"]');
  await expect(full).toHaveAttribute("data-mortgage-scenario-saving-minor", "5281723");
  await expect(full).toHaveAttribute("data-mortgage-scenario-months", "0");

  const sub = page.locator('[data-mortgage-scenario="subrogation"]');
  await expect(sub).toHaveAttribute("data-mortgage-scenario-payment-minor", "95132");
  await expect(sub).toHaveAttribute("data-mortgage-scenario-saving-minor", "1255579");
  await expect(sub).toHaveAttribute("data-mortgage-scenario-breakeven-month", "24");

  const invest = page.locator("[data-mortgage-invest]");
  await expect(invest).toHaveAttribute("data-mortgage-invest-outcome", "investire");
  await expect(invest).toHaveAttribute("data-mortgage-invest-future-minor", "4103950");
  await expect(invest).toHaveAttribute("data-mortgage-invest-gain-minor", "2103950");

  await expect(page.getByText("166.724,03 €").first()).toBeVisible();
  await expect(page.getByText("14.034,32 €").first()).toBeVisible();
  await expect(page.getByText("12.555,79 €").first()).toBeVisible();
  await expect(page.getByText("41.039,50 €").first()).toBeVisible();
  await expect(page.locator("[data-mortgage-simulator-rule]")).toContainText(
    "I costi di surroga sono quelli inseriti da te",
  );
});

test("PIA-7 simulatore mutui: la storia surroga dichiara la trappola della rata bassa", async ({
  page,
}) => {
  await openStory(page, SURROGA_STORY);
  const ready = page.locator("[data-mortgage-simulator-ready]");
  await expect(ready).toHaveAttribute("data-mortgage-simulator-scenarios", "4");

  const sub = page.locator('[data-mortgage-scenario="subrogation"]');
  await expect(sub).toHaveAttribute("data-mortgage-scenario-payment-minor", "87538");
  await expect(sub).toHaveAttribute("data-mortgage-scenario-saving-minor", "795138");
  await expect(sub).toHaveAttribute("data-mortgage-scenario-breakeven-month", "11");

  const partial = page.locator('[data-mortgage-scenario="partial"]');
  await expect(partial).toHaveAttribute("data-mortgage-scenario-saving-minor", "1403432");
  await expect(page.getByText("7.951,38 €").first()).toBeVisible();
});

test("PIA-7 simulatore mutui: l'archivio vuoto dichiara l'assenza di debiti", async ({
  page,
}) => {
  await openStory(page, EMPTY_STORY);
  const ready = page.locator("[data-mortgage-simulator-ready]");
  await expect(ready).toHaveAttribute("data-mortgage-simulator-empty", "1");
  await expect(ready).toHaveAttribute("data-mortgage-simulator-scenarios", "0");
  await expect(page.locator("[data-mortgage-simulator-empty-note]")).toContainText(
    "Nessun debito da confrontare",
  );
});
