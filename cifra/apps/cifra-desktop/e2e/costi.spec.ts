import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--costi&theme=light&density=comfortable";
const FULL_STORY = "/?mode=preview&story=schermate--costi-pieno&theme=dark&density=comfortable";
const EMPTY_STORY = "/?mode=preview&story=schermate--costi-vuoto&theme=light&density=compact";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EngineLine {
  name: string;
  value: Money;
  ter: string | null;
  annual_cost: Money | null;
  covered: boolean;
}

interface EngineImpact {
  years: number;
  gross_final: Money;
  net_final: Money;
  drag: Money;
  simple_cumulative_cost: Money;
}

interface EngineCosts {
  as_of: string;
  total_value: Money;
  lines: EngineLine[];
  ter_weighted: string | null;
  ter_annual_cost: Money;
  coverage: string;
  uncovered_value: Money;
  fees_annual: Money;
  fees_period_start: string;
  fees_period_end: string;
  fees_operations: number;
  stamp_duty_base: Money;
  stamp_duty: Money | null;
  stamp_duty_rate: string | null;
  stamp_duty_status: string;
  total_annual_cost: Money;
  total_is_partial: boolean;
  annual_cost_rate: string | null;
  impact: EngineImpact[];
  impact_absent_reason: string | null;
  missing: string[];
  empty: string | null;
  rule: string;
}

async function engine(
  request: APIRequestContext,
  asOf: string,
  grossReturn = "0.05",
  annualContribution = "0",
): Promise<EngineCosts> {
  const response = await request.post("/api/costs", {
    data: { as_of: asOf, gross_return: grossReturn, annual_contribution: annualContribution },
  });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineCosts;
}

async function openStory(page: Page, story = STORY): Promise<EngineCosts | null> {
  test.setTimeout(180_000);
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  const ready = page.locator('[data-costs-ready="1"]');
  await ready.waitFor({ state: "visible" });
  if (story !== STORY) return null;
  // La pagina live parte senza rendimento lordo (A1: nessun default): per il
  // confronto col motore si applica l'ipotesi 5 % come nel golden DOMAIN §20.
  await page.locator("[data-costs-gross-return]").fill("5");
  await page.getByRole("button", { name: "Aggiorna ipotesi" }).click();
  await page.locator('[data-costs-impact-row="10"]').waitFor({ state: "visible" });
  const asOf = await ready.getAttribute("data-costs-as-of");
  return engine(page.request, asOf!.split("/").reverse().join("-"));
}

