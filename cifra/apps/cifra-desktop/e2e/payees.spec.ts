import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

test.describe.configure({ mode: "serial" });

const STORY = "/?mode=preview&story=schermate--beneficiari&theme=light&density=comfortable";

interface EnginePayee {
  id: string;
  name: string;
  entries: number;
  spent: { minor: number; text: string };
  received: { minor: number; text: string };
  last_on: string | null;
}

interface EngineDuplicate {
  keep_id: string;
  keep_name: string;
  merge_id: string;
  merge_name: string;
  entries: number;
}

interface EnginePayees {
  rows: EnginePayee[];
  duplicates: EngineDuplicate[];
}

/** Gli spazi tipografici cambiano fra Rust e `Intl`: si confrontano i valori. */
function compact(text: string): string {
  return text.replace(/[\s\u00a0]/g, "");
}

async function range(page: Page): Promise<{ start: string; end: string }> {
  const response = await page.request.get("/api/bundle");
  expect(response.ok()).toBe(true);
  const bundle = (await response.json()) as { periods: { start: string; end: string }[] };
  return {
    start: bundle.periods[bundle.periods.length - 1]!.start,
    end: bundle.periods[0]!.end,
  };
}

async function enginePayees(page: Page, window?: { start: string; end: string }) {
  const period = window ?? (await range(page));
  const response = await page.request.post("/api/payees", { data: period });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EnginePayees;
}

async function openPayees(page: Page) {
  await page.goto(STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(page.getByRole("heading", { name: "Beneficiari", exact: true })).toBeVisible();
  await page.locator('[data-payees-ready="1"]').waitFor({ state: "visible" });
}

/** Confronta l'anagrafica a schermo con la risposta diretta del motore. */
async function expectScreenMatchesEngine(page: Page) {
  const engine = await enginePayees(page);
  await expect(page.locator("[data-payee-id]")).toHaveCount(engine.rows.length);
  for (const row of engine.rows) {
    const line = page.locator(`[data-payee-id="${row.id}"]`);
    await expect(line).toHaveAttribute("data-entries", String(row.entries));
    await expect(line).toContainText(row.name);
    expect(compact(await line.innerText())).toContain(compact(row.spent.text));
    if (row.received.minor !== 0) {
      expect(compact(await line.innerText())).toContain(compact(row.received.text));
    }
  }
  await expect(page.locator("[data-duplicate]")).toHaveCount(engine.duplicates.length);
  for (const duplicate of engine.duplicates) {
    await expect(page.locator(`[data-duplicate="${duplicate.merge_id}"]`)).toContainText(
      duplicate.merge_name,
    );
  }
  return engine;
}

test("CNT-6: anagrafica, duplicati e unione coincidono con il motore", async ({ page }) => {
  test.setTimeout(180_000);
  await openPayees(page);
  const baseline = await expectScreenMatchesEngine(page);
  expect(baseline.rows.length).toBeGreaterThan(3);

  const results = await new AxeBuilder({ page }).analyze();
  const blocking = results.violations.filter(
    (violation) => violation.impact === "serious" || violation.impact === "critical",
  );
  expect(blocking, blocking.map((violation) => violation.id).join(", ")).toEqual([]);

  // Un secondo beneficiario per lo stesso nome, creato da un import vero.
  const bundle = (await (await page.request.get("/api/bundle")).json()) as {
    accounts: { id: string; name: string }[];
  };
  const account = bundle.accounts.find((entry) => entry.name === "Conto corrente");
  expect(account).toBeDefined();
  const commit = await page.request.post("/api/import/commit", {
    data: {
      account_id: account!.id,
      file_name: "e2e-beneficiario.csv",
      content: "Data;Importo;Descrizione;Beneficiario\n10/11/2026;-12,34;Spesa settimanale;Esselunga.\n",
      mapping: null,
      profile_name: null,
    },
  });
  expect(commit.ok()).toBe(true);
  const batch = (await commit.json()) as { batch_id: string };

  await openPayees(page);
  const withDuplicate = await expectScreenMatchesEngine(page);
  const candidate = withDuplicate.duplicates.find((item) => item.merge_name === "Esselunga.");
  expect(candidate, "il motore suggerisce il duplicato appena importato").toBeDefined();
  expect(withDuplicate.rows.length).toBe(baseline.rows.length + 1);

  // Unione dalla pagina: resta «Esselunga», sparisce «Esselunga.».
  await page
    .locator(`[data-duplicate="${candidate!.merge_id}"]`)
    .getByRole("button", { name: `Tieni «${candidate!.keep_name}» e unisci` })
    .click();
  await expect(page.getByRole("status")).toContainText("Uniti: 1 movimenti spostati");
  const merged = await expectScreenMatchesEngine(page);
  expect(merged.rows.length).toBe(baseline.rows.length);
  expect(merged.duplicates).toHaveLength(0);
  const before = baseline.rows.find((row) => row.name === "Esselunga")!;
  const after = merged.rows.find((row) => row.name === "Esselunga")!;
  expect(after.id).toBe(before.id);
  expect(after.entries).toBe(before.entries + 1);
  expect(after.spent.minor).toBe(before.spent.minor + 1_234);

  // Ritorno allo stato iniziale: si annulla l'import che il test ha creato.
  const undo = await page.request.post("/api/import/undo", {
    data: { batch_id: batch.batch_id },
  });
  expect(undo.ok()).toBe(true);
  await openPayees(page);
  const restored = await expectScreenMatchesEngine(page);
  expect(restored.rows.length).toBe(baseline.rows.length);
  expect(restored.duplicates).toHaveLength(0);
  const finalRow = restored.rows.find((row) => row.name === "Esselunga")!;
  expect(finalRow.entries).toBe(before.entries);
  expect(finalRow.spent.minor).toBe(before.spent.minor);
});
