import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

test.describe.configure({ mode: "serial" });

const STORY = "/?mode=preview&story=schermate--confronti&theme=light&density=comfortable";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EnginePeriod {
  from: string;
  to: string;
  label: string;
  days: number;
}

interface EngineRow {
  key: string;
  name: string;
  a: Money;
  b: Money;
  delta: Money;
  percent: number | null;
  percent_text: string | null;
  state: string;
  state_label: string;
}

interface EngineComparison {
  a: EnginePeriod;
  b: EnginePeriod;
  mode: string;
  rows: EngineRow[];
  total_a: Money;
  total_b: Money;
  delta: Money;
  percent: number | null;
  percent_text: string | null;
  new_count: number;
  gone_count: number;
  rule: string;
}

interface EngineRequest {
  from: string;
  to: string;
  mode: string;
  from_b: string | null;
  to_b: string | null;
}

function compact(text: string): string {
  return text.replace(/[\s\u00a0]/g, "");
}

function italianDate(iso: string): string {
  const [year, month, day] = iso.split("-");
  return `${day}/${month}/${year}`;
}

async function windowOf(page: Page): Promise<EngineRequest> {
  const box = page.locator('[data-compare-ready="1"]');
  await box.waitFor({ state: "visible" });
  const mode = await box.getAttribute("data-compare-mode-active");
  const from = await box.getAttribute("data-compare-from");
  const to = await box.getAttribute("data-compare-to");
  const fromB = await box.getAttribute("data-compare-b-from");
  const toB = await box.getAttribute("data-compare-b-to");
  expect(mode).toBeTruthy();
  expect(from).toBeTruthy();
  expect(to).toBeTruthy();
  return {
    from: from!,
    to: to!,
    mode: mode!,
    from_b: mode === "custom" ? fromB : null,
    to_b: mode === "custom" ? toB : null,
  };
}

async function engineComparison(page: Page, request?: EngineRequest) {
  const window = request ?? (await windowOf(page));
  const response = await page.request.post("/api/compare", { data: window });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineComparison;
}