test("INV-7: cifre, tavola, bollo e impatto sono quelli del motore", async ({ page }) => {
  const data = (await openStory(page))!;
  const ready = page.locator("[data-costs-ready]");
  await expect(ready).toHaveAttribute("data-costs-ter-minor", String(data.ter_annual_cost.minor));
  await expect(ready).toHaveAttribute("data-costs-fees-minor", String(data.fees_annual.minor));
  await expect(ready).toHaveAttribute(
    "data-costs-total-minor",
    String(data.total_annual_cost.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-costs-total-partial",
    data.total_is_partial ? "1" : "0",
  );
  await expect(ready).toHaveAttribute("data-costs-coverage", data.coverage);
  await expect(ready).toHaveAttribute("data-costs-lines", String(data.lines.length));
  await expect(ready).toHaveAttribute("data-costs-impact", String(data.impact.length));

  for (const line of data.lines) {
    const row = page.locator(`[data-costs-line="${line.name}"]`);
    await expect(row).toHaveAttribute("data-costs-covered", line.covered ? "1" : "0");
    await expect(row).toHaveAttribute("data-costs-value-minor", String(line.value.minor));
    await expect(row).toHaveAttribute("data-costs-ter", line.ter ?? "");
    await expect(row).toHaveAttribute(
      "data-costs-annual-minor",
      line.annual_cost ? String(line.annual_cost.minor) : "",
    );
  }

  await expect(page.locator("[data-costs-fees-start]")).toHaveAttribute(
    "data-costs-fees-start",
    data.fees_period_start,
  );
  await expect(page.locator("[data-costs-fees-end]")).toHaveAttribute(
    "data-costs-fees-end",
    data.fees_period_end,
  );
  await expect(page.locator("[data-costs-fees-operations]")).toHaveAttribute(
    "data-costs-fees-operations",
    String(data.fees_operations),
  );

  await expect(page.locator("[data-costs-stamp-status]")).toHaveAttribute(
    "data-costs-stamp-status",
    data.stamp_duty_status,
  );
  await expect(page.locator("[data-costs-stamp-rate]")).toHaveAttribute(
    "data-costs-stamp-rate",
    data.stamp_duty_rate ?? "",
  );
  if (data.stamp_duty === null) {
    await expect(page.locator("[data-costs-stamp]")).toContainText("non disponibile");
    await expect(page.locator("[data-costs-partial-note]")).toBeVisible();
  }

  for (const point of data.impact) {
    const row = page.locator(`[data-costs-impact-row="${point.years}"]`);
    await expect(row).toHaveAttribute("data-costs-gross-minor", String(point.gross_final.minor));
    await expect(row).toHaveAttribute("data-costs-net-minor", String(point.net_final.minor));
    await expect(row).toHaveAttribute("data-costs-drag-minor", String(point.drag.minor));
    await expect(row).toHaveAttribute(
      "data-costs-simple-minor",
      String(point.simple_cumulative_cost.minor),
    );
  }
  await expect(page.locator("[data-costs-scenario]")).toContainText(
    "Scenario simulato, non previsione",
  );
});

test("INV-7: senza rendimento lordo l'impatto resta assente", async ({ page }) => {
  const data = (await openStory(page))!;
  await page.locator("[data-costs-gross-return]").fill("");
  await page.getByRole("button", { name: "Aggiorna ipotesi" }).click();
  await expect(page.locator('[data-costs-ready="1"]')).toBeVisible();
  await expect(page.locator("[data-costs-impact-absent]")).toBeVisible();
  await expect(page.locator("[data-costs-impact-absent]")).toContainText(
    "scegli un rendimento lordo ipotetico",
  );
  await expect(page.locator("[data-costs-impact-row]")).toHaveCount(0);
  const absent = await engine(page.request, data.as_of.split("/").reverse().join("-"), "");
  expect(absent.impact).toEqual([]);
  expect(absent.impact_absent_reason).toContain("scegli un rendimento lordo ipotetico");
  expect(absent.total_annual_cost.minor).toBe(data.total_annual_cost.minor);
});

test("INV-7: il cambio di ipotesi aggiorna la tabella dell'impatto", async ({ page }) => {
  const data = (await openStory(page))!;
  const asOf = data.as_of.split("/").reverse().join("-");
  const before = await page
    .locator('[data-costs-impact-row="10"]')
    .getAttribute("data-costs-drag-minor");

  await page.locator("[data-costs-gross-return]").fill("10");
  await page.locator("[data-costs-contribution]").fill("1000");
  await page.getByRole("button", { name: "Aggiorna ipotesi" }).click();

  const updated = await engine(page.request, asOf, "0.10", "1000");
  expect(updated.impact.length).toBe(3);
  for (const point of updated.impact) {
    const row = page.locator(`[data-costs-impact-row="${point.years}"]`);
    await expect(row).toHaveAttribute("data-costs-gross-minor", String(point.gross_final.minor));
    await expect(row).toHaveAttribute("data-costs-drag-minor", String(point.drag.minor));
  }
  const after = await page
    .locator('[data-costs-impact-row="10"]')
    .getAttribute("data-costs-drag-minor");
  expect(after).not.toBe(before);
  expect(after).toBe(String(updated.impact[0]!.drag.minor));
});

test("INV-7: la storia completa dichiara copertura parziale e bollo non disponibile", async ({
  page,
}) => {
  await openStory(page, FULL_STORY);
  const ready = page.locator("[data-costs-ready]");
  await expect(ready).toHaveAttribute("data-costs-ter-minor", "3364");
  await expect(ready).toHaveAttribute("data-costs-total-minor", "3364");
  await expect(ready).toHaveAttribute("data-costs-total-partial", "1");
  await expect(ready).toHaveAttribute("data-costs-coverage", "63,0%");
  await expect(ready).toHaveAttribute("data-costs-lines", "2");
  await expect(ready).toHaveAttribute("data-costs-impact", "3");
  await expect(page.locator('[data-costs-line="ETF globale azionario"]')).toHaveAttribute(
    "data-costs-covered",
    "1",
  );
  await expect(page.locator('[data-costs-line="Obbligazione governativa"]')).toHaveAttribute(
    "data-costs-covered",
    "0",
  );
  await expect(page.locator('[data-costs-impact-row="10"]')).toHaveAttribute(
    "data-costs-drag-minor",
    "51905",
  );
  await expect(page.locator("[data-costs-uncovered-note]")).toContainText(
    "Il costo reale è almeno 33,64 €",
  );
  await expect(page.locator("[data-costs-stamp-status]")).toHaveAttribute(
    "data-costs-stamp-status",
    "unverified",
  );
  await expect(page.getByText("33,64 €").first()).toBeVisible();
});

test("INV-7: senza posizioni la pagina dichiara i limiti", async ({ page }) => {
  await openStory(page, EMPTY_STORY);
  const ready = page.locator("[data-costs-ready]");
  await expect(ready).toHaveAttribute("data-costs-lines", "0");
  await expect(ready).toHaveAttribute("data-costs-impact", "0");
  await expect(ready).toHaveAttribute("data-costs-total-minor", "0");
  await expect(page.locator("[data-costs-empty]")).toContainText(
    "Nessuna posizione in portafoglio alla data.",
  );
  await expect(page.locator("[data-costs-impact-absent]")).toBeVisible();
  await expect(page.locator("[data-costs-line]")).toHaveCount(0);
  await expect(page.locator("[data-costs-impact-row]")).toHaveCount(0);
});
