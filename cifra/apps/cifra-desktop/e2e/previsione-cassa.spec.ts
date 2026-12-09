import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

test.describe.configure({ mode: "serial" });

const STORY = "/?mode=preview&story=schermate--previsione-cassa&theme=light&density=comfortable";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--previsione-cassa-senza-scadenze&theme=light&density=comfortable";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EngineMonth {
  month: string;
  label: string;
  inflow: Money;
  outflow: Money;
  net: Money;
  balance: Money;
  low: Money;
  critical: boolean;
}

interface EngineCause {
  name: string;
  date: string;
  amount: Money;
}

interface EngineCritical {
  month: string;
  label: string;
  date: string;
  balance: Money;
  causes: EngineCause[];
}

interface EngineCashflow {
  as_of: string;
  from: string;
  to: string;
  months: number;
  opening: Money;
  threshold: Money | null;
  months_detail: EngineMonth[];
  closing: Money;
  inflow: Money;
  outflow: Money;
  critical: EngineCritical[];
  entries: number;
  missing: string | null;
  rule: string;
}

interface EngineCalendar {
  entries: Array<{ item_id: string; name: string }>;
}

function compact(text: string): string {
  return text.replace(/[\s\u00a0]/g, "");
}

function itDate(iso: string): string {
  const [year, month, day] = iso.split("-");
  return `${day}/${month}/${year}`;
}

function monthKey(month: string): string {
  return month.slice(0, 7);
}

async function windowOf(page: Page): Promise<{ asOf: string; from: string; months: number }> {
  const box = page.locator('[data-cashflow-ready="1"]');
  await box.waitFor({ state: "visible" });
  const asOf = await box.getAttribute("data-cashflow-as-of");
  const from = await box.getAttribute("data-cashflow-period-from");
  const months = await box.getAttribute("data-cashflow-months");
  expect(asOf).toBeTruthy();
  expect(from).toBeTruthy();
  expect(months).toBeTruthy();
  return { asOf: asOf!, from: from!, months: Number(months) };
}

async function engineCashflow(page: Page): Promise<EngineCashflow> {
  const { asOf, from, months } = await windowOf(page);
  const response = await page.request.post("/api/cashflow", {
    data: { from, to: asOf, months },
  });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineCashflow;
}

