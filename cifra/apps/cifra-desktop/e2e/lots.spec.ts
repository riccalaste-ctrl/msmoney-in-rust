import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--lotti&theme=light&density=comfortable";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--lotti-vuoti&theme=light&density=comfortable";
const FILTERS_STORY =
  "/?mode=preview&story=schermate--lotti-filtri&theme=dark&density=comfortable";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EngineLot {
  id: string;
  security_name: string;
  account: string;
  acquired_on: string;
  quantity_open: string;
  quantity_disposed: string;
  unit_cost: string;
  cost_currency: string;
  cost: Money;
  market_value: Money;
  unrealized_gain: Money;
  realized_gain: Money;
  method: string;
  method_label: string;
  status: string;
  priced: boolean;
}

interface EngineLots {
  as_of: string;
  rows: EngineLot[];
  matching: number;
  open_count: number;
  closed_count: number;
  open_cost: Money;
  open_value: Money;
  unrealized_gain: Money;
  realized_gain: Money;
  empty: string | null;
  rule: string;
  missing: string[];
}

function compact(text: string): string {
  return text.replace(/[\s\u00a0]/g, "").toLowerCase();
}

function decimal(text: string): string {
  return text.replace(".", ",");
}

async function openLots(page: Page, story = STORY): Promise<{ as_of: string }> {
  const live = story === STORY;
  const anchor = live
    ? page.waitForRequest((request) =>
        request.url().includes("/api/securities/lots"),
      )
    : null;
  await page.goto(story);
  await page
    .locator("#ladle-root [data-theme]")
    .first()
    .waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(
    page.getByRole("heading", { name: "Lotti e costo fiscale", exact: true }),
  ).toBeVisible();
  await page.locator('[data-lots-ready="1"]').waitFor({ state: "visible" });
  if (!anchor) return { as_of: "" };
  const body = JSON.parse((await anchor).postData() ?? "{}") as { as_of: string };
  return { as_of: body.as_of };
}

async function engineLots(
  page: Page,
  asOf: string,
  filters: { status?: string; account_id?: string; security_id?: string } = {},
): Promise<EngineLots> {
  const response = await page.request.post("/api/securities/lots", {
    data: { as_of: asOf, ...filters },
  });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineLots;
}

async function expectNoHorizontalScroll(page: Page) {
  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
  expect(overflow, "i lotti non devono scorrere in orizzontale").toBeLessThanOrEqual(0);
}

test("INV-3: i lotti sono esattamente quelli del motore", async ({ page }) => {
  test.setTimeout(180_000);
  await page.setViewportSize({ width: 1366, height: 768 });
  const anchor = await openLots(page);
  const engine = await engineLots(page, anchor.as_of);

  const register = page.locator('[data-lots-ready="1"]');
  await expect(register).toHaveAttribute("data-lots-rows", String(engine.rows.length));
  await expect(register).toHaveAttribute(
    "data-lots-matching",
    String(engine.matching),
  );

  const status = page.locator("[data-lots-status]");
  await expect(status).toHaveAttribute(
    "data-lots-open-count",
    String(engine.open_count),
  );
  await expect(status).toHaveAttribute(
    "data-lots-closed-count",
    String(engine.closed_count),
  );
  await expect(status).toHaveAttribute(
    "data-lots-open-cost",
    String(engine.open_cost.minor),
  );
  await expect(status).toHaveAttribute(
    "data-lots-open-value",
    String(engine.open_value.minor),
  );
  await expect(status).toHaveAttribute(
    "data-lots-unrealized",
    String(engine.unrealized_gain.minor),
  );
  await expect(status).toHaveAttribute(
    "data-lots-realized",
    String(engine.realized_gain.minor),
  );

  const rows = page.locator("[data-lot-id]");
  await expect(rows).toHaveCount(engine.rows.length);
  for (const lot of engine.rows) {
    const line = page.locator(`[data-lot-id="${lot.id}"]`);
    await expect(line).toHaveCount(1);
    await expect(line).toHaveAttribute("data-lot-status", lot.status);
    await expect(line).toHaveAttribute("data-lot-method", lot.method);
    await expect(line).toHaveAttribute(
      "data-lot-realized",
      String(lot.realized_gain.minor),
    );
    await expect(line).toHaveAttribute("data-lot-cost", String(lot.cost.minor));
    await expect(line).toHaveAttribute(
      "data-lot-value",
      String(lot.market_value.minor),
    );
    await expect(line).toHaveAttribute(
      "data-lot-unrealized",
      String(lot.unrealized_gain.minor),
    );
    const text = compact(await line.innerText());
    expect(text).toContain(compact(lot.security_name));
    expect(text).toContain(compact(lot.account));
    expect(text).toContain(compact(decimal(lot.unit_cost)));
    expect(text).toContain(compact(decimal(lot.quantity_open)));
    expect(text).toContain(compact(decimal(lot.quantity_disposed)));
    expect(text).toContain(compact(lot.cost.text));
    expect(text).toContain(compact(lot.market_value.text));
    expect(text).toContain(compact(lot.unrealized_gain.text));
    expect(text).toContain(compact(lot.realized_gain.text));
  }

  const body = compact(await page.locator("body").innerText());
  expect(body).toContain(compact(engine.open_cost.text));
  expect(body).toContain(compact(engine.open_value.text));
  expect(body).toContain(compact(engine.realized_gain.text));
  expect(compact(await page.locator("[data-lots-rule]").innerText())).toContain(
    compact("metodo"),
  );

  await expectNoHorizontalScroll(page);

  const results = await new AxeBuilder({ page }).analyze();
  const blocking = results.violations.filter(
    (violation) => violation.impact === "serious" || violation.impact === "critical",
  );
  expect(blocking, blocking.map((violation) => violation.id).join(",")).toEqual([]);
});

