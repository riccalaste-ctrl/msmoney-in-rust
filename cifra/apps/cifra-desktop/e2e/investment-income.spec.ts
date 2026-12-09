import { expect, test } from "@playwright/test";

const API = "http://127.0.0.1:8787";
const STORY =
  "/?mode=preview&story=schermate--reddito-investimenti&theme=light&density=comfortable";

/** "12,9%" dal motore, allineato al formato della pagina. */
function percent(raw: string): string {
  const value = Number(raw.replace("%", "").replace(".", "").replace(",", "."));
  return `${value.toLocaleString("it-IT", { maximumFractionDigits: 1 })} %`;
}

test.describe("Reddito", () => {
  test("confronta previsione, calendario e yield con la risposta del motore", async ({ page }) => {
    const response = await page.request.post(`${API}/api/portfolio/income`, {
      data: { as_of: "2026-11-30" },
    });
    expect(response.ok()).toBeTruthy();
    const report = await response.json();
    expect(report.trailing.minor).toBeGreaterThan(0);
    expect(report.instruments.length).toBeGreaterThan(0);
    expect(report.calendar.some((item: { scheduled: boolean }) => item.scheduled)).toBe(true);

    await page.goto(STORY);
    await expect(page.locator('[data-income-report-ready="1"]')).toBeVisible();

    await expect(page.locator('[data-income-report-basis="history"]')).toBeVisible();
    await expect(page.locator('[data-income-report-forecast-text]')).toHaveText(
      report.forecast_12m.text,
    );
    await expect(page.getByText(report.trailing.text).first()).toBeVisible();

    const rows = page.locator("[data-income-report-event]");
    await expect(rows).toHaveCount(report.calendar.length);
    const scheduled = page.locator('[data-income-report-event-scheduled="1"]');
    await expect(scheduled).toHaveCount(
      report.calendar.filter((item: { scheduled: boolean }) => item.scheduled).length,
    );
    await expect(rows.first()).toHaveAttribute(
      "data-income-report-event-gross",
      String(report.calendar[0].gross.minor),
    );

    const instruments = page.locator("[data-income-report-instrument]");
    await expect(instruments).toHaveCount(report.instruments.length);
    await expect(instruments.first()).toHaveAttribute(
      "data-income-report-yoc",
      report.instruments[0].yield_on_cost,
    );

    const yieldText = percent(report.yield_on_cost);
    await expect(page.locator('[data-income-report-yield-text="' + report.yield_on_cost + '"]'))
      .toHaveText(yieldText);
    const currentText = percent(report.current_yield);
    await expect(page.locator('[data-income-report-current-text="' + report.current_yield + '"]'))
      .toHaveText(currentText);
    // Il motore restituisce già percentuali: 12,9% non deve diventare 1290%.
    expect(yieldText).not.toContain("1290");
    expect(yieldText).not.toContain("1.290");
  });

  test("lo stato programmato dichiara la base dei proventi futuri", async ({ page }) => {
    await page.goto(
      "/?mode=preview&story=schermate--reddito-programmato&theme=light&density=comfortable",
    );
    await expect(page.locator('[data-income-report-basis="scheduled"]')).toBeVisible();
    await expect(page.getByText("proventi futuri registrati").first()).toBeVisible();
    await expect(page.locator('[data-income-report-forecast-text]')).toHaveText("3.850,00 €");
  });

  test("lo stato vuoto spiega l'assenza di proventi", async ({ page }) => {
    await page.goto(
      "/?mode=preview&story=schermate--reddito-vuoto&theme=light&density=comfortable",
    );
    await expect(page.locator('[data-income-report-empty="1"]')).toBeVisible();
    await expect(page.getByText("Nessun provento registrato")).toBeVisible();
    await expect(page.getByText("Nessuno strumento con proventi.")).toBeVisible();
  });
});
