import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

const STORY =
  "/?mode=preview&story=schermate--operazioni&theme=light&density=comfortable";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--operazioni-vuote&theme=light&density=comfortable";
const FILTERS_STORY =
  "/?mode=preview&story=schermate--operazioni-filtri&theme=light&density=comfortable";
const LIMIT_STORY =
  "/?mode=preview&story=schermate--operazioni-limite&theme=dark&density=comfortable";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EngineRow {
  id: string;
  kind: string;
  security_name: string;
  account: string;
  quantity: string | null;
  amount: Money;
  fees: Money | null;
}

interface EngineOperations {
  from: string;
  to: string;
  rows: EngineRow[];
  kinds: { id: string; label: string }[];
  accounts: { id: string; label: string }[];
  securities: { id: string; label: string }[];
  matching: number;
  limit: number;
  truncated: boolean;
  purchase_total: Money;
  sale_total: Money;
  income_total: Money;
  fees_total: Money;
  empty: string | null;
  rule: string;
}

function compact(text: string): string {
  return text.replace(/[\s\u00a0]/g, "").toLowerCase();
}

async function openOperations(
  page: Page,
  story = STORY,
): Promise<{ from: string; to: string }> {
  const live = story === STORY;
  const anchor = live
    ? page.waitForRequest((request) =>
        request.url().includes("/api/securities/operations"),
      )
    : null;
  await page.goto(story);
  await page
    .locator("#ladle-root [data-theme]")
    .first()
    .waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(
    page.getByRole("heading", { name: "Operazioni", exact: true }),
  ).toBeVisible();
  await page.locator('[data-operations-ready="1"]').waitFor({ state: "visible" });
  if (!anchor) return { from: "", to: "" };
  const body = JSON.parse((await anchor).postData() ?? "{}") as {
    from: string;
    to: string;
  };
  return { from: body.from, to: body.to };
}

async function engineOperations(
  page: Page,
  anchor: { from: string; to: string },
  filters: {
    kind?: string;
    account_id?: string;
    security_id?: string;
    range?: string;
  } = {},
): Promise<EngineOperations> {
  const response = await page.request.post("/api/securities/operations", {
    data: { range: "last12", ...anchor, ...filters },
  });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineOperations;
}

async function expectNoHorizontalScroll(page: Page) {
  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
  expect(overflow, "le operazioni non devono scorrere in orizzontale").toBeLessThanOrEqual(0);
}

test("INV-2: le operazioni sono esattamente quelle del motore", async ({ page }) => {
  test.setTimeout(180_000);
  await page.setViewportSize({ width: 1366, height: 768 });
  const anchor = await openOperations(page);
  const engine = await engineOperations(page, anchor);

  const register = page.locator('[data-operations-ready="1"]');
  await expect(register).toHaveAttribute(
    "data-operations-rows",
    String(engine.rows.length),
  );
  await expect(register).toHaveAttribute(
    "data-operations-matching",
    String(engine.matching),
  );
  await expect(register).toHaveAttribute(
    "data-operations-purchases",
    String(engine.purchase_total.minor),
  );
  await expect(register).toHaveAttribute(
    "data-operations-sales",
    String(engine.sale_total.minor),
  );
  await expect(register).toHaveAttribute(
    "data-operations-income",
    String(engine.income_total.minor),
  );
  await expect(register).toHaveAttribute(
    "data-operations-fees",
    String(engine.fees_total.minor),
  );

  const rows = page.locator("[data-operations-row]");
  await expect(rows).toHaveCount(engine.rows.length);
  for (const row of engine.rows) {
    const line = page.locator(`[data-operations-row="${row.id}"]`);
    await expect(line).toHaveCount(1);
    await expect(line).toHaveAttribute("data-operation-kind", row.kind);
    await expect(line).toHaveAttribute(
      "data-operation-amount",
      String(row.amount.minor),
    );
    await expect(line).toHaveAttribute(
      "data-operation-fees",
      row.fees ? String(row.fees.minor) : "",
    );
    const text = compact(await line.innerText());
    expect(text).toContain(compact(row.security_name));
    expect(text).toContain(compact(row.account));
    expect(text).toContain(compact(row.amount.text));
    if (row.fees) expect(text).toContain(compact(row.fees.text));
  }

  const body = compact(await page.locator("body").innerText());
  expect(body).toContain(compact(engine.purchase_total.text));
  expect(body).toContain(compact(engine.sale_total.text));
  expect(body).toContain(compact(engine.income_total.text));
  expect(
    compact(await page.locator("[data-operations-rule]").innerText()),
  ).toContain(compact("commissioni note"));

  const kindOptions = page.locator('[data-operations-filter="kind"] select option');
  await expect(kindOptions).toHaveCount(engine.kinds.length + 1);
  const accountOptions = page.locator('[data-operations-filter="account"] select option');
  await expect(accountOptions).toHaveCount(engine.accounts.length + 1);
  const securityOptions = page.locator(
    '[data-operations-filter="security"] select option',
  );
  await expect(securityOptions).toHaveCount(engine.securities.length + 1);

  await expectNoHorizontalScroll(page);

  const results = await new AxeBuilder({ page }).analyze();
  const blocking = results.violations.filter(
    (violation) => violation.impact === "serious" || violation.impact === "critical",
  );
  expect(blocking, blocking.map((violation) => violation.id).join(",")).toEqual([]);
});

