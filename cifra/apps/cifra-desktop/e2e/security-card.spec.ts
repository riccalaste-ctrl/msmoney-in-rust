import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

const STORY =
  "/?mode=preview&story=schermate--scheda-strumento&theme=light&density=comfortable";
const CLOSED_STORY =
  "/?mode=preview&story=schermate--scheda-strumento-chiusa&theme=dark&density=comfortable";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--scheda-strumento-vuota&theme=light&density=comfortable";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EngineCard {
  as_of: string;
  base: string;
  security: {
    id: string;
    name: string;
    kind_label: string;
    ticker: string | null;
    currency: string;
  };
  position: {
    quantity: string;
    price: string;
    price_on: string | null;
    priced: boolean;
    cost: Money;
    market_value: Money;
    unrealized_gain: Money;
  };
  contributions: {
    unrealized_gain: Money;
    realized_gain: Money;
    income: Money;
    total: Money;
  };
  lots: {
    id: string;
    status: string;
    quantity_open: string;
    realized_gain: Money;
  }[];
  movements: { on: string; kind: string; amount: Money }[];
  prices: { on: string; value: string }[];
  securities: { id: string; label: string }[];
  rule: string;
  missing: string[];
}

function compact(text: string): string {
  return text.replace(/[\s\u00a0]/g, "").toLowerCase();
}

async function openCard(page: Page, story = STORY) {
  await page.goto(story);
  await page
    .locator("#ladle-root [data-theme]")
    .first()
    .waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(
    page.getByRole("heading", { name: "Scheda strumento", exact: true }),
  ).toBeVisible();
  await page.locator('[data-security-card-ready="1"]').waitFor({ state: "visible" });
}

async function engineCard(page: Page): Promise<EngineCard> {
  const wrapper = page.locator('[data-security-card-ready="1"]');
  const securityId = await wrapper.getAttribute("data-security-id");
  expect(securityId).toBeTruthy();
  const response = await page.request.post("/api/securities/card", {
    data: {
      security_id: securityId,
      as_of: "30/11/2026",
    },
  });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineCard;
}

async function expectNoHorizontalScroll(page: Page) {
  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
  expect(overflow, "la scheda non deve scorrere in orizzontale").toBeLessThanOrEqual(0);
}

