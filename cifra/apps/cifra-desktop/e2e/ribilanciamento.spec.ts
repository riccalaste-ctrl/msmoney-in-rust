import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

// I test condividono l'archivio e2e (il salvataggio dei target scrive):
// l'ordine nel file conta — prima lo stato senza target, poi il salvataggio.
test.describe.configure({ mode: "serial" });

const STORY = "/?mode=preview&story=schermate--ribilanciamento&theme=light&density=comfortable";
const FULL_STORY =
  "/?mode=preview&story=schermate--ribilanciamento-pieno&theme=dark&density=comfortable";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--ribilanciamento-vuoto&theme=light&density=compact";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EngineLine {
  label: string;
  current: Money;
  current_weight: string;
  target_weight: string;
  target_now: Money;
  drift: Money;
  drift_points: string;
  flagged: boolean;
  add: Money;
  weight_after: string;
  buy_full: Money;
  sell_full: Money;
}

interface EngineTarget {
  label: string;
  weight: string;
}

interface EngineRebalance {
  as_of: string;
  total_value: Money;
  total_after: Money;
  contribution: Money;
  lines: EngineLine[];
  targets: EngineTarget[];
  available_classes: string[];
  empty: boolean;
  targets_missing: boolean;
  rule: string;
  missing: string[];
}

async function engine(
  request: APIRequestContext,
  asOf: string,
  contribution = "0",
): Promise<EngineRebalance> {
  const response = await request.post("/api/portfolio/rebalance", {
    data: { as_of: asOf, contribution },
  });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineRebalance;
}

async function engineSaveTargets(
  request: APIRequestContext,
  asOf: string,
  contribution: string,
  targets: EngineTarget[],
): Promise<EngineRebalance> {
  const response = await request.post("/api/portfolio/rebalance/targets", {
    data: { as_of: asOf, contribution, targets },
  });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineRebalance;
}

async function openStory(page: Page, story = STORY): Promise<string> {
  test.setTimeout(180_000);
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  const ready = page.locator('[data-rebalance-ready="1"]');
  await ready.waitFor({ state: "visible" });
  const asOf = await ready.getAttribute("data-rebalance-as-of");
  return asOf!.split("/").reverse().join("-");
}

async function applyContribution(page: Page, contribution: string): Promise<void> {
  await page.locator("[data-rebalance-contribution]").fill(contribution);
  await page.getByRole("button", { name: "Aggiorna ipotesi" }).click();
  await expect(page.locator("[data-rebalance-ready]")).toHaveAttribute(
    "data-rebalance-contribution-minor",
    String(Math.round(Number(contribution.replace(",", ".")) * 100)),
  );
}

test("INV-10: senza target salvati la pagina chiede di impostarli e non inventa righe", async ({
  page,
}) => {
  const asOf = await openStory(page);
  const data = await engine(page.request, asOf, "0");
  expect(data.targets_missing).toBe(true);
  expect(data.lines).toEqual([]);
  expect(data.available_classes).toEqual(["Azioni", "Obbligazioni"]);

  const ready = page.locator("[data-rebalance-ready]");
  await expect(ready).toHaveAttribute("data-rebalance-targets-missing", "1");
  await expect(ready).toHaveAttribute("data-rebalance-lines", "0");
  await expect(page.locator("[data-rebalance-targets-missing-note]")).toBeVisible();
  await expect(page.locator("[data-rebalance-targets-missing-note]")).toContainText(
    "Nessun target salvato",
  );
  await expect(page.locator("[data-rebalance-available-classes]")).toHaveAttribute(
    "data-rebalance-available-classes",
    "Azioni|Obbligazioni",
  );
  await expect(page.locator("[data-rebalance-line]")).toHaveCount(0);
  // Il modulo target mostra le classi disponibili con pesi vuoti.
  await expect(page.locator('[data-rebalance-target="Azioni"]')).toHaveValue("");
  await expect(page.locator('[data-rebalance-target="Obbligazioni"]')).toHaveValue("");
});

