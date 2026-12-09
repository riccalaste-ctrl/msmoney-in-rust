import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

test.describe.configure({ mode: "serial" });

const STORY = "/?mode=preview&story=schermate--linea-vita&theme=light&density=comfortable";
const FULL_STORY =
  "/?mode=preview&story=schermate--linea-vita-piena&theme=dark&density=comfortable";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--linea-vita-vuota&theme=light&density=compact";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EngineEvent {
  id: string;
  name: string;
  kind: string;
  kind_label: string;
  effect: string;
  effect_label: string;
  recurrence: string;
  recurrence_label: string;
  amount: Money;
  starts_on: string;
  ends_on: string | null;
  goal_id: string | null;
  goal_name: string | null;
  note: string;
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
  event_ids: string[];
}

interface EngineLifeLine {
  as_of: string;
  base: string;
  years: EngineYear[];
  totals: {
    income_total: Money;
    spending_total: Money;
    return_total: Money;
    capital_events_total: Money;
    shortfall_total: Money;
    final_capital: Money;
    baseline_final: Money;
    impact: Money;
    first_below_baseline_year: number | null;
    depletion_year: number | null;
  };
  adjustments: {
    year: number;
    income_delta: Money;
    spending_delta: Money;
    capital_delta: Money;
  }[];
  events: EngineEvent[];
  excluded: EngineEvent[];
  linked_goals: {
    event_id: string;
    event_name: string;
    goal_id: string;
    goal_name: string;
    target: Money;
    allocated: Money;
    gap: Money;
    monthly_needed: Money | null;
    target_on: string;
    aligned: boolean;
  }[];
  goals: { id: string; name: string }[];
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
  rule: string;
  missing: string[];
  empty: boolean;
}

async function engine(
  request: APIRequestContext,
  body: Record<string, unknown>,
): Promise<EngineLifeLine> {
  const response = await request.post("/api/planning/lifeline", { data: body });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineLifeLine;
}

async function openStory(page: Page, story = STORY): Promise<void> {
  test.setTimeout(180_000);
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  const ready = page.locator('[data-lifeline-ready="1"]');
  await ready.waitFor({ state: "visible" });
}

async function asOfIso(page: Page): Promise<string> {
  const ready = page.locator("[data-lifeline-ready]");
  const asOf = (await ready.getAttribute("data-lifeline-as-of"))!;
  return asOf.split("/").reverse().join("-");
}