test("INV-1a: la scheda mostra lo strumento scelto come il motore", async ({ page }) => {
  test.setTimeout(180_000);
  await page.setViewportSize({ width: 1366, height: 768 });
  await openCard(page);
  const engine = await engineCard(page);

  const card = page.locator('[data-security-card-ready="1"]');
  await expect(card).toHaveAttribute("data-security-id", engine.security.id);
  await expect(card).toHaveAttribute(
    "data-security-value",
    String(engine.position.market_value.minor),
  );
  await expect(card).toHaveAttribute("data-security-lots", String(engine.lots.length));
  await expect(card).toHaveAttribute(
    "data-security-movements",
    String(engine.movements.length),
  );
  await expect(card).toHaveAttribute(
    "data-security-realized",
    String(engine.contributions.realized_gain.minor),
  );

  const body = compact(await page.locator("body").innerText());
  expect(body).toContain(compact(engine.security.name));
  expect(body).toContain(compact(engine.security.kind_label));
  expect(body).toContain(compact(engine.position.market_value.text));
  expect(body).toContain(compact(engine.position.cost.text));
  expect(body).toContain(compact(engine.contributions.total.text));
  // Il realizzato è etichettato con la regola per lotto.
  expect(body).toContain(compact("Realizzato per lotto"));
  expect(
    compact(await page.locator("[data-security-rule]").innerText()),
  ).toContain(compact("per lotto"));

  // Lotti: una riga per lotto del motore, con stato e realizzato.
  await page.getByRole("button", { name: "Lotti", exact: true }).click();
  const lots = page.locator("[data-security-lot]");
  await expect(lots).toHaveCount(engine.lots.length);
  for (const lot of engine.lots) {
    const row = page.locator(`[data-security-lot="${lot.id}"]`);
    await expect(row).toHaveCount(1);
    await expect(row).toHaveAttribute("data-lot-status", lot.status);
    await expect(row).toHaveAttribute(
      "data-lot-realized",
      String(lot.realized_gain.minor),
    );
    expect(compact(await row.innerText())).toContain(
      compact(lot.status === "open" ? "Aperta" : "Chiusa"),
    );
  }

  // Movimenti: stessi tipi e stessi importi del motore.
  await page.getByRole("button", { name: "Movimenti", exact: true }).click();
  const movements = page.locator("[data-security-movement]");
  await expect(movements).toHaveCount(engine.movements.length);
  for (const [index, movement] of engine.movements.entries()) {
    await expect(movements.nth(index)).toHaveAttribute(
      "data-security-movement",
      movement.kind,
    );
    await expect(movements.nth(index)).toHaveAttribute(
      "data-movement-amount",
      String(movement.amount.minor),
    );
  }

  // Prezzo: storico del motore.
  await page.getByRole("button", { name: "Prezzo", exact: true }).click();
  await expect(page.locator("[data-price-on]")).toHaveCount(engine.prices.length);

  // Il selettore offre gli strumenti del motore e ricarica la scheda.
  const options = page.locator("[data-security-select] select option");
  await expect(options).toHaveCount(engine.securities.length);
  const other = engine.securities.find((option) => option.id !== engine.security.id);
  expect(other).toBeTruthy();
  await page.locator("[data-security-select] select").selectOption(other!.id);
  await page
    .locator(`[data-security-card-ready="1"][data-security-id="${other!.id}"]`)
    .waitFor({ state: "visible" });
  const otherResponse = await page.request.post("/api/securities/card", {
    data: { security_id: other!.id, as_of: "30/11/2026" },
  });
  expect(otherResponse.ok()).toBe(true);
  const otherCard = (await otherResponse.json()) as EngineCard;
  await expect(page.locator('[data-security-card-ready="1"]')).toHaveAttribute(
    "data-security-value",
    String(otherCard.position.market_value.minor),
  );
  expect(compact(await page.locator("body").innerText())).toContain(
    compact(otherCard.security.name),
  );

  await expectNoHorizontalScroll(page);

  const results = await new AxeBuilder({ page }).analyze();
  const blocking = results.violations.filter(
    (violation) => violation.impact === "serious" || violation.impact === "critical",
  );
  expect(blocking, blocking.map((violation) => violation.id).join(",")).toEqual([]);
});

test("INV-1a: posizione chiusa e strumento senza dati si dichiarano", async ({ page }) => {
  test.setTimeout(120_000);
  await page.setViewportSize({ width: 1366, height: 768 });

  await openCard(page, CLOSED_STORY);
  const missing = compact(await page.locator("[data-security-missing]").innerText());
  expect(missing).toContain(compact("Nessuna quota aperta alla data"));
  expect(compact(await page.locator("body").innerText())).toContain(
    compact("Realizzato per lotto"),
  );
  await page.getByRole("button", { name: "Lotti", exact: true }).click();
  await expect(page.locator('[data-lot-status="closed"]')).toHaveCount(1);
  await expectNoHorizontalScroll(page);

  await openCard(page, EMPTY_STORY);
  const empty = compact(await page.locator("[data-security-missing]").innerText());
  expect(empty).toContain(compact("Nessun lotto registrato"));
  expect(empty).toContain(compact("Nessun prezzo registrato"));
  await page.getByRole("button", { name: "Lotti", exact: true }).click();
  await expect(page.locator("[data-security-lots-empty]")).toHaveCount(1);
  await page.getByRole("button", { name: "Movimenti", exact: true }).click();
  await expect(page.locator("[data-security-movements-empty]")).toHaveCount(1);
  await page.getByRole("button", { name: "Prezzo", exact: true }).click();
  await expect(page.locator("[data-security-prices-empty]")).toHaveCount(1);
  await expectNoHorizontalScroll(page);
});

test("INV-1a: se il motore non risponde la scheda lo dichiara", async ({ page }) => {
  test.setTimeout(120_000);
  await page.setViewportSize({ width: 1366, height: 768 });
  await page.route("**/api/securities/card", (route) =>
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
  const error = page.locator("[data-security-error]");
  await error.waitFor({ state: "visible" });
  expect(compact(await error.innerText())).toContain(
    compact("Scheda non disponibile"),
  );
  await expect(page.locator("[data-security-retry]")).toBeVisible();
  await expect(page.locator("[data-security-lot]")).toHaveCount(0);
});
