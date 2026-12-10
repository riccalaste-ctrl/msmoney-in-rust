import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

test.describe.configure({ mode: "serial" });

const STORY = "/?mode=preview&story=schermate--scenari&theme=light&density=comfortable";
const FULL_STORY =
  "/?mode=preview&story=schermate--scenari-pieni&theme=dark&density=comfortable";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--scenari-vuoti&theme=light&density=compact";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EngineShock {
  id: string;
  kind: string;
  kind_label: string;
  amount: Money | null;
  pct: string | null;
  start_year: number;
  duration_years: number | null;
  recovery_pct: string | null;
  recovery_year: number | null;
}

interface EngineScenario {
  id: string;
  name: string;
  note: string;
  shocks: EngineShock[];
}

interface EngineYear {
  year: number;
  calendar_year: number;
  start: Money;
  income: Money;
  spending: Money;
  total_return: Money;
  capital_events: Money;
  end: Money;
  shortfall: Money;
  plan_end: Money;
  active_shocks: string[];
}

interface EngineRun {
  label: string;
  scenario: EngineScenario | null;
  years: EngineYear[];
  totals: {
    income_total: Money;
    spending_total: Money;
    return_total: Money;
    capital_total: Money;
    shortfall_total: Money;
    final_capital: Money;
    final_real: Money;
    plan_final: Money;
    plan_final_real: Money;
    impact: Money;
    plan_final_at_scenario_rates: Money;
    impact_at_scenario_rates: Money;
    first_below_plan_year: number | null;
    depletion_year: number | null;
  };
  adjustments: {
    year: number;
    income_delta: Money;
    spending_delta: Money;
    capital_delta: Money;
  }[];
  plan_adjustments: {
    year: number;
    income_delta: Money;
    spending_delta: Money;
    capital_delta: Money;
  }[];
  decomposition: { shock_id: string; label: string; impact: Money }[];
  interaction: Money;
  excluded: EngineShock[];
  rule: string;
  missing: string[];
  empty: boolean;
}

interface EngineCompare {
  as_of: string;
  base: string;
  run_a: EngineRun;
  run_b: EngineRun;
  delta_final: Money;
  monte_carlo: unknown | null;
  scenarios: EngineScenario[];
  presets: EngineScenario[];
  assumptions: {
    initial_capital: Money;
    net_worth: Money;
    non_withdrawable: Money;
    base_income: Money;
    base_spending: Money;
    income_window: string;
    net_return_percent: string;
    inflation_percent: string;
    horizon_years: number;
  };
  missing: string[];
}

async function engine(
  request: APIRequestContext,
  body: Record<string, unknown>,
): Promise<EngineCompare> {
  const response = await request.post("/api/planning/scenarios/compare", { data: body });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineCompare;
}

async function openStory(page: Page, story = STORY): Promise<void> {
  test.setTimeout(180_000);
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  const ready = page.locator('[data-scenarios-ready="1"]');
  await ready.waitFor({ state: "visible" });
}

async function asOfIso(page: Page): Promise<string> {
  const ready = page.locator("[data-scenarios-ready]");
  const asOf = (await ready.getAttribute("data-scenarios-as-of"))!;
  return asOf.split("/").reverse().join("-");
}

/**
 * La pagina e il motore, con gli stessi default del vault (orizzonte 20 anni).
 * La pagina seleziona da sola B = primo scenario salvato: il confronto del
 * motore usa lo stesso identificativo.
 */
