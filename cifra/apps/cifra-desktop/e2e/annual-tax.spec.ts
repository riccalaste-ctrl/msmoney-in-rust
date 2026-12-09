import { expect, test, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--quadro-fiscale&theme=light&density=comfortable";
const CALCULATED_STORY =
  "/?mode=preview&story=schermate--quadro-fiscale-calcolato&theme=light&density=comfortable";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--quadro-fiscale-vuoto&theme=light&density=compact";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface TaxReport {
  year: number;
  as_of: string;
  base: string;
  realized_gains: Money;
  realized_losses: Money;
  net_realized: Money;
  income: Money;
  financial_assets: Money;
  foreign_financial_assets: Money;
  capital_gains_tax: Money | null;
  stamp_duty: Money | null;
  ivafe: Money | null;
  total_tax: Money | null;
  rule_info: {
    year: number;
    status: string;
    source: string;
    verified_on: string | null;
    verified_by: string | null;
    notes: string | null;
    capital_gains_rate: string;
    stamp_duty_rate: string;
    ivafe_rate: string;
  };
  rule: string;
  missing: string[];
  empty: boolean;
}

function compact(text: string): string {
  return text.replace(/[\s\u00a0]/g, "").replace(/−/g, "-");
}

async function openTax(page: Page): Promise<TaxReport> {
  const response = page.waitForResponse((item) => item.url().includes("/api/tax/annual"));
  await page.goto(STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(page.getByRole("heading", { name: "Quadro dell'anno", exact: true })).toBeVisible();
  await page.locator('[data-annual-tax-ready="1"]').waitFor({ state: "visible" });
  const body = (await (await response).json()) as TaxReport;
  return body;
}

test("FIS-1: basi e stato della regola arrivano dal motore", async ({ page }) => {
  test.setTimeout(120_000);
  await page.setViewportSize({ width: 1366, height: 768 });
  const report = await openTax(page);

  // Le regole del repository sono seed non verificati: nessuna imposta calcolata.
  expect(report.rule_info.status).toBe("unverified");
  expect(report.capital_gains_tax).toBeNull();
  expect(report.total_tax).toBeNull();

  const root = page.locator('[data-annual-tax-ready="1"]');
  await expect(root).toHaveAttribute("data-annual-tax-status", report.rule_info.status);
  await expect(root).toHaveAttribute("data-annual-tax-empty", "0");
  await expect(page.locator('[data-annual-tax-banner="1"]')).toContainText(
    "verificare col commercialista",
  );

  for (const [key, value] of Object.entries({
    realized_gains: report.realized_gains,
    realized_losses: report.realized_losses,
    net_realized: report.net_realized,
    income: report.income,
    financial_assets: report.financial_assets,
    foreign_financial_assets: report.foreign_financial_assets,
  })) {
    const row = page.locator(`[data-tax-base="${key}"]`);
    await expect(row).toHaveAttribute("data-tax-base-amount", String(value.minor));
    expect(compact(await row.innerText())).toContain(compact(value.text));
  }

  for (const key of ["capital_gains", "stamp_duty", "ivafe", "total"]) {
    const row = page.locator(`[data-tax-line="${key}"]`);
    await expect(row).toHaveAttribute("data-tax-amount", "");
    expect(compact(await row.innerText())).toContain(compact("Non stimata"));
  }
  await expect(page.locator('[data-annual-tax-hero=""]')).toHaveText("Non disponibile");

  // Le aliquote restano frazioni nel motore: 0.26 vale 26 %, non 2.600 %.
  const rates = page.locator("[data-tax-line] td:last-child");
  await expect(rates.first()).toHaveText("26 %");
  expect(await page.locator('[data-tax-line="capital_gains"]').innerText()).not.toContain(
    "2.600",
  );

  await expect(page.locator("[data-tax-rule-status]")).toHaveAttribute(
    "data-tax-rule-status",
    report.rule_info.status,
  );
  await expect(page.locator("[data-tax-rule-source]")).toHaveAttribute(
    "data-tax-rule-source",
    report.rule_info.source,
  );
  await expect(page.locator("[data-tax-rule-year]")).toHaveAttribute(
    "data-tax-rule-year",
    String(report.rule_info.year),
  );
  expect(compact(await page.locator("[data-tax-rule-source]").innerText())).toContain(
    compact(report.rule_info.source),
  );
  const omitted = page.locator("[data-annual-tax-omitted] li");
  await expect(omitted).toHaveCount(report.missing.length);
  await expect(omitted.first()).toHaveText(report.missing[0]);
});

test("FIS-1: con regola verificata il totale è quello del motore", async ({ page }) => {
  await page.goto(CALCULATED_STORY);
  await page.locator('[data-annual-tax-ready="1"]').waitFor({ state: "visible" });
  await expect(page.locator('[data-annual-tax-status="verified"]')).toBeVisible();
  await expect(page.locator('[data-annual-tax-total="44990"]')).toBeVisible();
  await expect(page.locator('[data-annual-tax-hero="44990"]')).toHaveText("449,90 €");
  await expect(page.locator('[data-tax-line="total"]')).toHaveAttribute(
    "data-tax-amount",
    "44990",
  );
  await expect(page.locator('[data-tax-rule-verified-on]')).toHaveAttribute(
    "data-tax-rule-verified-on",
    "2026-03-02",
  );
  await expect(page.locator("[data-tax-rule-source]")).toHaveAttribute(
    "data-tax-rule-source",
    "rules/IT/2026.toml",
  );
});

test("FIS-1: senza posizioni il quadro dichiara il vuoto", async ({ page }) => {
  await page.goto(EMPTY_STORY);
  await page.locator('[data-annual-tax-ready="1"]').waitFor({ state: "visible" });
  await expect(page.locator('[data-annual-tax-empty="1"]')).toBeVisible();
  await expect(page.getByText("Nessuna posizione finanziaria nel periodo")).toBeVisible();
  await expect(page.locator('[data-tax-base="net_realized"]')).toHaveAttribute(
    "data-tax-base-amount",
    "0",
  );
});