test("INV-3: il filtro per stato rilegge il motore e si azzera", async ({ page }) => {
  test.setTimeout(120_000);
  await page.setViewportSize({ width: 1366, height: 768 });
  const anchor = await openLots(page);
  const engine = await engineLots(page, anchor.as_of);
  expect(engine.closed_count).toBeGreaterThan(0);

  const closed = await engineLots(page, anchor.as_of, { status: "closed" });
  await page.locator('[data-lots-filter="status"] select').selectOption("closed");
  await page
    .locator(`[data-lots-ready="1"][data-lots-matching="${closed.matching}"]`)
    .waitFor({ state: "visible" });
  await expect(page.locator("[data-lot-id]")).toHaveCount(closed.rows.length);
  for (const lot of closed.rows) {
    await expect(page.locator(`[data-lot-id="${lot.id}"]`)).toHaveAttribute(
      "data-lot-status",
      "closed",
    );
  }
  await expect(page.locator("[data-lots-status]")).toHaveAttribute(
    "data-lots-realized",
    String(closed.realized_gain.minor),
  );

  await page.locator("[data-lots-reset]").click();
  await page
    .locator(`[data-lots-ready="1"][data-lots-matching="${engine.matching}"]`)
    .waitFor({ state: "visible" });
  await expect(page.locator("[data-lot-id]")).toHaveCount(engine.rows.length);
});

test("INV-3: vuoto e filtri senza righe si dichiarano", async ({ page }) => {
  test.setTimeout(120_000);
  await page.setViewportSize({ width: 1366, height: 768 });

  await openLots(page, EMPTY_STORY);
  await expect(page.locator('[data-lots-empty="1"]')).toHaveCount(1);
  await expect(page.locator("[data-lot-id]")).toHaveCount(0);
  expect(compact(await page.locator("[data-lots-empty-box]").innerText())).toContain(
    compact("Nessun lotto registrato"),
  );
  await expectNoHorizontalScroll(page);

  await openLots(page, FILTERS_STORY);
  await expect(page.locator('[data-lots-empty="1"]')).toHaveCount(1);
  expect(compact(await page.locator("[data-lots-empty-box]").innerText())).toContain(
    compact("Nessun lotto corrisponde ai filtri scelti"),
  );
});

test("INV-3: se il motore non risponde la pagina lo dichiara", async ({ page }) => {
  test.setTimeout(120_000);
  await page.setViewportSize({ width: 1366, height: 768 });
  await page.route("**/api/securities/lots", (route) =>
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
  const error = page.locator("[data-lots-error]");
  await error.waitFor({ state: "visible" });
  expect(compact(await error.innerText())).toContain(compact("Lotti non disponibili"));
  await expect(page.locator("[data-lots-retry]")).toBeVisible();
  await expect(page.locator("[data-lot-id]")).toHaveCount(0);
});