test("INV-10: cifre, tavola e ribilanciamento completo sono quelli del motore", async ({
  page,
}) => {
  const asOf = await openStory(page);
  await engineSaveTargets(page.request, asOf, "10000", [
    { label: "Azioni", weight: "0.6" },
    { label: "Obbligazioni", weight: "0.4" },
  ]);
  await applyContribution(page, "10000");
  const data = await engine(page.request, asOf, "10000");

  const ready = page.locator("[data-rebalance-ready]");
  await expect(ready).toHaveAttribute("data-rebalance-targets-missing", "0");
  await expect(ready).toHaveAttribute("data-rebalance-total-minor", String(data.total_value.minor));
  await expect(ready).toHaveAttribute(
    "data-rebalance-total-after-minor",
    String(data.total_after.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-rebalance-contribution-minor",
    String(data.contribution.minor),
  );
  await expect(ready).toHaveAttribute("data-rebalance-lines", String(data.lines.length));
  await expect(page.locator("[data-rebalance-rule]")).toContainText(data.rule.slice(0, 40));

  for (const line of data.lines) {
    const row = page.locator(`[data-rebalance-line="${line.label}"]`);
    await expect(row).toHaveAttribute("data-rebalance-flagged", line.flagged ? "1" : "0");
    await expect(row).toHaveAttribute("data-rebalance-current-minor", String(line.current.minor));
    await expect(row).toHaveAttribute("data-rebalance-current-weight", line.current_weight);
    await expect(row).toHaveAttribute("data-rebalance-target-weight", line.target_weight);
    await expect(row).toHaveAttribute("data-rebalance-target-minor", String(line.target_now.minor));
    await expect(row).toHaveAttribute("data-rebalance-drift-minor", String(line.drift.minor));
    await expect(row).toHaveAttribute("data-rebalance-drift-points", line.drift_points);
    await expect(row).toHaveAttribute("data-rebalance-add-minor", String(line.add.minor));
    await expect(row).toHaveAttribute("data-rebalance-weight-after", line.weight_after);
    await expect(row).toHaveAttribute("data-rebalance-buy-minor", String(line.buy_full.minor));
    await expect(row).toHaveAttribute("data-rebalance-sell-minor", String(line.sell_full.minor));
  }
  // Somma degli add = versamento; somma acquisti = somma vendite.
  const adds = data.lines.reduce((total, line) => total + line.add.minor, 0);
  expect(adds).toBe(data.contribution.minor);
  const buys = data.lines.reduce((total, line) => total + line.buy_full.minor, 0);
  const sells = data.lines.reduce((total, line) => total + line.sell_full.minor, 0);
  expect(buys).toBe(sells);
  await expect(page.locator("[data-rebalance-full-note]")).toContainText(
    "ribilanciamento completo",
  );
  await expect(page.getByText("Scenario simulato, non previsione")).toBeVisible();
});

test("INV-10: il cambio di versamento aggiorna la tabella", async ({ page }) => {
  const asOf = await openStory(page);
  await engineSaveTargets(page.request, asOf, "10000", [
    { label: "Azioni", weight: "0.6" },
    { label: "Obbligazioni", weight: "0.4" },
  ]);
  await applyContribution(page, "10000");
  const before = await page
    .locator('[data-rebalance-line="Azioni"]')
    .getAttribute("data-rebalance-add-minor");

  await applyContribution(page, "0");
  const data = await engine(page.request, asOf, "0");
  expect(data.lines.every((line) => line.add.minor === 0)).toBe(true);
  expect(data.total_after.minor).toBe(data.total_value.minor);
  const after = await page
    .locator('[data-rebalance-line="Azioni"]')
    .getAttribute("data-rebalance-add-minor");
  expect(after).toBe("0");
  expect(after).not.toBe(before);
  await expect(page.locator("[data-rebalance-ready]")).toHaveAttribute(
    "data-rebalance-total-after-minor",
    String(data.total_after.minor),
  );
  for (const line of data.lines) {
    const row = page.locator(`[data-rebalance-line="${line.label}"]`);
    await expect(row).toHaveAttribute("data-rebalance-weight-after", line.weight_after);
    await expect(row).toHaveAttribute("data-rebalance-add-minor", "0");
  }
});

test("INV-10: salvataggio target dal modulo e ritorno del motore", async ({ page }) => {
  const asOf = await openStory(page);
  await engineSaveTargets(page.request, asOf, "0", [
    { label: "Azioni", weight: "0.6" },
    { label: "Obbligazioni", weight: "0.4" },
  ]);
  await page.locator("[data-rebalance-ready]").waitFor({ state: "visible" });

  await page.locator('[data-rebalance-target="Azioni"]').fill("70");
  await page.locator('[data-rebalance-target="Obbligazioni"]').fill("30");
  await expect(page.locator("[data-rebalance-targets-sum]")).toContainText("100 %");
  await page.locator("[data-rebalance-targets-save]").click();
  await page.locator("[data-rebalance-targets-saved-note]").waitFor({ state: "visible" });

  const data = await engine(page.request, asOf, "0");
  expect(data.targets).toEqual([
    { label: "Azioni", weight: "0.7" },
    { label: "Obbligazioni", weight: "0.3" },
  ]);
  expect(data.targets_missing).toBe(false);
  await expect(page.locator('[data-rebalance-line="Azioni"]')).toHaveAttribute(
    "data-rebalance-target-weight",
    "0.7",
  );
  await expect(page.locator('[data-rebalance-line="Obbligazioni"]')).toHaveAttribute(
    "data-rebalance-target-weight",
    "0.3",
  );
  // Ripristino dei target 60/40: gli altri test della suite non dipendono da
  // essi, ma l'archivio e2e resta nello stato iniziale.
  await engineSaveTargets(page.request, asOf, "0", [
    { label: "Azioni", weight: "0.6" },
    { label: "Obbligazioni", weight: "0.4" },
  ]);
});

test("INV-10: la storia completa dichiara totali e scostamenti del demo", async ({ page }) => {
  await openStory(page, FULL_STORY);
  const ready = page.locator("[data-rebalance-ready]");
  await expect(ready).toHaveAttribute("data-rebalance-total-minor", "2667600");
  await expect(ready).toHaveAttribute("data-rebalance-total-after-minor", "3667600");
  await expect(ready).toHaveAttribute("data-rebalance-contribution-minor", "1000000");
  await expect(ready).toHaveAttribute("data-rebalance-lines", "2");
  await expect(ready).toHaveAttribute("data-rebalance-targets-missing", "0");
  const equity = page.locator('[data-rebalance-line="Azioni"]');
  await expect(equity).toHaveAttribute("data-rebalance-flagged", "0");
  await expect(equity).toHaveAttribute("data-rebalance-current-minor", "1682100");
  await expect(equity).toHaveAttribute("data-rebalance-target-minor", "1600560");
  await expect(equity).toHaveAttribute("data-rebalance-drift-minor", "81540");
  await expect(equity).toHaveAttribute(
    "data-rebalance-drift-points",
    "0.0305668016194331983805668016",
  );
  await expect(equity).toHaveAttribute("data-rebalance-add-minor", "518460");
  await expect(equity).toHaveAttribute("data-rebalance-weight-after", "0.60");
  await expect(equity).toHaveAttribute("data-rebalance-buy-minor", "0");
  await expect(equity).toHaveAttribute("data-rebalance-sell-minor", "81540");
  const bonds = page.locator('[data-rebalance-line="Obbligazioni"]');
  await expect(bonds).toHaveAttribute("data-rebalance-add-minor", "481540");
  await expect(bonds).toHaveAttribute("data-rebalance-buy-minor", "81540");
  await expect(bonds).toHaveAttribute("data-rebalance-sell-minor", "0");
  await expect(page.locator("[data-rebalance-flag]")).toHaveCount(0);
  await expect(page.getByText("5.184,60 €").first()).toBeVisible();
});

test("INV-10: senza posizioni la pagina dichiara i limiti", async ({ page }) => {
  await openStory(page, EMPTY_STORY);
  const ready = page.locator("[data-rebalance-ready]");
  await expect(ready).toHaveAttribute("data-rebalance-lines", "2");
  await expect(ready).toHaveAttribute("data-rebalance-empty", "1");
  await expect(ready).toHaveAttribute("data-rebalance-total-minor", "0");
  await expect(ready).toHaveAttribute("data-rebalance-total-after-minor", "1000000");
  await expect(page.locator("[data-rebalance-empty-note]")).toContainText(
    "Nessuna posizione valorizzata",
  );
  await expect(page.locator('[data-rebalance-line="Azioni"]')).toHaveAttribute(
    "data-rebalance-add-minor",
    "600000",
  );
  await expect(page.locator('[data-rebalance-line="Obbligazioni"]')).toHaveAttribute(
    "data-rebalance-add-minor",
    "400000",
  );
  await expect(page.locator('[data-rebalance-line="Azioni"]')).toHaveAttribute(
    "data-rebalance-buy-minor",
    "0",
  );
  await expect(page.locator('[data-rebalance-line="Azioni"]')).toHaveAttribute(
    "data-rebalance-sell-minor",
    "0",
  );
});