test("INV-2: il filtro per tipo rilegge il motore e si azzera", async ({ page }) => {
  test.setTimeout(120_000);
  await page.setViewportSize({ width: 1366, height: 768 });
  const anchor = await openOperations(page);
  const engine = await engineOperations(page, anchor);
  const kind = engine.kinds[0];
  expect(kind).toBeTruthy();

  const filtered = await engineOperations(page, anchor, { kind: kind!.id });
  await page
    .locator('[data-operations-filter="kind"] select')
    .selectOption(kind!.id);
  await page
    .locator(
      `[data-operations-ready="1"][data-operations-matching="${filtered.matching}"]`,
    )
    .waitFor({ state: "visible" });
  await expect(page.locator("[data-operations-row]")).toHaveCount(
    filtered.rows.length,
  );
  for (const row of filtered.rows) {
    await expect(
      page.locator(`[data-operations-row="${row.id}"]`),
    ).toHaveAttribute("data-operation-kind", kind!.id);
  }
  expect(compact(await page.locator("body").innerText())).toContain(
    compact(filtered.purchase_total.text),
  );

  await page.locator("[data-operations-reset]").click();
  await page
    .locator(
      `[data-operations-ready="1"][data-operations-matching="${engine.matching}"]`,
    )
    .waitFor({ state: "visible" });
  await expect(page.locator("[data-operations-row]")).toHaveCount(
    engine.rows.length,
  );
});

test("INV-2: vuoto, filtri senza righe e limite si dichiarano", async ({ page }) => {
  test.setTimeout(120_000);
  await page.setViewportSize({ width: 1366, height: 768 });

  await openOperations(page, EMPTY_STORY);
  await expect(page.locator('[data-operations-empty="1"]')).toHaveCount(1);
  await expect(page.locator("[data-operations-row]")).toHaveCount(0);
  expect(compact(await page.locator("[data-operations-empty-box]").innerText())).toContain(
    compact("Nessuna operazione registrata"),
  );
  await expectNoHorizontalScroll(page);

  await openOperations(page, FILTERS_STORY);
  await expect(page.locator('[data-operations-empty="1"]')).toHaveCount(1);
  expect(compact(await page.locator("[data-operations-empty-box]").innerText())).toContain(
    compact("Nessuna operazione corrisponde ai filtri scelti"),
  );

  await openOperations(page, LIMIT_STORY);
  await expect(page.locator('[data-operations-truncated="1"]')).toHaveCount(1);
  await expect(page.locator("[data-operations-row]")).toHaveCount(4);
  expect(compact(await page.locator("[data-operations-status]").innerText())).toContain(
    compact("Prime 4 di 245 operazioni"),
  );
  await expectNoHorizontalScroll(page);
});

test("INV-2: se il motore non risponde la pagina lo dichiara", async ({ page }) => {
  test.setTimeout(120_000);
  await page.setViewportSize({ width: 1366, height: 768 });
  await page.route("**/api/securities/operations", (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/json",
      body: JSON.stringify({ code: "engine_failed", message: "motore non disponibile" }),
    }),
  );
  await page.goto(STORY);
  await page
    .locator("#ladle-root [data-theme]")
    .first()
    .waitFor({ state: "visible" });
  const error = page.locator("[data-operations-error]");
  await error.waitFor({ state: "visible" });
  expect(compact(await error.innerText())).toContain(
    compact("Operazioni non disponibili"),
  );
  await expect(page.locator("[data-operations-retry]")).toBeVisible();
  await expect(page.locator("[data-operations-row]")).toHaveCount(0);
});