async function expectScreenMatchesEngine(page: Page): Promise<EngineCompare> {
  const asOf = await asOfIso(page);
  const listed = await engine(page.request, {
    as_of: asOf,
    horizon_years: 20,
    events: [],
  });
  expect(listed.scenarios.length).toBeGreaterThan(0);
  const first = listed.scenarios[0]!;
  // Attesa della selezione automatica di B da parte della pagina.
  await expect(page.locator("[data-scenarios-ready]")).toHaveAttribute(
    "data-scenarios-b",
    first.name,
  );
  const data = await engine(page.request, {
    as_of: asOf,
    horizon_years: 20,
    events: [],
    scenario_b_id: first.id,
  });
  const ready = page.locator("[data-scenarios-ready]");
  await expect(ready).toHaveAttribute("data-scenarios-as-of", data.as_of);
  await expect(ready).toHaveAttribute("data-scenarios-a", data.run_a.label);
  await expect(ready).toHaveAttribute("data-scenarios-b", data.run_b.label);
  await expect(ready).toHaveAttribute(
    "data-scenarios-final-minor",
    String(data.run_b.totals.final_capital.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-scenarios-impact-minor",
    String(data.run_b.totals.impact.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-scenarios-saved-count",
    String(data.scenarios.length),
  );
  await expect(page.locator("[data-scenarios-year]")).toHaveCount(data.run_b.years.length);
  for (const year of data.run_b.years) {
    const row = page.locator(`[data-scenarios-year="${year.year}"]`);
    await expect(row).toHaveAttribute("data-scenarios-year-calendar", String(year.calendar_year));
    const plan = data.run_a.years[year.year - 1]!;
    await expect(row).toHaveAttribute("data-scenarios-year-a-minor", String(plan.end.minor));
    await expect(row).toHaveAttribute("data-scenarios-year-b-minor", String(year.end.minor));
    await expect(row).toHaveAttribute(
      "data-scenarios-year-diff-minor",
      String(year.end.minor - plan.end.minor),
    );
    await expect(row).toHaveAttribute(
      "data-scenarios-year-shocks",
      year.active_shocks.join(","),
    );
  }
  await expect(page.locator("[data-scenarios-saved]")).toHaveCount(data.scenarios.length);
  for (const scenario of data.scenarios) {
    const row = page.locator(`[data-scenarios-saved="${scenario.id}"]`);
    await expect(row).toHaveAttribute("data-scenarios-saved-name", scenario.name);
    await expect(row).toHaveAttribute(
      "data-scenarios-saved-shocks",
      String(scenario.shocks.length),
    );
  }
  await expect(page.locator("[data-scenarios-rule]")).toContainText(data.run_b.rule.slice(0, 40));
  return data;
}

test("PIA-9 scenari: confronto, anni e ipotesi sono quelli del motore", async ({ page }) => {
  await openStory(page);
  const data = await expectScreenMatchesEngine(page);
  // Default del vault: patrimonio netto del demo, due scenari del seed.
  expect(data.assumptions.net_worth.minor).toBe(20513541);
  expect(data.assumptions.initial_capital.minor).toBe(20513541);
  expect(data.scenarios.map((scenario) => scenario.name)).toEqual([
    "Crollo dei mercati",
    "Perdita del lavoro",
  ]);
  expect(data.presets.map((scenario) => scenario.name)).toEqual([
    "Perdita del lavoro",
    "Crollo dei mercati",
    "Inflazione alta",
  ]);
  expect(data.run_b.label).toBe("Crollo dei mercati");
  expect(data.run_b.totals.impact.minor).toBeLessThan(0);
  expect(data.run_b.totals.depletion_year).toBeNull();
  expect(data.run_b.missing.join(" ")).toContain(
    "Tasse su eredità, vendite e redditi non calcolate",
  );
});

test("PIA-9 scenari: la storia piena dichiara gli anni del golden A §3.1", async ({
  page,
}) => {
  await openStory(page, FULL_STORY);
  const ready = page.locator("[data-scenarios-ready]");
  await expect(ready).toHaveAttribute("data-scenarios-a", "Piano");
  await expect(ready).toHaveAttribute("data-scenarios-b", "Tre shock");
  await expect(ready).toHaveAttribute("data-scenarios-final-minor", "12715389");
  await expect(ready).toHaveAttribute("data-scenarios-impact-minor", "-13068559");

  const year5 = page.locator('[data-scenarios-year="5"]');
  await expect(year5).toHaveAttribute("data-scenarios-year-a-minor", "21922535");
  await expect(year5).toHaveAttribute("data-scenarios-year-b-minor", "20651120");
  await expect(year5).toHaveAttribute("data-scenarios-year-diff-minor", "-1271415");
  const year6 = page.locator('[data-scenarios-year="6"]');
  await expect(year6).toHaveAttribute("data-scenarios-year-b-minor", "16336184");
  await expect(year6).toHaveAttribute(
    "data-scenarios-year-shocks",
    "shock-perdita-reddito,shock-crollo,shock-inflazione",
  );
  const year8 = page.locator('[data-scenarios-year="8"]');
  await expect(year8).toHaveAttribute("data-scenarios-year-b-minor", "23874713");
  const year15 = page.locator('[data-scenarios-year="15"]');
  await expect(year15).toHaveAttribute("data-scenarios-year-b-minor", "12715389");
  await expect(year15).toHaveAttribute("data-scenarios-year-diff-minor", "-13068559");

  const first = page.locator('[data-scenarios-decomposition="shock-perdita-reddito"]');
  await expect(first).toHaveAttribute("data-scenarios-decomposition-impact-minor", "-6234035");
  const second = page.locator('[data-scenarios-decomposition="shock-crollo"]');
  await expect(second).toHaveAttribute("data-scenarios-decomposition-impact-minor", "-3375934");
  await expect(page.locator("[data-scenarios-decomposition-interaction]")).toHaveAttribute(
    "data-scenarios-decomposition-interaction",
    "2",
  );
  await expect(page.locator("[data-scenarios-first-below]")).toHaveAttribute(
    "data-scenarios-first-below",
    "5",
  );
});

test("PIA-9 scenari: creazione, modifica e cancellazione senza perdite", async ({
  page,
}) => {
  test.setTimeout(300_000);
  await openStory(page);
  const baseline = await expectScreenMatchesEngine(page);
  expect(baseline.scenarios.length).toBe(2);
  const asOf = await asOfIso(page);

  // Creazione reale dalla pagina: lo scenario entra nel confronto del motore.
  const name = `Scenario e2e ${Date.now()}`;
  await page.locator('[data-scenarios-field="name"]').fill(name);
  await page.locator('[data-scenarios-shock-field="amount"]').fill("12000");
  await page.locator('[data-scenarios-shock-field="start_year"]').fill("4");
  await page.locator('[data-scenarios-shock-field="duration_years"]').fill("3");
  await page.locator("[data-scenarios-save]").click();
  await expect(page.locator('[data-scenarios-ready="1"]')).toHaveAttribute(
    "data-scenarios-saved-count",
    String(baseline.scenarios.length + 1),
  );

  await page.reload();
  await page.locator('[data-scenarios-ready="1"]').waitFor({ state: "visible" });
  const created = await expectScreenMatchesEngine(page);
  const createdRow = created.scenarios.find((scenario) => scenario.name === name);
  expect(createdRow).toBeTruthy();
  expect(createdRow!.shocks.length).toBe(1);
  expect(createdRow!.shocks[0]!.kind).toBe("income-loss");
  expect(createdRow!.shocks[0]!.amount!.minor).toBe(1200000);
  expect(createdRow!.shocks[0]!.start_year).toBe(4);
  expect(createdRow!.shocks[0]!.duration_years).toBe(3);

  // Modifica dal comando della riga: cambia l'importo dello shock.
  await page.locator(`[data-scenarios-saved-edit="${createdRow!.id}"]`).click();
  await page.locator('[data-scenarios-shock-field="amount"]').fill("15000");
  await page.locator("[data-scenarios-save]").click();
  await expect(page.locator('[data-scenarios-ready="1"]')).toHaveAttribute(
    "data-scenarios-saved-count",
    String(baseline.scenarios.length + 1),
  );

  await page.reload();
  await page.locator('[data-scenarios-ready="1"]').waitFor({ state: "visible" });
  const edited = await expectScreenMatchesEngine(page);
  const editedRow = edited.scenarios.find((scenario) => scenario.id === createdRow!.id);
  expect(editedRow).toBeTruthy();
  expect(editedRow!.shocks[0]!.amount!.minor).toBe(1500000);

  // Rimozione: la cancellazione agisce sullo scenario B selezionato, quindi
  // lo scenario e2e va prima scelto come B (dopo il reload B è tornato al
  // primo scenario salvato). L'archivio torna esattamente allo stato iniziale.
  await page
    .locator('[data-scenarios-field="b_choice"]')
    .selectOption(`saved:${createdRow!.id}`);
  await page.locator("[data-scenarios-simulate]").click();
  await expect(page.locator("[data-scenarios-ready]")).toHaveAttribute(
    "data-scenarios-b",
    name,
  );
  await page.locator("[data-scenarios-delete]").click();
  await expect(page.locator('[data-scenarios-ready="1"]')).toHaveAttribute(
    "data-scenarios-saved-count",
    String(baseline.scenarios.length),
  );

  await page.reload();
  await page.locator('[data-scenarios-ready="1"]').waitFor({ state: "visible" });
  const removed = await expectScreenMatchesEngine(page);
  expect(removed.scenarios.map((scenario) => scenario.id)).toEqual(
    baseline.scenarios.map((scenario) => scenario.id),
  );
  expect(removed.run_a.totals.final_capital.minor).toBe(
    baseline.run_a.totals.final_capital.minor,
  );
  expect(asOf).toBeTruthy();
});

test("PIA-9 scenari: senza scenari la pagina dichiara il piano", async ({ page }) => {
  await openStory(page, EMPTY_STORY);
  const ready = page.locator("[data-scenarios-ready]");
  await expect(ready).toHaveAttribute("data-scenarios-empty", "1");
  await expect(ready).toHaveAttribute("data-scenarios-final-minor", "63323379");
  await expect(ready).toHaveAttribute("data-scenarios-impact-minor", "0");
  await expect(page.locator("[data-scenarios-empty-note]")).toContainText(
    "Nessuno scenario salvato: usa un modello o il costruttore.",
  );
});
