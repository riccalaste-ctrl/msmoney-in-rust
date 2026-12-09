import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

test.describe.configure({ mode: "serial" });

const STORY = "/?mode=preview&story=schermate--salvadanai&theme=light&density=comfortable";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--salvadanai-vuoto&theme=light&density=comfortable";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EngineEnvelope {
  id: string;
  name: string;
  target: Money;
  allocated: Money;
  gap: Money;
  monthly: Money;
  required: Money;
  target_on: string;
  months_left: number;
  progress: number | null;
  progress_label: string;
  status: string;
  status_label: string;
}

interface EngineEnvelopes {
  as_of: string;
  items: EngineEnvelope[];
  target_total: Money;
  allocated_total: Money;
  gap_total: Money;
  monthly_total: Money;
  required_total: Money;
  coverage: number | null;
  coverage_label: string;
  uncovered: number;
  missing: string | null;
  rule: string;
}

function compact(text: string): string {
  return text.replace(/[\s\u00a0]/g, "");
}

async function windowOf(page: Page): Promise<string> {
  const box = page.locator('[data-envelopes-ready="1"]');
  await box.waitFor({ state: "visible" });
  const asOf = await box.getAttribute("data-envelopes-as-of");
  expect(asOf).toBeTruthy();
  return asOf!;
}

async function engineEnvelopes(page: Page): Promise<EngineEnvelopes> {
  const asOf = await windowOf(page);
  const response = await page.request.post("/api/envelopes", { data: { as_of: asOf } });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineEnvelopes;
}

