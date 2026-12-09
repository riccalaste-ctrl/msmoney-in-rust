import { expect, test, type APIRequestContext, type Locator, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--veicoli&theme=light&density=comfortable";
const FULL_STORY = "/?mode=preview&story=schermate--veicoli-pieno&theme=dark&density=comfortable";
const EMPTY_STORY = "/?mode=preview&story=schermate--veicoli-vuoto&theme=light&density=compact";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EnginePoint {
  valued_on: string;
  value: Money;
  change: Money | null;
  days_since_previous: number | null;
}

interface EngineGood {
  label: string;
  section: string;
  purchase_on: string;
  purchase_value: Money;
  current_on: string;
  current_value: Money;
  points: EnginePoint[];
  depreciation: Money;
  depreciation_percent: string | null;
  days: number;
  years: string | null;
  average_linear_rate_per_year: Money | null;
  expected_sale: Money;
  ownership_cost: Money;
  single_valuation: boolean;
}

interface EngineVehicles {
  as_of: string;
  base: string;
  vehicles: EngineGood[];
  other_goods: EngineGood[];
  totals: {
    purchase: Money;
    current: Money;
    depreciation: Money;
    depreciation_percent: string | null;
  };
  rule: string;
  missing: string[];
  empty: boolean;
}

async function engine(request: APIRequestContext, asOf: string): Promise<EngineVehicles> {
  const response = await request.post("/api/wealth/vehicles", { data: { as_of: asOf } });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineVehicles;
}

async function openStory(page: Page, story = STORY): Promise<EngineVehicles | null> {
  test.setTimeout(180_000);
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  const ready = page.locator('[data-vehicles-ready="1"]');
  await ready.waitFor({ state: "visible" });
  if (story !== STORY) return null;
  const asOf = await ready.getAttribute("data-vehicles-as-of");
  return engine(page.request, asOf!.split("/").reverse().join("-"));
}

async function checkGood(page: Page, good: EngineGood) {
  const card = page.locator(`[data-vehicles-good="${good.section}:${good.label}"]`);
  await expect(card).toHaveAttribute(
    "data-vehicles-good-purchase-minor",
    String(good.purchase_value.minor),
  );
  await expect(card).toHaveAttribute("data-vehicles-good-purchase-on", good.purchase_on);
  await expect(card).toHaveAttribute(
    "data-vehicles-good-current-minor",
    String(good.current_value.minor),
  );
  await expect(card).toHaveAttribute("data-vehicles-good-current-on", good.current_on);
  await expect(card).toHaveAttribute(
    "data-vehicles-good-depreciation-minor",
    String(good.depreciation.minor),
  );
  await expect(card).toHaveAttribute(
    "data-vehicles-good-depreciation-percent",
    good.depreciation_percent ?? "",
  );
  await expect(card).toHaveAttribute(
    "data-vehicles-good-rate-minor",
    good.average_linear_rate_per_year ? String(good.average_linear_rate_per_year.minor) : "",
  );
  await expect(card).toHaveAttribute("data-vehicles-good-days", String(good.days));
  await expect(card).toHaveAttribute("data-vehicles-good-years", good.years ?? "");
  await expect(card).toHaveAttribute(
    "data-vehicles-good-expected-minor",
    String(good.expected_sale.minor),
  );
  await expect(card).toHaveAttribute(
    "data-vehicles-good-ownership-minor",
    String(good.ownership_cost.minor),
  );
  await expect(card).toHaveAttribute("data-vehicles-good-points", String(good.points.length));
  await expect(card).toHaveAttribute(
    "data-vehicles-good-single",
    good.single_valuation ? "1" : "0",
  );
  for (const point of good.points) {
    const row = card.locator(`[data-vehicles-point="${point.valued_on}"]`);
    await expect(row).toHaveAttribute(
      "data-vehicles-point-value-minor",
      String(point.value.minor),
    );
    await expect(row).toHaveAttribute(
      "data-vehicles-point-change-minor",
      point.change ? String(point.change.minor) : "",
    );
    await expect(row).toHaveAttribute(
      "data-vehicles-point-days",
      point.days_since_previous === null ? "" : String(point.days_since_previous),
    );
  }
}

async function checkTotals(ready: Locator, data: EngineVehicles) {
  await expect(ready).toHaveAttribute(
    "data-vehicles-totals-purchase-minor",
    String(data.totals.purchase.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-vehicles-totals-current-minor",
    String(data.totals.current.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-vehicles-totals-depreciation-minor",
    String(data.totals.depreciation.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-vehicles-totals-depreciation-percent",
    data.totals.depreciation_percent ?? "",
  );
  await expect(ready).toHaveAttribute("data-vehicles-count", String(data.vehicles.length));
  await expect(ready).toHaveAttribute(
    "data-vehicles-other-count",
    String(data.other_goods.length),
  );
  await expect(ready).toHaveAttribute("data-vehicles-empty", data.empty ? "1" : "0");
}

test("PAT-4 veicoli: cifre, curve e totali sono quelli del motore", async ({ page }) => {
  const data = (await openStory(page))!;
  const ready = page.locator("[data-vehicles-ready]");
  await checkTotals(ready, data);
  for (const good of data.vehicles) {
    await checkGood(page, good);
  }
  await page.getByRole("button", { name: "Altri beni durevoli" }).click();
  for (const good of data.other_goods) {
    await checkGood(page, good);
  }
  if (data.other_goods.length === 0) {
    await expect(page.locator("[data-vehicles-section-empty]")).toContainText(
      "Nessun bene in questa sezione.",
    );
  }
  await expect(page.locator("[data-vehicles-rule]")).toContainText("senza stime di mercato");
});

test("PAT-4 veicoli: la storia piena dichiara i totali del golden §3", async ({ page }) => {
  await openStory(page, FULL_STORY);
  const ready = page.locator("[data-vehicles-ready]");
  await expect(ready).toHaveAttribute("data-vehicles-totals-purchase-minor", "2500000");
  await expect(ready).toHaveAttribute("data-vehicles-totals-current-minor", "1780000");
  await expect(ready).toHaveAttribute("data-vehicles-totals-depreciation-minor", "720000");
  await expect(ready).toHaveAttribute("data-vehicles-totals-depreciation-percent", "-0.2880");
  await expect(ready).toHaveAttribute("data-vehicles-count", "2");
  await expect(ready).toHaveAttribute("data-vehicles-other-count", "0");
  await expect(ready).toHaveAttribute("data-vehicles-empty", "0");

  const auto = page.locator('[data-vehicles-good="veicolo:Auto"]');
  await expect(auto).toHaveAttribute("data-vehicles-good-purchase-minor", "2000000");
  await expect(auto).toHaveAttribute("data-vehicles-good-purchase-on", "01/01/2024");
  await expect(auto).toHaveAttribute("data-vehicles-good-current-minor", "1400000");
  await expect(auto).toHaveAttribute("data-vehicles-good-current-on", "30/11/2026");
  await expect(auto).toHaveAttribute("data-vehicles-good-depreciation-minor", "600000");
  await expect(auto).toHaveAttribute("data-vehicles-good-depreciation-percent", "-0.30");
  await expect(auto).toHaveAttribute("data-vehicles-good-rate-minor", "205968");
  await expect(auto).toHaveAttribute("data-vehicles-good-days", "1064");
  await expect(auto).toHaveAttribute(
    "data-vehicles-good-years",
    "2.913073237508555783709787817",
  );
  await expect(auto).toHaveAttribute("data-vehicles-good-expected-minor", "1400000");
  await expect(auto).toHaveAttribute("data-vehicles-good-ownership-minor", "600000");
  await expect(auto).toHaveAttribute("data-vehicles-good-points", "4");
  await expect(auto.locator('[data-vehicles-point="31/12/2024"]')).toHaveAttribute(
    "data-vehicles-point-change-minor",
    "-200000",
  );
  await expect(auto.locator('[data-vehicles-point="31/12/2025"]')).toHaveAttribute(
    "data-vehicles-point-change-minor",
    "-250000",
  );
  await expect(auto.locator('[data-vehicles-point="30/11/2026"]')).toHaveAttribute(
    "data-vehicles-point-change-minor",
    "-150000",
  );
  await expect(auto.locator('[data-vehicles-point="30/11/2026"]')).toHaveAttribute(
    "data-vehicles-point-days",
    "334",
  );

  const moto = page.locator('[data-vehicles-good="veicolo:Moto"]');
  await expect(moto).toHaveAttribute("data-vehicles-good-purchase-minor", "500000");
  await expect(moto).toHaveAttribute("data-vehicles-good-current-minor", "380000");
  await expect(moto).toHaveAttribute("data-vehicles-good-depreciation-minor", "120000");
  await expect(moto).toHaveAttribute("data-vehicles-good-depreciation-percent", "-0.24");
  await expect(moto).toHaveAttribute("data-vehicles-good-rate-minor", "41194");

  await expect(page.getByText("20.000,00 €").first()).toBeVisible();
  await expect(page.getByText("7.200,00 €").first()).toBeVisible();
  await expect(page.getByText("-30 %").first()).toBeVisible();
  await expect(page.locator("[data-vehicles-missing]")).toContainText("Costi di gestione");
  await expect(page.locator("[data-vehicles-missing]")).toContainText("stesso nome");

  await page.getByRole("button", { name: "Altri beni durevoli" }).click();
  await expect(page.locator("[data-vehicles-section-empty]")).toContainText(
    "Nessun bene in questa sezione.",
  );
});

test("PAT-4 veicoli: l'archivio vuoto dichiara l'assenza di beni", async ({ page }) => {
  await openStory(page, EMPTY_STORY);
  const ready = page.locator("[data-vehicles-ready]");
  await expect(ready).toHaveAttribute("data-vehicles-count", "0");
  await expect(ready).toHaveAttribute("data-vehicles-other-count", "0");
  await expect(ready).toHaveAttribute("data-vehicles-empty", "1");
  await expect(ready).toHaveAttribute("data-vehicles-totals-depreciation-minor", "0");
  await expect(page.locator("[data-vehicles-empty-note]")).toContainText(
    "Nessun veicolo né altro bene durevole in archivio",
  );
  await expect(page.locator("[data-vehicles-good]")).toHaveCount(0);
});