/** La pagina e il motore, con gli stessi default del vault (orizzonte 20 anni). */
async function expectScreenMatchesEngine(page: Page): Promise<EngineLifeLine> {
  const asOf = await asOfIso(page);
  const data = await engine(page.request, {
    as_of: asOf,
    initial_capital: null,
    base_income: null,
    base_spending: null,
    net_return_percent: null,
    inflation_percent: null,
    horizon_years: 20,
    events: [],
  });
  const ready = page.locator("[data-lifeline-ready]");
  await expect(ready).toHaveAttribute("data-lifeline-as-of", data.as_of);
  await expect(ready).toHaveAttribute("data-lifeline-empty", data.empty ? "1" : "0");
  await expect(ready).toHaveAttribute(
    "data-lifeline-final-minor",
    String(data.totals.final_capital.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-lifeline-baseline-minor",
    String(data.totals.baseline_final.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-lifeline-impact-minor",
    String(data.totals.impact.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-lifeline-depletion-year",
    data.totals.depletion_year === null ? "" : String(data.totals.depletion_year),
  );
  await expect(ready).toHaveAttribute("data-lifeline-events", String(data.events.length));
  await expect(page.locator("[data-lifeline-year]")).toHaveCount(data.years.length);
  for (const year of data.years) {
    const row = page.locator(`[data-lifeline-year="${year.year}"]`);
    await expect(row).toHaveAttribute("data-lifeline-year-calendar", String(year.calendar_year));
    await expect(row).toHaveAttribute("data-lifeline-year-start-minor", String(year.start.minor));
    await expect(row).toHaveAttribute("data-lifeline-year-end-minor", String(year.end.minor));
    await expect(row).toHaveAttribute(
      "data-lifeline-year-shortfall-minor",
      String(year.shortfall.minor),
    );
    await expect(row).toHaveAttribute("data-lifeline-year-events", year.event_ids.join(","));
  }
  await expect(page.locator("[data-lifeline-event]")).toHaveCount(data.events.length);
  for (const event of data.events) {
    const row = page.locator(`[data-lifeline-event="${event.id}"]`);
    await expect(row).toHaveAttribute("data-lifeline-event-kind", event.kind);
    await expect(row).toHaveAttribute("data-lifeline-event-effect", event.effect);
    await expect(row).toHaveAttribute("data-lifeline-event-recurrence", event.recurrence);
    await expect(row).toHaveAttribute(
      "data-lifeline-event-amount-minor",
      String(event.amount.minor),
    );
    await expect(row).toHaveAttribute("data-lifeline-event-starts-on", event.starts_on);
  }
  await expect(page.locator("[data-lifeline-rule]")).toContainText(data.rule.slice(0, 40));
  return data;
}

test("PIA-8 linea della vita: proiezione, eventi e ipotesi sono quelli del motore", async ({
  page,
}) => {
  await openStory(page);
  const data = await expectScreenMatchesEngine(page);
  // Default del vault: patrimonio netto del demo, due eventi del seed.
  expect(data.assumptions.net_worth.minor).toBe(20513541);
  expect(data.assumptions.initial_capital.minor).toBe(20513541);
  expect(data.events.length).toBe(2);
  expect(data.events.map((event) => event.name)).toEqual(["Nascita figlio", "Acquisto casa"]);
  expect(data.totals.depletion_year).toBeNull();
  expect(data.missing.join(" ")).toContain("Tasse su eredità, vendite e redditi non calcolate");
  expect(data.missing.join(" ")).toContain("non prelevabile in v1");
});

test("PIA-8 linea della vita: la storia piena dichiara gli anni del golden A §3.1", async ({
  page,
}) => {
  await openStory(page, FULL_STORY);
  const ready = page.locator("[data-lifeline-ready]");
  await expect(ready).toHaveAttribute("data-lifeline-final-minor", "25783948");
  await expect(ready).toHaveAttribute("data-lifeline-baseline-minor", "63323379");
  await expect(ready).toHaveAttribute("data-lifeline-impact-minor", "-37539431");
  await expect(ready).toHaveAttribute("data-lifeline-events", "4");
  await expect(ready).toHaveAttribute("data-lifeline-depletion-year", "");

  const year1 = page.locator('[data-lifeline-year="1"]');
  await expect(year1).toHaveAttribute("data-lifeline-year-end-minor", "22000000");
  const year2 = page.locator('[data-lifeline-year="2"]');
  await expect(year2).toHaveAttribute("data-lifeline-year-end-minor", "23492000");
  await expect(year2).toHaveAttribute("data-lifeline-year-events", "evento-figlio");
  const year3 = page.locator('[data-lifeline-year="3"]');
  await expect(year3).toHaveAttribute("data-lifeline-year-end-minor", "19055920");
  await expect(year3).toHaveAttribute(
    "data-lifeline-year-events",
    "evento-figlio,evento-casa",
  );
  const year8 = page.locator('[data-lifeline-year="8"]');
  await expect(year8).toHaveAttribute("data-lifeline-year-end-minor", "30768312");
  const year11 = page.locator('[data-lifeline-year="11"]');
  await expect(year11).toHaveAttribute("data-lifeline-year-end-minor", "33190676");
  const year15 = page.locator('[data-lifeline-year="15"]');
  await expect(year15).toHaveAttribute("data-lifeline-year-end-minor", "25783948");

  const adj2 = page.locator('[data-lifeline-adjustment-year="2"]');
  await expect(adj2).toHaveAttribute("data-lifeline-adjustment-spending-minor", "612000");
  const adj11 = page.locator('[data-lifeline-adjustment-year="11"]');
  await expect(adj11).toHaveAttribute("data-lifeline-adjustment-income-minor", "-3656983");
});

test("PIA-8 linea della vita: creazione, modifica e cancellazione senza perdite", async ({
  page,
}) => {
  test.setTimeout(300_000);
  await openStory(page);
  const baseline = await expectScreenMatchesEngine(page);
  expect(baseline.events.length).toBe(2);
  const asOf = await asOfIso(page);

  // Creazione reale dalla pagina: l'evento entra nel conteggio del motore.
  const name = `Evento e2e ${Date.now()}`;
  await page.locator('[data-lifeline-field="name"]').fill(name);
  await page.locator('[data-lifeline-field="kind"]').selectOption("child");
  await page.locator('[data-lifeline-field="effect"]').selectOption("spending");
  await page.locator('[data-lifeline-field="recurrence"]').selectOption("recurring");
  await page.locator('[data-lifeline-field="amount"]').fill("6000");
  await page.locator('[data-lifeline-field="starts_on"]').fill("2028-01-01");
  await page.locator("[data-lifeline-save]").click();
  await expect(page.locator('[data-lifeline-ready="1"]')).toHaveAttribute(
    "data-lifeline-events",
    String(baseline.events.length + 1),
  );

  await page.reload();
  await page.locator('[data-lifeline-ready="1"]').waitFor({ state: "visible" });
  const created = await expectScreenMatchesEngine(page);
  const createdRow = created.events.find((event) => event.name === name);
  expect(createdRow).toBeTruthy();
  expect(createdRow!.amount.minor).toBe(600000);
  expect(createdRow!.kind).toBe("child");
  expect(createdRow!.starts_on).toBe("01/01/2028");

  // Modifica dal comando della riga: cambia il nome e l'importo.
  await page.locator(`[data-lifeline-event-edit="${createdRow!.id}"]`).click();
  await page.locator('[data-lifeline-field="name"]').fill(`${name} vela`);
  await page.locator('[data-lifeline-field="amount"]').fill("7000");
  await page.locator("[data-lifeline-save]").click();
  await expect(page.locator('[data-lifeline-ready="1"]')).toHaveAttribute(
    "data-lifeline-events",
    String(baseline.events.length + 1),
  );

  await page.reload();
  await page.locator('[data-lifeline-ready="1"]').waitFor({ state: "visible" });
  const edited = await expectScreenMatchesEngine(page);
  const editedRow = edited.events.find((event) => event.id === createdRow!.id);
  expect(editedRow).toBeTruthy();
  expect(editedRow!.name).toBe(`${name} vela`);
  expect(editedRow!.amount.minor).toBe(700000);

  // Rimozione: l'archivio torna esattamente allo stato iniziale.
  await page.locator(`[data-lifeline-event-delete="${createdRow!.id}"]`).click();
  await expect(page.locator('[data-lifeline-ready="1"]')).toHaveAttribute(
    "data-lifeline-events",
    String(baseline.events.length),
  );

  await page.reload();
  await page.locator('[data-lifeline-ready="1"]').waitFor({ state: "visible" });
  const removed = await expectScreenMatchesEngine(page);
  expect(removed.events.map((event) => event.id)).toEqual(
    baseline.events.map((event) => event.id),
  );
  expect(removed.totals.final_capital.minor).toBe(baseline.totals.final_capital.minor);
  expect(removed.totals.baseline_final.minor).toBe(baseline.totals.baseline_final.minor);
  expect(asOf).toBeTruthy();
});

test("PIA-8 linea della vita: senza eventi la pagina dichiara la baseline", async ({
  page,
}) => {
  await openStory(page, EMPTY_STORY);
  const ready = page.locator("[data-lifeline-ready]");
  await expect(ready).toHaveAttribute("data-lifeline-empty", "1");
  await expect(ready).toHaveAttribute("data-lifeline-final-minor", "63323379");
  await expect(ready).toHaveAttribute("data-lifeline-baseline-minor", "63323379");
  await expect(ready).toHaveAttribute("data-lifeline-impact-minor", "0");
  await expect(page.locator("[data-lifeline-empty-note]")).toContainText(
    "Nessun evento pianificato: la proiezione è la baseline.",
  );
});
