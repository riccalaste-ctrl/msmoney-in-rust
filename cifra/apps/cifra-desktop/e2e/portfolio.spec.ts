import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--portafoglio&theme=light&density=comfortable";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--portafoglio-vuoto&theme=light&density=comfortable";
const LIMIT_STORY =
  "/?mode=preview&story=schermate--portafoglio-limite&theme=dark&density=comfortable";
const FILTERS_STORY =
  "/?mode=preview&story=schermate--portafoglio-filtri&theme=light&density=comfortable";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EngineLine {
  security_id: string;
  name: string;
  kind_label: string;
  accounts: { id: string; name: string; quantity: string }[];
  market_value: Money;
  unrealized_gain: Money;
  realized_gain: Money;
  priced: boolean;
}

interface EngineRegister {
  as_of: string;
  lines: EngineLine[];
  accounts: { id: string; label: string }[];
  kinds: { id: string; label: string }[];
  currencies: { id: string; label: string }[];
  total_value: Money;
  total_cost: Money;
  unrealized_gain: Money;
  realized_gain: Money;
  matching: number;
  limit: number;
  truncated: boolean;
  empty: string | null;
  rule: string;
}

function compact(text: string): string {
  return text.replace(/[\s\u00a0]/g, "");
}

async function openRegister(page: Page, story = STORY) {
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(page.getByRole("heading", { name: "Portafoglio", exact: true })).toBeVisible();
  await page.locator('[data-portfolio-ready="1"]').waitFor({ state: "visible" });
}

async function engineRegister(
  page: Page,
  filters: { account_id?: string; kind?: string; currency?: string } = {},
): Promise<EngineRegister> {
  const asOf = await page
    .locator('[data-portfolio-ready="1"]')
    .getAttribute("data-portfolio-as-of");
  expect(asOf).toBeTruthy();
  const response = await page.request.post("/api/portfolio/register", {
    data: { as_of: asOf, ...filters },
  });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineRegister;
}

async function expectNoHorizontalScroll(page: Page) {
  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
  expect(overflow, "il registro non deve scorrere in orizzontale").toBeLessThanOrEqual(0);
}

test("INV-1: il registro mostra esattamente le posizioni del motore", async ({ page }) => {
  test.setTimeout(180_000);
  await page.setViewportSize({ width: 1366, height: 768 });
  await openRegister(page);
  const engine = await engineRegister(page);

  const register = page.locator('[data-portfolio-ready="1"]');
  await expect(register).toHaveAttribute("data-portfolio-as-of", engine.as_of);
  await expect(register).toHaveAttribute("data-portfolio-lines", String(engine.lines.length));
  await expect(register).toHaveAttribute("data-portfolio-matching", String(engine.matching));
  await expect(register).toHaveAttribute(
    "data-portfolio-truncated",
    engine.truncated ? "1" : "0",
  );
  await expect(register).toHaveAttribute("data-portfolio-total-value", String(engine.total_value.minor));
  await expect(register).toHaveAttribute("data-portfolio-total-cost", String(engine.total_cost.minor));
  await expect(register).toHaveAttribute("data-portfolio-total-gain", String(engine.unrealized_gain.minor));
  await expect(register).toHaveAttribute(
    "data-portfolio-total-realized",
    String(engine.realized_gain.minor),
  );

  // Ogni riga del motore è in tavola, nell'ordine del motore, con valore e P/L.
  const rows = page.locator("[data-portfolio-line]");
  await expect(rows).toHaveCount(engine.lines.length);
  for (const [index, line] of engine.lines.entries()) {
    const row = page.locator(`[data-portfolio-line="${line.security_id}"]`);
    await expect(row).toHaveCount(1);
    const text = compact(await row.innerText());
    expect(text).toContain(compact(line.name));
    expect(text).toContain(compact(line.kind_label));
    expect(text).toContain(compact(line.market_value.text));
    for (const share of line.accounts) {
      expect(text).toContain(compact(share.name));
    }
    await expect(row).toHaveAttribute("data-value", String(line.market_value.minor));
    await expect(row).toHaveAttribute("data-realized", String(line.realized_gain.minor));
    await expect(row).toHaveAttribute("data-priced", line.priced ? "1" : "0");
    if (index > 0) {
      expect(line.market_value.minor <= engine.lines[index - 1]!.market_value.minor).toBe(true);
    }
  }

  // I totali del motore e la regola sono in pagina.
  const body = compact(await page.locator("body").innerText());
  expect(body).toContain(compact(engine.total_value.text));
  expect(body).toContain(compact(engine.realized_gain.text));
  expect(body).toContain(compact(`${engine.matching}`));
  expect(compact(await page.locator("[data-portfolio-rule]").innerText())).toContain(
    compact(engine.rule),
  );

  // Le scelte dei filtri sono quelle offerte dal motore.
  const accountOptions = page.locator('[data-portfolio-filter="account"] select option');
  await expect(accountOptions).toHaveCount(engine.accounts.length + 1);
  const kindOptions = page.locator('[data-portfolio-filter="kind"] select option');
  await expect(kindOptions).toHaveCount(engine.kinds.length + 1);

  await expectNoHorizontalScroll(page);

  const results = await new AxeBuilder({ page }).analyze();
  const blocking = results.violations.filter(
    (violation) => violation.impact === "serious" || violation.impact === "critical",
  );
  expect(blocking, blocking.map((violation) => violation.id).join(",")).toEqual([]);
});

