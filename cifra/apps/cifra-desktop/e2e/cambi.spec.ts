import AxeBuilder from "@axe-core/playwright";
import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--cambi&theme=light&density=comfortable";
const FIXTURE = "/?mode=preview&story=schermate--cambi-pieno&theme=dark&density=comfortable";

interface Report {
  base: string;
  rate_year: number;
  first_year: number;
  last_year: number;
  rows: { name: string; currency: string; fx_effect: string | null }[];
  exposures: { code: string }[];
  series: { code: string }[];
  foreign_share: string;
  covered_share: string;
  source: string;
  source_url: string;
  license: string;
  missing: string[];
}

async function report(request: APIRequestContext): Promise<Report> {
  const response = await request.post("/api/settings/currency", {
    data: { as_of: "2026-12-10" },
  });
  expect(response.ok()).toBe(true);
  return (await response.json()) as Report;
}

async function open(page: Page, url = STORY): Promise<void> {
  test.setTimeout(180_000);
  await page.goto(url);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await page.locator('[data-currency-ready="1"]').waitFor({ state: "visible" });
}

test("IMP-3: la pagina legge gli stessi cambi del motore, senza rete", async ({ page }) => {
  await open(page);
  const panel = page.locator('[data-currency-ready="1"]');
  const engine = await report(page.request);

  await expect(panel).toHaveAttribute("data-currency-base", engine.base);
  await expect(panel).toHaveAttribute("data-currency-rate-year", String(engine.rate_year));
  await expect(panel).toHaveAttribute("data-currency-rows", String(engine.rows.length));
  await expect(panel).toHaveAttribute("data-currency-foreign-share", engine.foreign_share);
  await expect(panel).toHaveAttribute("data-currency-covered-share", engine.covered_share);

  // L'anno del tasso è dichiarato, e l'ultimo anno della tabella è quello vero.
  await expect(page.locator("[data-currency-facts]")).toContainText(
    `Tasso dell'anno ${engine.rate_year}`,
  );
  await expect(page.locator("[data-currency-quote]")).toContainText("non un download live");

  // Provenienza e licenza in pagina, non solo nel codice.
  await expect(page.locator('[data-currency-banner="1"]')).toContainText(
    "Tassi incorporati nel programma",
  );
  await expect(page.locator("[data-currency-source]")).toContainText("Eurostat");
  await expect(page.locator("[data-currency-source-url]")).toContainText("eurostat");
  await expect(page.locator("[data-currency-license]")).toContainText("CC BY 4.0");
  await expect(page.locator("[data-currency-missing-line]").first()).toContainText("2025");
});

test("IMP-3: la storia su fixture mostra effetto cambio, esposizione e andamento", async ({ page }) => {
  await open(page, FIXTURE);
  await expect(page.locator('[data-currency-row="ETF Mondo"]')).toContainText("-1,81 %");
  await expect(page.locator('[data-currency-row="ETF Svizzera"]')).toContainText("23,27 %");
  await expect(page.locator("[data-currency-exposure='USD']")).toContainText("-4,21 %");
  await expect(page.locator("[data-currency-exposure='CHF']")).toContainText("14,25 %");
  await expect(page.locator('[data-currency-chart="1"] svg')).toBeVisible();
  await expect(page.locator('[data-currency-series="USD"]')).toHaveCount(1);
  await expect(page.locator("[data-currency-facts]")).toContainText("15,41 %");
  // La liquidità non ha un effetto cambio inventato.
  await expect(page.locator('[data-currency-row="Conto in dollari"]')).toContainText("senza costo");
});

test("IMP-3: nessun blocco grave in chiaro e in scuro", async ({ page }) => {
  for (const theme of ["light", "dark"]) {
    test.setTimeout(120_000);
    await page.goto(`/?mode=preview&story=schermate--cambi&theme=${theme}&density=comfortable`);
    await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
    await page.locator('[data-currency-ready="1"]').waitFor({ state: "visible" });
    await page.evaluate(async () => {
      await document.fonts.ready;
    });
    const results = await new AxeBuilder({ page }).analyze();
    const blocking = results.violations.filter(
      (violation) => violation.impact === "serious" || violation.impact === "critical",
    );
    expect(
      blocking,
      `${theme}: ${blocking.map((violation) => `${violation.id}: ${violation.help}`).join(" | ")}`,
    ).toEqual([]);
  }
});