async function openCashflow(page: Page) {
  await page.goto(STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(
    page.getByRole("heading", { name: "Previsione di cassa", exact: true }),
  ).toBeVisible();
  await page.locator('[data-cashflow-ready="1"]').waitFor({ state: "visible" });
}

/**
 * Confronta la pagina con la risposta del motore riga per riga: saldo di
 * partenza e finale, soglia, dodici mesi con entrate, uscite, saldo e minimo,
 * mesi critici con data e cause, regola e dichiarazione di assenza.
 */
async function expectScreenMatchesEngine(page: Page) {
  const engine = await engineCashflow(page);

  expect(compact(await page.locator("[data-cashflow-opening]").innerText())).toContain(
    compact(engine.opening.text),
  );
  expect(compact(await page.locator("[data-cashflow-closing]").innerText())).toContain(
    compact(engine.closing.text),
  );
  const threshold = page.locator("[data-cashflow-threshold]");
  if (engine.threshold) {
    expect(compact(await threshold.innerText())).toContain(compact(engine.threshold.text));
    await expect(page.locator("[data-cashflow-threshold-hint]")).toBeVisible();
  } else {
    expect(compact(await threshold.innerText())).toContain("nondinita");
  }
  const totals = compact(await page.locator("[data-cashflow-totals]").innerText());
  expect(totals).toContain(compact(engine.inflow.text));
  expect(totals).toContain(compact(engine.outflow.text));
  expect(compact(await page.locator("[data-cashflow-entries]").innerText())).toContain(
    String(engine.entries),
  );

  // Saldo atteso mese per mese, una riga per mese del motore.
  await expect(page.locator("[data-cashflow-month]")).toHaveCount(engine.months_detail.length);
  let running = engine.opening.minor;
  for (const month of engine.months_detail) {
    const row = page.locator(`[data-cashflow-month="${monthKey(month.month)}"]`);
    await expect(row).toHaveCount(1);
    await expect(row).toHaveAttribute("data-critical", month.critical ? "1" : "0");
    const text = compact(await row.innerText());
    expect(text).toContain(compact(month.label));
    expect(text).toContain(compact(month.inflow.text));
    expect(text).toContain(compact(month.outflow.text));
    expect(text).toContain(compact(month.balance.text));
    expect(text).toContain(compact(month.low.text));
    running += month.net.minor;
    expect(month.balance.minor).toBe(running);
    expect(month.low.minor).toBeLessThanOrEqual(month.balance.minor);
  }
  expect(engine.closing.minor).toBe(running);
  expect(engine.inflow.minor - engine.outflow.minor + engine.opening.minor).toBe(
    engine.closing.minor,
  );

  // Mesi critici con data di attraversamento e cause.
  await expect(page.locator("[data-cashflow-critical]")).toHaveCount(engine.critical.length);
  for (const crossing of engine.critical) {
    const item = page.locator(`[data-cashflow-critical="${monthKey(crossing.month)}"]`);
    await expect(item).toHaveCount(1);
    const text = compact(await item.innerText());
    expect(text).toContain(compact(crossing.label));
    expect(text).toContain(compact(itDate(crossing.date)));
    expect(text).toContain(compact(crossing.balance.text));
    await expect(item.locator("[data-cashflow-cause]")).toHaveCount(crossing.causes.length);
    for (const cause of crossing.causes) {
      const causeText = compact(
        await item.locator("[data-cashflow-cause]", { hasText: cause.name }).innerText(),
      );
      expect(causeText).toContain(compact(itDate(cause.date)));
      expect(causeText).toContain(compact(cause.amount.text));
    }
  }
  if (engine.critical.length === 0) {
    await expect(page.locator("[data-cashflow-no-critical]")).toBeVisible();
  }

  // Assenza dichiarata solo quando il motore non ha scadenze nella finestra.
  if (engine.missing) {
    await expect(page.locator("[data-cashflow-empty]")).toBeVisible();
    expect(compact(await page.locator("[data-cashflow-empty]").innerText())).toContain(
      "Nessunascadenzanéricorrenza",
    );
    await expect(page.locator("[data-cashflow-table]")).toHaveCount(0);
  } else {
    await expect(page.locator("[data-cashflow-empty]")).toHaveCount(0);
  }

  expect(compact(await page.locator("[data-cashflow-rule]").innerText())).toBe(
    compact(engine.rule),
  );
  return engine;
}

interface Bundle {
  accounts: Array<{ id: string; name: string; kind: string; currency: string }>;
}

const PROBE = "Prova e2e cassa";

test("FLU-8: previsione di cassa coincide col motore, anche dopo una scadenza in più", async ({
  page,
}) => {
  test.setTimeout(300_000);
  await openCashflow(page);
  const baseline = await expectScreenMatchesEngine(page);
  expect(baseline.months).toBe(12);
  expect(baseline.months_detail).toHaveLength(12);
  expect(baseline.missing).toBeNull();
  expect(baseline.entries).toBeGreaterThan(0);
  expect(baseline.threshold).not.toBeNull();
  expect(baseline.critical.length).toBe(0);

  const results = await new AxeBuilder({ page }).analyze();
  const blocking = results.violations.filter(
    (violation) => violation.impact === "serious" || violation.impact === "critical",
  );
  expect(blocking, blocking.map((violation) => violation.id).join(",")).toEqual([]);

  const bundleResponse = await page.request.get("/api/bundle");
  expect(bundleResponse.ok()).toBe(true);
  const bundle = (await bundleResponse.json()) as Bundle;
  expect(bundle.accounts.length).toBeGreaterThan(0);

  // Una scadenza una tantum entra nella finestra: il saldo atteso deve
  // rifletterla e la pagina deve mostrarla tra le cause se supera la soglia.
  const added = await page.request.post("/api/schedule/set", {
    data: {
      name: PROBE,
      amount: { minor: -100000000, currency: "EUR", text: "" },
      next_on: `${monthKey(baseline.months_detail[0]!.month)}-15`,
      cadence: "once",
      account_id: null,
      category_id: null,
      automatic: false,
      from: baseline.from,
      months: baseline.months,
    },
  });
  expect(added.ok()).toBe(true);
  const calendar = (await added.json()) as EngineCalendar;
  const probe = calendar.entries.find((entry) => entry.name === PROBE);
  expect(probe, "la scadenza aggiunta è nel calendario del motore").toBeTruthy();

  await page.reload();
  await page.locator('[data-cashflow-ready="1"]').waitFor({ state: "visible" });
  const changed = await expectScreenMatchesEngine(page);
  expect(changed.closing.minor).toBe(baseline.closing.minor - 100000000);
  expect(changed.critical.length).toBeGreaterThan(baseline.critical.length);
  const withProbe = changed.critical.find((crossing) =>
    crossing.causes.some((cause) => cause.name === PROBE),
  );
  expect(withProbe, "la scadenza aggiunta è tra le cause").toBeTruthy();
  await expect(
    page.locator(`[data-cashflow-critical="${monthKey(withProbe!.month)}"]`),
  ).toContainText(PROBE);

  const deleted = await page.request.post("/api/schedule/delete", {
    data: { id: probe!.item_id, from: baseline.from, months: baseline.months },
  });
  expect(deleted.ok()).toBe(true);
  await page.reload();
  await page.locator('[data-cashflow-ready="1"]').waitFor({ state: "visible" });
  const restored = await expectScreenMatchesEngine(page);
  expect(restored).toEqual(baseline);
});

test("FLU-8: senza scadenze la pagina dichiara l'assenza invece di mostrare zeri", async ({
  page,
}) => {
  test.setTimeout(120_000);
  await page.goto(EMPTY_STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(
    page.getByRole("heading", { name: "Previsione di cassa", exact: true }),
  ).toBeVisible();
  await expect(page.locator("[data-cashflow-empty]")).toBeVisible();

  // Assenza dichiarata, non zeri: niente tabella, niente mesi critici.
  await expect(page.locator("[data-cashflow-table]")).toHaveCount(0);
  await expect(page.locator("[data-cashflow-critical]")).toHaveCount(0);
  expect(compact(await page.locator("[data-cashflow-empty]").innerText())).toContain(
    compact("il saldo atteso resta quello attuale"),
  );
  await expect(page.locator("[data-cashflow-empty]")).toHaveAttribute(
    "title",
    /nessuna scadenza né ricorrenza/,
  );
  // La liquidità di partenza e il saldo atteso restano quelli veri, uguali.
  const opening = compact(await page.locator("[data-cashflow-opening]").innerText());
  const closing = compact(await page.locator("[data-cashflow-closing]").innerText());
  expect(opening).toContain("12.000,00");
  expect(closing).toContain("12.000,00");
  expect(compact(await page.locator("[data-cashflow-entries]").innerText())).toContain("0");
  expect(compact(await page.locator("[data-cashflow-rule]").innerText())).toContain(
    compact("soglia minima = un mese di uscite medie degli ultimi dodici mesi"),
  );
});
