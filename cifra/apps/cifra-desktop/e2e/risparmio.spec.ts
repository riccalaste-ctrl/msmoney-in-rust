import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

test.describe.configure({ mode: "serial" });

const STORY = "/?mode=preview&story=schermate--risparmio&theme=light&density=comfortable";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EnginePoint {
  from: string;
  to: string;
  label: string;
  income: Money;
  expenses: Money;
  saved: Money;
  rate: number | null;
  rate_text: string | null;
}

interface EngineSavings {
  from: string;
  to: string;
  label: string;
  days: number;
  months: number;
  income: Money;
  expenses: Money;
  saved: Money;
  rate: number | null;
  rate_text: string | null;
  reserve: Money;
  monthly_expenses: Money;
  emergency_months: number | null;
  emergency_text: string | null;
  trend: EnginePoint[];
  rule: string;
}

function compact(text: string): string {
  return text.replace(/[\s\u00a0]/g, "");
}

async function windowOf(page: Page): Promise<{ from: string; to: string; months: number }> {
  const box = page.locator('[data-savings-ready="1"]');
  await box.waitFor({ state: "visible" });
  const from = await box.getAttribute("data-savings-from");
  const to = await box.getAttribute("data-savings-to");
  const months = await box.getAttribute("data-savings-months");
  expect(from).toBeTruthy();
  expect(to).toBeTruthy();
  expect(months).toBeTruthy();
  return { from: from!, to: to!, months: Number(months) };
}

async function engineSavings(page: Page) {
  const request = await windowOf(page);
  const response = await page.request.post("/api/savings", { data: request });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineSavings;
}

