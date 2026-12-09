import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

test.describe.configure({ mode: "serial" });

const STORY = "/?mode=preview&story=schermate--scadenze&theme=light&density=comfortable";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EngineEntry {
  id: string;
  item_id: string;
  name: string;
  date: string;
  amount: Money;
  cadence: string;
  cadence_label: string;
  kind: string;
  kind_label: string;
  state: string;
  state_label: string;
  category: string | null;
  source: string;
}

interface EngineMonth {
  month: string;
  label: string;
  entries: EngineEntry[];
  total: Money;
}

interface EngineCalendar {
  as_of: string;
  from: string;
  to: string;
  months: number;
  horizon_days: number;
  entries: EngineEntry[];
  months_detail: EngineMonth[];
  kind_totals: Array<{ kind: string; kind_label: string; total: Money; count: number }>;
  total: Money;
  overdue: number;
  due: number;
  future: number;
}

function compact(text: string): string {
  return text.replace(/[\s\u00a0]/g, "");
}

function italianDate(iso: string): string {
  const [year, month, day] = iso.split("-");
  return `${day}/${month}/${year}`;
}

async function windowOf(page: Page): Promise<{ from: string; to: string; as_of: string; months: number }> {
  const box = page.locator('[data-schedule-ready="1"]');
  await box.waitFor({ state: "visible" });
  const from = await box.getAttribute("data-schedule-from");
  const to = await box.getAttribute("data-schedule-to");
  const asOf = await box.getAttribute("data-schedule-as-of");
  const months = await box.getAttribute("data-schedule-months");
  expect(from).toBeTruthy();
  expect(to).toBeTruthy();
  expect(asOf).toBeTruthy();
  expect(months).toBeTruthy();
  return { from: from!, to: to!, as_of: asOf!, months: Number(months) };
}

async function engineCalendar(page: Page, request?: { from: string; months: number }) {
  const window = request ?? (await windowOf(page));
  // Gli stati dipendono dalla data di riferimento: si richiede la stessa.
  const response = await page.request.post("/api/schedule", {
    data: { from: window.as_of, months: window.months },
  });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineCalendar;
}

async function openSchedule(page: Page) {
  await page.goto(STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(page.getByRole("heading", { name: "Scadenze e ricorrenze", exact: true })).toBeVisible();
  await page.locator('[data-schedule-ready="1"]').waitFor({ state: "visible" });
}

async function expectScreenMatchesEngine(page: Page) {
  const engine = await engineCalendar(page);
  await expect(page.locator("[data-schedule-month]")).toHaveCount(engine.months_detail.length);
  for (const month of engine.months_detail) {
    const node = page.locator(`[data-schedule-month="${month.month}"]`);
    expect(compact(await node.innerText())).toContain(compact(month.label));
    expect(compact(await node.innerText())).toContain(compact(month.total.text));
    await expect(node.locator("[data-schedule-entry]")).toHaveCount(month.entries.length);
    if (month.entries.length === 0) {
      await expect(node.locator("[data-schedule-month-empty]")).toBeVisible();
    }
    for (const entry of month.entries) {
      const line = page.locator(`[data-schedule-entry="${entry.id}"]`);
      await expect(line).toHaveAttribute("data-state", entry.state);
      await expect(line).toHaveAttribute("data-kind", entry.kind);
      await expect(line).toHaveAttribute("data-cadence", entry.cadence);
      const text = compact(await line.innerText());
      expect(text).toContain(compact(italianDate(entry.date)));
      expect(text).toContain(compact(entry.name));
      expect(text).toContain(compact(entry.amount.text));
      expect(text).toContain(compact(entry.cadence_label));
      expect(text.toLowerCase()).toContain(compact(entry.kind_label).toLowerCase());
      expect(text).toContain(compact(entry.state_label));
      if (entry.source === "detected") expect(text).toContain("rilevato");
    }
  }
  expect(compact(await page.locator("[data-schedule-total]").innerText())).toContain(
    compact(engine.total.text),
  );
  const counts = compact(await page.locator("[data-schedule-counts]").innerText());
  expect(counts).toContain(String(engine.overdue));
  expect(counts).toContain(String(engine.due));
  expect(counts).toContain(String(engine.future));
  await expect(page.locator("[data-schedule-kind]")).toHaveCount(engine.kind_totals.length);
  for (const kind of engine.kind_totals) {
    const node = page.locator(`[data-schedule-kind="${kind.kind}"]`);
    const text = compact(await node.innerText());
    expect(text).toContain(compact(kind.total.text));
    expect(text.toLowerCase()).toContain(compact(kind.kind_label).toLowerCase());
    expect(text).toContain(String(kind.count));
  }
  if (engine.entries.length === 0) {
    await expect(page.locator("[data-schedule-empty]")).toBeVisible();
  }
  return engine;
}

test("FLU-5: scadenze e ricorrenze coincidono col motore, anche dopo una modifica", async ({
  page,
}) => {
  test.setTimeout(240_000);
  await openSchedule(page);
  const baseline = await expectScreenMatchesEngine(page);
  expect(baseline.months_detail.length).toBe(6);
  expect(baseline.entries.length).toBeGreaterThan(0);
  expect(baseline.entries.map((entry) => entry.name)).toContain("Affitto");

  const results = await new AxeBuilder({ page }).analyze();
  const blocking = results.violations.filter(
    (violation) => violation.impact === "serious" || violation.impact === "critical",
  );
  expect(blocking, blocking.map((violation) => violation.id).join(", ")).toEqual([]);

  // Giro di modifica: una scadenza una tantum entra, poi viene cancellata.
  const probeDay = `${baseline.to.slice(0, 7)}-05`;
  const added = await page.request.post("/api/schedule/set", {
    data: {
      name: "Prova e2e una tantum",
      amount: { minor: -12345, currency: "EUR", text: "" },
      next_on: probeDay,
      cadence: "once",
      account_id: null,
      category_id: null,
      automatic: false,
      from: baseline.as_of,
      months: baseline.months,
    },
  });
  expect(added.ok()).toBe(true);
  const afterAdd = (await added.json()) as EngineCalendar;
  const probe = afterAdd.entries.find((entry) => entry.name === "Prova e2e una tantum");
  expect(probe, "la voce aggiunta è nel calendario del motore").toBeTruthy();
  expect(probe!.cadence).toBe("una tantum");
  expect(afterAdd.total.minor).toBe(baseline.total.minor - 12345);

  await page.reload();
  await page.locator('[data-schedule-ready="1"]').waitFor({ state: "visible" });
  const changed = await expectScreenMatchesEngine(page);
  expect(changed.entries.map((entry) => entry.name)).toContain("Prova e2e una tantum");
  expect(changed.total.minor).toBe(afterAdd.total.minor);

  const deleted = await page.request.post("/api/schedule/delete", {
    data: { id: probe!.item_id, from: baseline.as_of, months: baseline.months },
  });
  expect(deleted.ok()).toBe(true);
  await page.reload();
  await page.locator('[data-schedule-ready="1"]').waitFor({ state: "visible" });
  const restored = await expectScreenMatchesEngine(page);
  expect(restored).toEqual(baseline);
  expect(restored.entries.map((entry) => entry.name)).not.toContain("Prova e2e una tantum");
});