async function openEnvelopes(page: Page) {
  await page.goto(STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(page.getByRole("heading", { name: "Salvadanai", exact: true })).toBeVisible();
  await page.locator('[data-envelopes-ready="1"]').waitFor({ state: "visible" });
}

/**
 * Confronta la pagina con la risposta del motore: totali, copertura, ogni
 * busta con stato, importi e versamento necessario, e la regola.
 */
async function expectScreenMatchesEngine(page: Page) {
  const engine = await engineEnvelopes(page);
  const box = page.locator('[data-envelopes-ready="1"]');
  await expect(box).toHaveAttribute("data-envelopes-count", String(engine.items.length));
  await expect(box).toHaveAttribute("data-envelopes-uncovered-count", String(engine.uncovered));
  await expect(box).toHaveAttribute("data-envelopes-coverage-label", engine.coverage_label);

  const tiles: Record<string, Money> = {
    "[data-envelopes-target-total]": engine.target_total,
    "[data-envelopes-allocated-total]": engine.allocated_total,
    "[data-envelopes-gap-total]": engine.gap_total,
  };
  for (const [selector, money] of Object.entries(tiles)) {
    expect(compact(await page.locator(selector).innerText())).toContain(compact(money.text));
  }
  expect(compact(await page.locator("[data-envelopes-coverage]").innerText())).toContain(
    compact(engine.coverage_label),
  );
  expect(compact(await page.locator("[data-envelopes-required-total]").innerText())).toContain(
    compact(engine.required_total.text),
  );
  expect(compact(await page.locator("[data-envelopes-uncovered]").innerText())).toContain(
    String(engine.uncovered),
  );

  await expect(page.locator("[data-envelope]")).toHaveCount(engine.items.length);
  for (const item of engine.items) {
    const row = page.locator(`[data-envelope="${item.id}"]`);
    await expect(row).toHaveCount(1);
    await expect(row).toHaveAttribute("data-envelope-status", item.status);
    await expect(row).toHaveAttribute("data-envelope-required", item.required.text);
    await expect(row).toHaveAttribute("data-envelope-progress", item.progress_label);
    const text = compact(await row.innerText());
    expect(text).toContain(compact(item.name));
    expect(text).toContain(compact(item.gap.text));
    expect(text).toContain(compact(item.required.text));
    await expect(row.locator(`[data-envelope-edit="${item.id}"]`)).toHaveCount(1);
    await expect(row.locator(`[data-envelope-delete="${item.id}"]`)).toHaveCount(1);
  }
  if (engine.missing) {
    await expect(page.locator("[data-envelopes-empty]")).toBeVisible();
    await expect(page.locator("[data-envelope]")).toHaveCount(0);
  } else {
    await expect(page.locator("[data-envelopes-empty]")).toHaveCount(0);
  }

  expect(compact(await page.locator("[data-envelopes-rule]").innerText())).toBe(
    compact(engine.rule),
  );
  return engine;
}

test("FLU-10: le buste coincidono col motore e si creano, modificano e cancellano senza perdite", async ({
  page,
}) => {
  test.setTimeout(300_000);
  await openEnvelopes(page);
  const baseline = await expectScreenMatchesEngine(page);
  expect(baseline.items.length).toBeGreaterThan(0);
  expect(baseline.missing).toBeNull();

  const results = await new AxeBuilder({ page }).analyze();
  const blocking = results.violations.filter(
    (violation) => violation.impact === "serious" || violation.impact === "critical",
  );
  expect(blocking, blocking.map((violation) => violation.id).join(",")).toEqual([]);

  // Creazione reale dalla pagina: la busta entra nel conteggio del motore.
  const name = `Busta e2e ${Date.now()}`;
  await page.locator('[data-envelope-field="name"]').fill(name);
  await page.locator('[data-envelope-field="target"]').fill("12.000,00");
  await page.locator('[data-envelope-field="allocated"]').fill("2.000,00");
  await page.locator('[data-envelope-field="monthly"]').fill("250,00");
  await page.locator('[data-envelope-field="target_on"]').fill("2027-12-03");
  await page.locator("[data-envelope-submit]").click();
  await expect(page.locator('[data-envelopes-ready="1"]')).toHaveAttribute(
    "data-envelopes-count",
    String(baseline.items.length + 1),
  );
  // Il form torna vuoto solo dopo che il salvataggio ha risposto.
  await expect(page.locator('[data-envelope-form="new"]')).toBeVisible();

  await page.reload();
  await page.locator('[data-envelopes-ready="1"]').waitFor({ state: "visible" });
  const created = await expectScreenMatchesEngine(page);
  const createdRow = created.items.find((item) => item.name === name);
  expect(createdRow).toBeTruthy();
  expect(createdRow!.target.minor).toBe(1200000);
  expect(createdRow!.gap.minor).toBe(1000000);
  expect(createdRow!.required.minor).toBe(83334);
  expect(createdRow!.status).toBe("behind");

  // Modifica dal comando della riga: cambia il nome e il riservato.
  await page.locator(`[data-envelope-edit="${createdRow!.id}"]`).click();
  await expect(page.locator('[data-envelope-form="edit"]')).toBeVisible();
  await page.locator('[data-envelope-field="name"]').fill(`${name} vela`);
  await page.locator('[data-envelope-field="allocated"]').fill("4.000,00");
  await page.locator("[data-envelope-submit]").click();
  await expect(page.locator('[data-envelopes-ready="1"]')).toHaveAttribute(
    "data-envelopes-count",
    String(baseline.items.length + 1),
  );
  // Il form torna vuoto solo dopo che il salvataggio ha risposto.
  await expect(page.locator('[data-envelope-form="new"]')).toBeVisible();

  await page.reload();
  await page.locator('[data-envelopes-ready="1"]').waitFor({ state: "visible" });
  const edited = await expectScreenMatchesEngine(page);
  const editedRow = edited.items.find((item) => item.id === createdRow!.id);
  expect(editedRow).toBeTruthy();
  expect(editedRow!.name).toBe(`${name} vela`);
  expect(editedRow!.allocated.minor).toBe(400000);
  expect(editedRow!.progress).toBeGreaterThan(0.3);

  // Rimozione: l'archivio torna esattamente allo stato iniziale.
  await page.locator(`[data-envelope-delete="${createdRow!.id}"]`).click();
  await expect(page.locator('[data-envelopes-ready="1"]')).toHaveAttribute(
    "data-envelopes-count",
    String(baseline.items.length),
  );

  await page.reload();
  await page.locator('[data-envelopes-ready="1"]').waitFor({ state: "visible" });
  const removed = await expectScreenMatchesEngine(page);
  expect(removed.items.map((item) => item.id)).toEqual(baseline.items.map((item) => item.id));
  expect(removed.target_total.minor).toBe(baseline.target_total.minor);
  expect(removed.required_total.minor).toBe(baseline.required_total.minor);
  expect(removed.coverage).toBe(baseline.coverage);
});

test("FLU-10: senza buste la pagina dichiara l'assenza e lascia il form aperto", async ({
  page,
}) => {
  test.setTimeout(120_000);
  await page.goto(EMPTY_STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.getByRole("heading", { name: "Salvadanai", exact: true })).toBeVisible();

  await expect(page.locator("[data-envelopes-empty]")).toBeVisible();
  await expect(page.locator("[data-envelope]")).toHaveCount(0);
  await expect(page.locator('[data-envelope-form="new"]')).toBeVisible();
  expect(compact(await page.locator("[data-envelopes-empty]").innerText())).toContain(
    compact("Nessuna busta aperta"),
  );
  expect(compact(await page.locator("[data-envelopes-missing]").innerText())).toContain(
    compact("nessuna busta: un obiettivo di spesa"),
  );
  expect(compact(await page.locator("[data-envelopes-rule]").innerText())).toContain(
    compact("arrotondato per eccesso al centesimo"),
  );
});