async function openSavings(page: Page) {
  await page.goto(STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(
    page.getByRole("heading", { name: "Risparmio e riserva", exact: true }),
  ).toBeVisible();
  await page.locator('[data-savings-ready="1"]').waitFor({ state: "visible" });
}

async function expectScreenMatchesEngine(page: Page) {
  const engine = await engineSavings(page);

  // Tasso e sue componenti.
  const rate = page.locator("[data-savings-rate]");
  await expect(rate).toHaveAttribute("data-savings-rate", engine.rate_text ?? "");
  const rateNote = compact(await page.locator("[data-savings-rate-note]").innerText());
  if (engine.rate_text) {
    expect(rateNote).toContain(compact(engine.saved.text));
    expect(rateNote).toContain(compact(engine.income.text));
    expect(compact(await rate.innerText())).toContain(compact(engine.rate_text));
  } else {
    expect(rateNote).toContain("nonèdefinito");
  }
  expect(compact(await page.locator("[data-savings-income]").innerText())).toContain(
    compact(engine.income.text),
  );
  expect(compact(await page.locator("[data-savings-expenses]").innerText())).toContain(
    compact(engine.expenses.text),
  );

  // Riserva e mesi coperti.
  expect(compact(await page.locator("[data-savings-reserve]").innerText())).toContain(
    compact(engine.reserve.text),
  );
  expect(compact(await page.locator("[data-savings-monthly]").innerText())).toContain(
    compact(engine.monthly_expenses.text),
  );
  const emergency = page.locator("[data-savings-emergency]");
  await expect(emergency).toHaveAttribute(
    "data-savings-emergency",
    engine.emergency_months === null ? "" : String(engine.emergency_months),
  );
  if (engine.emergency_text) {
    expect(compact(await emergency.innerText())).toContain(compact(engine.emergency_text));
  } else {
    expect(compact(await page.locator("[data-savings-reserve-section]").innerText())).toContain(
      "nonsonodefiniti",
    );
  }

  expect(compact(await page.locator("[data-savings-periods]").innerText())).toContain(
    String(engine.months),
  );

  // Tendenza: una riga per periodo, dal più vecchio al periodo scelto.
  const empty = engine.trend.every((point) => point.income.minor === 0 && point.expenses.minor === 0);
  if (empty) {
    await expect(page.locator("[data-savings-empty]")).toBeVisible();
    await expect(page.locator("[data-savings-trend]")).toHaveCount(0);
  } else {
    await expect(page.locator("[data-savings-point]")).toHaveCount(engine.trend.length);
    for (const point of engine.trend) {
      const row = page.locator(`[data-savings-point="${point.from}"]`);
      const text = compact(await row.innerText());
      expect(text).toContain(compact(point.label));
      expect(text).toContain(compact(point.income.text));
      expect(text).toContain(compact(point.expenses.text));
      expect(text).toContain(compact(point.saved.text));
      if (point.rate_text) {
        expect(text).toContain(compact(point.rate_text));
      } else {
        expect(text).toContain(compact("senza entrate"));
      }
    }
    await expect(page.locator('[data-savings-point][data-current="1"]')).toHaveCount(1);
  }

  expect(compact(await page.locator("[data-savings-rule]").innerText())).toContain(
    compact("(entrate − uscite) / entrate"),
  );
  return engine;
}

interface Bundle {
  accounts: Array<{ id: string; name: string; kind: string; currency: string }>;
  categories: Array<{ id: string; name: string; kind: string }>;
  periods: Array<{
    start: string;
    end: string;
    ledger: Array<{ id: string; memo: string }>;
  }>;
}

const PROBE = "Prova e2e risparmio";

test("FLU-7: risparmio e riserva coincidono col motore, anche dopo una modifica", async ({
  page,
}) => {
  test.setTimeout(300_000);
  await openSavings(page);
  const baseline = await expectScreenMatchesEngine(page);
  expect(baseline.months).toBe(12);
  expect(baseline.trend.length).toBe(12);
  expect(baseline.trend[baseline.trend.length - 1]!.from).toBe(baseline.from);

  const results = await new AxeBuilder({ page }).analyze();
  const blocking = results.violations.filter(
    (violation) => violation.impact === "serious" || violation.impact === "critical",
  );
  expect(blocking, blocking.map((violation) => violation.id).join(", ")).toEqual([]);

  // Giro di modifica reale: una spesa entra nel periodo scelto e poi esce.
  const bundleResponse = await page.request.get("/api/bundle");
  expect(bundleResponse.ok()).toBe(true);
  const bundle = (await bundleResponse.json()) as Bundle;
  const category = bundle.categories.find((entry) => entry.kind === "expense");
  expect(category, "una categoria di spesa").toBeTruthy();
  const account = bundle.accounts.find(
    (entry) => entry.kind !== "income" && entry.kind !== "expense",
  );
  expect(account, "un conto patrimoniale").toBeTruthy();

  const added = await page.request.post("/api/transactions/add", {
    data: {
      date: baseline.from,
      amount_minor: -25000,
      account_id: account!.id,
      category_id: category!.id,
      memo: PROBE,
      payee: "",
      splits: [],
    },
  });
  expect(added.ok()).toBe(true);
  const afterAdd = (await added.json()) as Bundle;
  const probe = afterAdd.periods
    .flatMap((period) => period.ledger)
    .find((row) => row.memo === PROBE);
  expect(probe, "la scrittura aggiunta è nell'archivio").toBeTruthy();

  await page.reload();
  await page.locator('[data-savings-ready="1"]').waitFor({ state: "visible" });
  const changed = await expectScreenMatchesEngine(page);
  expect(changed.expenses.minor).not.toBe(baseline.expenses.minor);
  expect(changed.saved.minor).toBe(changed.income.minor - changed.expenses.minor);

  const deleted = await page.request.post("/api/transactions/delete", {
    data: { id: probe!.id },
  });
  expect(deleted.ok()).toBe(true);
  await page.reload();
  await page.locator('[data-savings-ready="1"]').waitFor({ state: "visible" });
  const restored = await expectScreenMatchesEngine(page);
  expect(restored).toEqual(baseline);
  expect(
    bundle.periods.flatMap((period) => period.ledger).some((row) => row.memo === PROBE),
  ).toBe(false);
});
