import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

test.describe.configure({ mode: "serial" });

const STORY = "/?mode=preview&story=schermate--flussi&theme=light&density=comfortable";

interface EngineNode {
  id: string;
  label: string;
  kind: string;
  amount: { minor: number; text: string };
}

interface EngineComparison {
  id: string;
  label: string;
  current: { minor: number; text: string };
  previous: { minor: number; text: string };
  delta: { minor: number; text: string };
}

interface EngineFlows {
  sankey: { nodes: EngineNode[]; links: unknown[] };
  comparison: EngineComparison[];
  previous_start: string;
  previous_end: string;
}

interface EngineEntry {
  entry_id: string;
  description: string;
  amount: { minor: number; text: string };
}

interface EngineDrill {
  node_id: string;
  label: string;
  total: { minor: number; text: string };
  entries: EngineEntry[];
}

/** Gli spazi tipografici cambiano fra Rust e `Intl`: si confrontano i valori. */
function compact(text: string): string {
  return text.replace(/[\s\u00a0]/g, "");
}

/** Il periodo mostrato: lo dichiara la pagina, non si indovina dal bundle. */
async function currentPeriod(page: Page): Promise<{ start: string; end: string }> {
  const box = page.locator('[data-flows-ready="1"]');
  await box.waitFor({ state: "visible" });
  const start = await box.getAttribute("data-flows-start");
  const end = await box.getAttribute("data-flows-end");
  expect(start).toBeTruthy();
  expect(end).toBeTruthy();
  return { start: start!, end: end! };
}

async function engineFlows(page: Page): Promise<EngineFlows> {
  const response = await page.request.post("/api/flows", { data: await currentPeriod(page) });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineFlows;
}

async function engineDrill(page: Page, nodeId: string): Promise<EngineDrill> {
  const response = await page.request.post("/api/flows/entries", {
    data: { ...(await currentPeriod(page)), node_id: nodeId },
  });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineDrill;
}

async function openFlows(page: Page) {
  await page.goto(STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(
    page.getByRole("heading", { name: "Flussi del periodo", exact: true }),
  ).toBeVisible();
  await page.locator('[data-flows-ready="1"]').waitFor({ state: "visible" });
}

/** Confronta grafico e tabella a schermo con la risposta diretta del motore. */
async function expectScreenMatchesEngine(page: Page) {
  const engine = await engineFlows(page);
  await expect(page.locator("[data-node-id]")).toHaveCount(engine.sankey.nodes.length);
  await expect(page.locator("[data-flow-compare]")).toHaveCount(engine.comparison.length);
  for (const row of engine.comparison) {
    const line = page.locator(`[data-flow-compare="${row.id}"]`);
    await expect(line).toContainText(row.label);
    const text = compact(await line.innerText());
    expect(text).toContain(compact(row.current.text));
    expect(text).toContain(compact(row.previous.text));
    expect(text).toContain(compact(row.delta.text));
  }
  return engine;
}

test("FLU-1: Sankey, confronto e dettaglio coincidono con il motore", async ({ page }) => {
  test.setTimeout(180_000);
  await openFlows(page);
  const baseline = await expectScreenMatchesEngine(page);
  expect(baseline.sankey.nodes.length).toBeGreaterThan(3);
  expect(baseline.comparison.length).toBe(baseline.sankey.nodes.length);

  const results = await new AxeBuilder({ page }).analyze();
  const blocking = results.violations.filter(
    (violation) => violation.impact === "serious" || violation.impact === "critical",
  );
  expect(blocking, blocking.map((violation) => violation.id).join(", ")).toEqual([]);

  // Drill-down: clic su una voce di spesa, totale e movimenti dal motore.
  const node = baseline.sankey.nodes.find(
    (entry) => entry.kind === "category" && entry.amount.minor > 0,
  );
  expect(node, "una categoria di spesa nel periodo").toBeDefined();
  const drill = await engineDrill(page, node!.id);
  expect(drill.entries.length).toBeGreaterThan(0);
  expect(drill.total.minor).toBe(node!.amount.minor);

  // Il nodo è un elemento SVG: si attiva da tastiera, come per un utente.
  await page.locator(`[data-node-id="${node!.id}"]`).press("Enter");
  const panel = page.locator(`[data-flow-drill="${node!.id}"]`);
  await expect(panel).toBeVisible();
  await expect(page.locator(`[data-flow-entry]`)).toHaveCount(drill.entries.length);
  const totalText = compact(await page.locator(`[data-flow-total="${node!.id}"]`).innerText());
  expect(totalText).toBe(compact(drill.total.text));
  for (const entry of drill.entries) {
    const line = page.locator(`[data-flow-entry="${entry.entry_id}"]`);
    await expect(line).toContainText(entry.description);
    expect(compact(await line.innerText())).toContain(compact(entry.amount.text));
  }

  // Chiuso il dettaglio, la schermata torna esattamente allo stato iniziale.
  await page.getByRole("button", { name: "Chiudi i movimenti", exact: true }).click();
  await expect(page.locator("[data-flow-drill]")).toHaveCount(0);
  await expectScreenMatchesEngine(page);
});