async function openCompare(page: Page) {
  await page.goto(STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(page.getByRole("heading", { name: "Confronti", exact: true })).toBeVisible();
  await page.locator('[data-compare-ready="1"]').waitFor({ state: "visible" });
}

async function expectScreenMatchesEngine(page: Page) {
  const window = await windowOf(page);
  const engine = await engineComparison(page, window);

  // I periodi effettivi mostrati sono quelli restituiti dal motore.
  expect(compact(await page.locator("[data-compare-periods]").innerText())).toContain(
    `${compact("Periodo A")}:${italianDate(engine.a.from)}–${italianDate(engine.a.to)}`,
  );
  expect(compact(await page.locator("[data-compare-periods]").innerText())).toContain(
    `${compact("Periodo B")}:${italianDate(engine.b.from)}–${italianDate(engine.b.to)}`,
  );

  const totalA = page.locator("[data-compare-a-total]");
  expect(compact(await totalA.innerText())).toContain(compact(engine.total_a.text));
  expect(compact(await totalA.innerText())).toContain(compact(engine.a.label));

  const totalB = page.locator("[data-compare-b-total]");
  expect(compact(await totalB.innerText())).toContain(compact(engine.total_b.text));
  expect(compact(await totalB.innerText())).toContain(compact(engine.b.label));

  const delta = page.locator("[data-compare-delta]");
  expect(compact(await delta.innerText())).toContain(compact(engine.delta.text));
  if (engine.percent_text) {
    expect(compact(await delta.innerText())).toContain(compact(engine.percent_text));
  }

  const counts = compact(await page.locator("[data-compare-counts]").innerText());
  expect(counts).toContain(String(engine.new_count));
  expect(counts).toContain(String(engine.gone_count));

  await expect(page.locator("[data-compare-row]")).toHaveCount(engine.rows.length);
  for (const row of engine.rows) {
    const line = page.locator(`[data-compare-row="${row.key}"]`);
    await expect(line).toHaveAttribute("data-state", row.state);
    const text = compact(await line.innerText());
    expect(text).toContain(compact(row.name));
    expect(text).toContain(compact(row.a.text));
    expect(text).toContain(compact(row.b.text));
    expect(text).toContain(compact(row.delta.text));
    if (row.percent_text) {
      expect(text).toContain(compact(row.percent_text));
    } else {
      expect(text).toContain(compact("base zero"));
    }
    // Il badge è maiuscolo per CSS, il testo resta quello dell'interfaccia.
    if (row.state === "new") expect(text.toLowerCase()).toContain(compact("nuova"));
    if (row.state === "gone") expect(text.toLowerCase()).toContain(compact("sparita"));
  }

  if (engine.rows.length === 0) {
    await expect(page.locator("[data-compare-empty]")).toBeVisible();
  }
  expect(compact(await page.locator("[data-compare-rule]").innerText())).toContain(
    compact("differenza = B − A"),
  );
  return engine;
}

interface LedgerRow {
  id: string;
  posting_id: string;
  date: string;
  account: string;
  category: string;
  memo: string;
  amount: Money;
}

interface Bundle {
  accounts: Array<{ id: string; name: string; kind: string; currency: string }>;
  categories: Array<{ id: string; name: string }>;
  periods: Array<{ start: string; end: string; ledger: LedgerRow[] }>;
}

const PROBE = "Prova e2e confronti";

test("FLU-6: confronti coincidono col motore, anche dopo una modifica", async ({ page }) => {
  test.setTimeout(300_000);
  await openCompare(page);
  const baseline = await expectScreenMatchesEngine(page);
  expect(baseline.mode).toBe("previous");
  expect(baseline.rows.length).toBeGreaterThan(0);

  const results = await new AxeBuilder({ page }).analyze();
  const blocking = results.violations.filter(
    (violation) => violation.impact === "serious" || violation.impact === "critical",
  );
  expect(blocking, blocking.map((violation) => violation.id).join(", ")).toEqual([]);

  // La modalità anno su anno cambia i periodi effettivi: il motore decide.
  await page.locator('[data-compare-mode="year"]').click();
  await expect
    .poll(async () => await page.locator('[data-compare-ready="1"][data-compare-mode-active="year"]').count())
    .toBe(1);
  const yearly = await expectScreenMatchesEngine(page);
  expect(yearly.mode).toBe("year");
  expect(yearly.b.from).not.toBe(yearly.a.from);

  // Torna alla modalità predefinita prima del giro di modifica.
  await page.locator('[data-compare-mode="previous"]').click();
  await page.locator('[data-compare-ready="1"][data-compare-mode-active="previous"]').waitFor();
  await expectScreenMatchesEngine(page);

  // Giro di modifica reale: una scrittura entra nella categoria di una riga
  // presente nel periodo A e poi viene cancellata.
  const bundleResponse = await page.request.get("/api/bundle");
  expect(bundleResponse.ok()).toBe(true);
  const bundle = (await bundleResponse.json()) as Bundle;
  const target = baseline.rows.find((row) => row.state !== "new");
  expect(target, "una categoria presente nel periodo A").toBeTruthy();
  const category = bundle.categories.find((entry) => entry.name === target!.name);
  expect(category, `categoria ${target!.name}`).toBeTruthy();
  const account = bundle.accounts.find((entry) => entry.kind !== "income" && entry.kind !== "expense");
  expect(account, "un conto patrimoniale").toBeTruthy();
  const before = baseline.rows.find((row) => row.key === target!.key)!;

  const added = await page.request.post("/api/transactions/add", {
    data: {
      date: baseline.a.from,
      amount_minor: 12345,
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
  await page.locator('[data-compare-ready="1"]').waitFor({ state: "visible" });
  const changed = await expectScreenMatchesEngine(page);
  expect(changed.total_a.minor).not.toBe(baseline.total_a.minor);
  const after = changed.rows.find((row) => row.key === target!.key);
  expect(after, "la categoria resta nel confronto").toBeTruthy();
  expect(after!.a.minor).not.toBe(before.a.minor);

  const deleted = await page.request.post("/api/transactions/delete", {
    data: { id: probe!.id },
  });
  expect(deleted.ok()).toBe(true);
  await page.reload();
  await page.locator('[data-compare-ready="1"]').waitFor({ state: "visible" });
  const restored = await expectScreenMatchesEngine(page);
  expect(restored).toEqual(baseline);
  expect(
    bundle.periods.flatMap((period) => period.ledger).some((row) => row.memo === PROBE),
  ).toBe(false);
});
