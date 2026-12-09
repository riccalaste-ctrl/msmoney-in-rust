import { expect, test, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--plus-e-minusvalenze&theme=light&density=comfortable";
const CALCULATED_STORY =
  "/?mode=preview&story=schermate--plus-e-minusvalenze-calcolato&theme=light&density=comfortable";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--plus-e-minusvalenze-vuoto&theme=light&density=compact";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface RealizedLine {
  date: string;
  name: string;
  quantity: string;
  proceeds: Money;
  cost: Money;
  gain: Money;
}

interface CarryLine {
  year: number;
  amount: Money;
  expiry_year: number | null;
  expiring: boolean;
}

interface RealizedReport {
  year: number;
  as_of: string;
  base: string;
  realizations: RealizedLine[];
  realized_gains: Money;
  realized_losses: Money;
  net_realized: Money;
  latent_gains: Money;
  latent_losses: Money;
  net_latent: Money;
  prior_losses: CarryLine[];
  remaining_losses: CarryLine[];
  compensable_loss: Money | null;
  taxable_gain: Money | null;
  tax_debit: Money | null;
  tax_credit: Money | null;
  carry_years: number | null;
  rule_info: {
    year: number;
    status: string;
    source: string | null;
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

async function openRealized(page: Page): Promise<RealizedReport> {
  const response = page.waitForResponse((item) => item.url().includes("/api/tax/realized"));
  await page.goto(STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(page.getByRole("heading", { name: "Plus e minusvalenze", exact: true })).toBeVisible();
  await page.locator('[data-realized-ready="1"]').waitFor({ state: "visible" });
  return (await (await response).json()) as RealizedReport;
}

test("FIS-2: lo scarico dell'anno arriva dal motore", async ({ page }) => {
  test.setTimeout(180_000);
  await page.setViewportSize({ width: 1366, height: 768 });
  const current = await openRealized(page);

  // Il seed demo non ha scarichi nell'anno corrente: il registro parte vuoto.
  const root = page.locator('[data-realized-ready="1"]');
  await expect(root).toHaveAttribute("data-realized-year", String(current.year));
  await expect(root).toHaveAttribute("data-realized-status", current.rule_info.status);
  await expect(page.locator('[data-realized-banner="1"]')).toContainText(
    "verificare col commercialista",
  );

  // Il selettore dell'anno chiede al motore il periodo con lo scarico del seed.
  const older = page.waitForResponse((item) => item.url().includes("/api/tax/realized"));
  await page.getByLabel("Anno").selectOption("2025");
  const report = (await (await older).json()) as RealizedReport;
  expect(report.year).toBe(2025);
  expect(report.realizations.length).toBeGreaterThan(0);

  await expect(root).toHaveAttribute("data-realized-year", "2025");
  await expect(root).toHaveAttribute("data-realized-rows", String(report.realizations.length));
  await expect(root).toHaveAttribute("data-realized-empty", report.empty ? "1" : "0");

  for (const [index, line] of report.realizations.entries()) {
    const row = page.locator(`[data-realized-row="${index}"]`);
    await expect(row).toHaveAttribute("data-realized-row-date", line.date);
    await expect(row).toHaveAttribute("data-realized-row-gain", String(line.gain.minor));
    expect(compact(await row.innerText())).toContain(compact(line.proceeds.text));
    expect(compact(await row.innerText())).toContain(compact(line.cost.text));
  }

  for (const [key, value] of Object.entries({
    realized_gains: report.realized_gains,
    realized_losses: report.realized_losses,
    net_realized: report.net_realized,
    latent_gains: report.latent_gains,
    latent_losses: report.latent_losses,
    net_latent: report.net_latent,
  })) {
    const row = page.locator(`[data-realized-total="${key}"]`);
    await expect(row).toHaveAttribute("data-realized-total-amount", String(value.minor));
    expect(compact(await row.innerText())).toContain(compact(value.text));
  }

  await expect(root).toHaveAttribute("data-realized-net", String(report.net_realized.minor));
  await expect(root).toHaveAttribute("data-realized-latent", String(report.net_latent.minor));
  await expect(page.locator('[data-realized-hero]')).toHaveAttribute(
    "data-realized-hero",
    String(report.net_realized.minor),
  );

  // Regola del repository non verificata: debito e credito restano vuoti, non zero.
  expect(report.rule_info.status).toBe("unverified");
  expect(report.tax_debit).toBeNull();
  expect(report.tax_credit).toBeNull();
  await expect(root).toHaveAttribute("data-realized-debit", "");
  await expect(root).toHaveAttribute("data-realized-credit", "");
  for (const key of ["taxable_gain", "compensable_loss", "tax_debit", "tax_credit"]) {
    const row = page.locator(`[data-realized-tax="${key}"]`);
    await expect(row).toHaveAttribute("data-realized-tax-amount", "");
    expect(compact(await row.innerText())).toContain(compact("Non stimata"));
  }

  await expect(page.locator("[data-realized-rule-status]")).toHaveAttribute(
    "data-realized-rule-status",
    report.rule_info.status,
  );
  await expect(page.locator("[data-realized-rule-source]")).toHaveAttribute(
    "data-realized-rule-source",
    report.rule_info.source ?? "",
  );
  const omitted = page.locator("[data-realized-missing] li");
  await expect(omitted).toHaveCount(report.missing.length);
});

test("FIS-2: il filtro tipo restringe soltanto le righe già calcolate", async ({ page }) => {
  test.setTimeout(120_000);
  await openRealized(page);
  const older = page.waitForResponse((item) => item.url().includes("/api/tax/realized"));
  await page.getByLabel("Anno").selectOption("2025");
  const report = (await (await older).json()) as RealizedReport;
  const root = page.locator('[data-realized-ready="1"]');

  const gains = report.realizations.filter((line) => line.gain.minor > 0).length;
  const losses = report.realizations.filter((line) => line.gain.minor < 0).length;

  await page.getByLabel("Tipo").selectOption("gains");
  await expect(root).toHaveAttribute("data-realized-shown", String(gains));
  await expect(root).toHaveAttribute("data-realized-rows", String(report.realizations.length));

  await page.getByLabel("Tipo").selectOption("losses");
  await expect(root).toHaveAttribute("data-realized-shown", String(losses));

  await page.getByLabel("Tipo").selectOption("all");
  await expect(root).toHaveAttribute(
    "data-realized-shown",
    String(report.realizations.length),
  );
});

test("FIS-2: con regola verificata debito, credito e riporto arrivano dal motore", async ({
  page,
}) => {
  await page.goto(CALCULATED_STORY);
  await page.locator('[data-realized-ready="1"]').waitFor({ state: "visible" });
  await expect(page.locator('[data-realized-status="verified"]')).toBeVisible();
  await expect(page.locator('[data-realized-debit="2158"]')).toBeVisible();
  await expect(page.locator('[data-realized-credit="442"]')).toBeVisible();
  await expect(page.locator('[data-realized-hero="8300"]')).toHaveText("83,00 €");
  await expect(page.locator('[data-realized-tax="tax_debit"]')).toHaveAttribute(
    "data-realized-tax-amount",
    "2158",
  );
  await expect(page.locator('[data-realized-rule-verified-on]')).toHaveAttribute(
    "data-realized-rule-verified-on",
    "2025-03-02",
  );
  await expect(page.locator("[data-realized-rule-source]")).toHaveAttribute(
    "data-realized-rule-source",
    "rules/IT/2025.toml",
  );
  const prior = page.locator('[data-realized-carry="prior"][data-realized-carry-count="1"]');
  await expect(prior).toBeVisible();
  await expect(page.locator('tbody[data-realized-carry="prior"] [data-realized-carry-year]')).toHaveCount(1);
});

test("FIS-2: senza scarichi il registro dichiara il vuoto", async ({ page }) => {
  await page.goto(EMPTY_STORY);
  await page.locator('[data-realized-ready="1"]').waitFor({ state: "visible" });
  await expect(page.locator('[data-realized-empty="1"]')).toBeVisible();
  await expect(page.getByText("Nessuno scarico in questo anno")).toBeVisible();
  await expect(page.locator('[data-realized-total="net_realized"]')).toHaveAttribute(
    "data-realized-total-amount",
    "0",
  );
});
