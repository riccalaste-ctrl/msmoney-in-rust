import { expect, test, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--se-vendo-oggi&theme=light&density=comfortable";
const UNVERIFIED_STORY =
  "/?mode=preview&story=schermate--se-vendo-oggi-senza-regola&theme=light&density=compact";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--se-vendo-oggi-vuoto&theme=light&density=compact";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface SellLine {
  name: string;
  account: string;
  acquired_on: string;
  quantity: string;
  market_value: Money;
  cost: Money;
  gain: Money;
  priced: boolean;
}

interface SellReport {
  year: number;
  as_of: string;
  base: string;
  lines: SellLine[];
  lots: number;
  total_value: Money;
  total_cost: Money;
  net_latent: Money;
  latent_gains: Money;
  latent_losses: Money;
  prior_losses: { year: number; amount: Money; expiry_year: number | null; expiring: boolean }[];
  compensable_loss: Money | null;
  taxable_gain: Money | null;
  tax_due: Money | null;
  net_after_tax: Money | null;
  rate: string | null;
  rule_info: { year: number; status: string; source: string | null };
  rule: string;
  empty: boolean;
  missing: string[];
}

function compact(text: string): string {
  return text.replace(/[\s\u00a0]/g, "").replace(/−/g, "-");
}

/** Apre una storia con dati fissi (nessuna chiamata al motore). */
async function openStory(page: Page, url: string): Promise<void> {
  await page.goto(url);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(page.getByRole("heading", { name: "Se vendo oggi", exact: true })).toBeVisible();
  await page.locator('[data-sell-ready="1"]').waitFor({ state: "visible" });
}

/** Apre la storia viva e restituisce la risposta del motore. */
async function openSimulator(page: Page, url: string): Promise<SellReport> {
  const response = page.waitForResponse((item) => item.url().includes("/api/tax/sell-simulator"));
  await openStory(page, url);
  return (await (await response).json()) as SellReport;
}

function amount(page: Page, row: string) {
  return page.locator(`[data-sell-row="${row}"]`);
}

test("FIS-3: valore, latente e netto arrivano dal motore", async ({ page }) => {
  test.setTimeout(180_000);
  const report = await openSimulator(page, STORY);

  await expect(amount(page, "value")).toHaveAttribute("data-sell-amount", String(report.total_value.minor));
  await expect(amount(page, "cost")).toHaveAttribute("data-sell-amount", String(report.total_cost.minor));
  await expect(amount(page, "latent-gains")).toHaveAttribute(
    "data-sell-amount",
    String(report.latent_gains.minor),
  );
  await expect(amount(page, "latent-losses")).toHaveAttribute(
    "data-sell-amount",
    String(report.latent_losses.minor),
  );
  await expect(amount(page, "net-latent")).toHaveAttribute(
    "data-sell-amount",
    String(report.net_latent.minor),
  );

  // Senza regola verificata il motore lascia imposta e netto vuoti.
  if (report.net_after_tax === null) {
    await expect(page.locator("[data-sell-net]")).toContainText("Non stimato");
  } else {
    const net = compact(report.net_after_tax.text);
    await expect(page.locator("[data-sell-net]")).toContainText(report.net_after_tax.text.split(" ")[0]);
    expect(compact(await page.locator("[data-sell-net]").innerText())).toContain(net);
  }
  if (report.tax_due === null) {
    await expect(amount(page, "tax")).toContainText("Non stimato");
  } else {
    await expect(amount(page, "tax")).toHaveAttribute("data-sell-amount", String(report.tax_due.minor));
  }

  // Le righe della tavola sono i lotti aperti del motore, nello stesso ordine.
  await expect(page.locator("[data-sell-lot]")).toHaveCount(report.lines.length);
  for (const [index, line] of report.lines.entries()) {
    await expect(page.locator(`[data-sell-lot="${index}"]`)).toHaveAttribute(
      "data-sell-lot-gain",
      String(line.gain.minor),
    );
    await expect(page.locator(`[data-sell-lot="${index}"]`)).toContainText(line.name);
  }
  await expect(page.locator("[data-sell-rule]")).toHaveAttribute(
    "data-sell-rule",
    report.rule_info.status,
  );
});

test("FIS-3: senza regola verificata imposta e netto non sono stimati", async ({ page }) => {
  test.setTimeout(180_000);
  await openStory(page, UNVERIFIED_STORY);

  await expect(page.locator("[data-sell-rule]")).toHaveAttribute("data-sell-rule", "unverified");
  await expect(page.locator("[data-sell-net]")).toContainText("Non stimato");
  await expect(amount(page, "tax")).toContainText("Non stimato");
  await expect(amount(page, "compensable")).toContainText("Non stimato");
  await expect(page.getByRole("heading", { name: "Dati mancanti" })).toBeVisible();
});

test("FIS-3: senza lotti aperti la pagina dichiara il vuoto", async ({ page }) => {
  test.setTimeout(180_000);
  await openStory(page, EMPTY_STORY);

  await expect(page.getByText("Nessun lotto aperto alla data", { exact: false })).toBeVisible();
  await expect(page.locator("[data-sell-lot]")).toHaveCount(0);
  await expect(page.locator("[data-sell-status]")).toContainText("0");
});