test("INV-1: il filtro per conto ripartisce le quote come il motore", async ({ page }) => {
  test.setTimeout(120_000);
  await page.setViewportSize({ width: 1366, height: 768 });
  await openRegister(page);
  const engine = await engineRegister(page);
  const account = engine.accounts[0];
  expect(account).toBeTruthy();

  const filtered = await engineRegister(page, { account_id: account!.id });
  await page
    .locator('[data-portfolio-filter="account"] select')
    .selectOption(account!.id);
  await page
    .locator(`[data-portfolio-ready="1"][data-portfolio-matching="${filtered.matching}"]`)
    .waitFor({ state: "visible" });

  const register = page.locator('[data-portfolio-ready="1"]');
  await expect(register).toHaveAttribute("data-portfolio-total-value", String(filtered.total_value.minor));
  await expect(register).toHaveAttribute("data-portfolio-lines", String(filtered.lines.length));
  await expect(page.locator("[data-portfolio-line]")).toHaveCount(filtered.lines.length);
  const body = compact(await page.locator("body").innerText());
  expect(body).toContain(compact(account!.label));

  // Azzerando i filtri il registro torna completo.
  await page.locator("[data-portfolio-reset]").click();
  await page
    .locator(`[data-portfolio-ready="1"][data-portfolio-matching="${engine.matching}"]`)
    .waitFor({ state: "visible" });
  await expect(page.locator("[data-portfolio-line]")).toHaveCount(engine.lines.length);
  await expectNoHorizontalScroll(page);
});

test("INV-1: registro vuoto, filtri senza righe e limite si dichiarano", async ({ page }) => {
  test.setTimeout(120_000);
  await page.setViewportSize({ width: 1366, height: 768 });

  await openRegister(page, EMPTY_STORY);
  await expect(page.locator('[data-portfolio-empty="1"]')).toHaveCount(1);
  await expect(page.locator("[data-portfolio-line]")).toHaveCount(0);
  const empty = compact(await page.locator("[data-portfolio-empty-box]").innerText());
  expect(empty).toContain(compact("Nessuna posizione registrata"));
  await expectNoHorizontalScroll(page);

  await openRegister(page, FILTERS_STORY);
  await expect(page.locator('[data-portfolio-empty="1"]')).toHaveCount(1);
  expect(compact(await page.locator("[data-portfolio-empty-box]").innerText())).toContain(
    compact("Nessuna posizione corrisponde ai filtri scelti"),
  );

  await openRegister(page, LIMIT_STORY);
  await expect(page.locator('[data-portfolio-truncated="1"]')).toHaveCount(1);
  const shown = page.locator("[data-portfolio-line]");
  await expect(shown).toHaveCount(3);
  const status = compact(await page.locator("[data-portfolio-status]").innerText());
  expect(status).toContain(compact("Prime 3 di 137 posizioni"));
  await expectNoHorizontalScroll(page);
});

test("INV-1: se il motore non risponde la pagina lo dichiara", async ({ page }) => {
  test.setTimeout(120_000);
  await page.setViewportSize({ width: 1366, height: 768 });
  await page.route("**/api/portfolio/register", (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/json",
      body: JSON.stringify({ code: "engine_failed", message: "motore non disponibile" }),
    }),
  );
  await page.goto(STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  const error = page.locator("[data-portfolio-error]");
  await error.waitFor({ state: "visible" });
  expect(compact(await error.innerText())).toContain(compact("Registro non disponibile"));
  await expect(page.locator("[data-portfolio-line]")).toHaveCount(0);
  await expectNoHorizontalScroll(page);
});
