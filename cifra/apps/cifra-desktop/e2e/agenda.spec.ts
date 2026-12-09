import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--agenda&theme=light&density=comfortable";
const EMPTY_STORY = "/?mode=preview&story=schermate--agenda-vuota&theme=light&density=comfortable";
const STALE_STORY = "/?mode=preview&story=schermate--agenda-dati-vecchi&theme=dark&density=comfortable";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EngineDue {
  id: string;
  name: string;
  date: string;
  amount: Money;
  days: number;
  kind_label: string;
  state: string;
}

interface EngineAgenda {
  as_of: string;
  horizon_days: number;
  stale_after_days: number;
  counts: {
    due: number;
    overdue: number;
    due_soon: number;
    due_later: number;
    accounts: number;
    imports: number;
    stale: number;
  };
  due: EngineDue[];
  accounts: { id: string; name: string; unreconciled: number; last: string | null }[];
  imports: { id: string; source: string; rows: number; imported_on: string }[];
  stale: { kind: string; label: string; date: string; days: number }[];
  fiscal: { available: boolean; note: string };
  missing: string[];
  rule: string;
}

function compact(text: string): string {
  return text.replace(/[\s\u00a0]/g, "");
}

async function openAgenda(page: Page, story = STORY) {
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(page.getByRole("heading", { name: "L'Agenda", exact: true })).toBeVisible();
  await page.locator('[data-agenda-ready="1"]').waitFor({ state: "visible" });
}

async function engineAgenda(page: Page): Promise<EngineAgenda> {
  const asOf = await page
    .locator('[data-agenda-ready="1"]')
    .getAttribute("data-agenda-as-of");
  expect(asOf).toBeTruthy();
  const response = await page.request.post("/api/agenda", { data: { as_of: asOf } });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineAgenda;
}

async function expectNoHorizontalScroll(page: Page) {
  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
  expect(overflow, "l'agenda non deve scorrere in orizzontale").toBeLessThanOrEqual(0);
}

test("OGG-2: l'agenda mostra esattamente quello che restituisce il motore", async ({ page }) => {
  test.setTimeout(180_000);
  await page.setViewportSize({ width: 1366, height: 768 });
  await openAgenda(page);
  const engine = await engineAgenda(page);

  const agenda = page.locator('[data-agenda-ready="1"]');
  await expect(agenda).toHaveAttribute("data-agenda-as-of", engine.as_of);
  await expect(agenda).toHaveAttribute("data-agenda-due", String(engine.due.length));
  await expect(agenda).toHaveAttribute("data-agenda-overdue", String(engine.counts.overdue));
  await expect(agenda).toHaveAttribute("data-agenda-due-soon", String(engine.counts.due_soon));
  await expect(agenda).toHaveAttribute("data-agenda-due-later", String(engine.counts.due_later));
  await expect(agenda).toHaveAttribute("data-agenda-accounts", String(engine.accounts.length));
  await expect(agenda).toHaveAttribute("data-agenda-imports", String(engine.imports.length));
  await expect(agenda).toHaveAttribute("data-agenda-stale", String(engine.stale.length));
  await expect(agenda).toHaveAttribute("data-agenda-fiscal", engine.fiscal.available ? "1" : "0");

  // Ogni scadenza del motore è in pagina con data, importo e tipo, e nell'ordine
  // del motore (le scadute restano in cima).
  const dueItems = page.locator("[data-agenda-due-item]");
  await expect(dueItems).toHaveCount(engine.due.length);
  for (const [index, item] of engine.due.entries()) {
    const row = page.locator(`[data-agenda-due-item="${item.id}"]`);
    await expect(row).toHaveCount(1);
    const text = compact(await row.innerText());
    expect(text).toContain(compact(item.name));
    expect(text).toContain(compact(item.amount.text));
    expect(text).toContain(compact(item.kind_label));
    await expect(row).toHaveAttribute("data-state", item.state);
    const date = await row.locator("span").first().innerText();
    expect(compact(date)).toContain(compact(item.date.split("-").reverse().join("/")));
    if (index > 0) {
      expect(item.date >= engine.due[index - 1]!.date).toBe(true);
    }
  }

  for (const account of engine.accounts) {
    const row = page.locator(`[data-agenda-account="${account.id}"]`);
    await expect(row).toHaveCount(1);
    const text = compact(await row.innerText());
    expect(text).toContain(compact(account.name));
    expect(text).toContain(compact(String(account.unreconciled)));
    await expect(row).toHaveAttribute("data-unreconciled", String(account.unreconciled));
  }

  for (const batch of engine.imports) {
    const row = page.locator(`[data-agenda-import-batch="${batch.id}"]`);
    await expect(row).toHaveCount(1);
    expect(compact(await row.innerText())).toContain(compact(batch.source));
  }

  for (const item of engine.stale) {
    const row = page.locator(`[data-agenda-stale-item="${item.kind}-${item.label}"]`);
    await expect(row).toHaveCount(1);
    const text = compact(await row.innerText());
    expect(text).toContain(compact(item.label));
    expect(text).toContain(compact(String(item.days)));
    await expect(row).toHaveAttribute("data-days", String(item.days));
  }

  // Le sezioni vuote sono dichiarate dal motore, non lasciate mute.
  const body = compact(await page.locator("body").innerText());
  for (const line of engine.missing) {
    expect(body).toContain(compact(line));
  }

  // Il calendario fiscale è dichiarato assente, e la regola è quella del motore.
  expect(compact(await page.locator("[data-agenda-fiscal-note]").innerText())).toContain(
    compact(engine.fiscal.note),
  );
  expect(compact(await page.locator("[data-agenda-rule]").innerText())).toContain(
    compact(engine.rule),
  );

  await expectNoHorizontalScroll(page);

  const results = await new AxeBuilder({ page }).analyze();
  const blocking = results.violations.filter(
    (violation) => violation.impact === "serious" || violation.impact === "critical",
  );
  expect(blocking, blocking.map((violation) => violation.id).join(",")).toEqual([]);
});

test("OGG-2: senza nulla da fare l'agenda lo dichiara invece di mostrare zeri", async ({ page }) => {
  test.setTimeout(120_000);
  await page.setViewportSize({ width: 1366, height: 768 });
  await openAgenda(page, EMPTY_STORY);

  await expect(page.locator('[data-agenda-idle="1"]')).toHaveCount(1);
  const box = page.locator("[data-agenda-idle-box]");
  await expect(box).toBeVisible();
  expect(compact(await box.innerText())).toContain(compact("Niente da fare adesso"));
  await expect(page.locator("[data-agenda-due-item]")).toHaveCount(0);
  await expect(page.locator('[data-agenda-due="0"]')).toHaveCount(1);
  // La sezione fiscale e la regola restano leggibili anche senza dati.
  await expect(page.locator("[data-agenda-fiscal-note]")).toBeVisible();
  expect(compact(await page.locator("[data-agenda-rule]").innerText())).toContain(
    compact("nessun valore è calcolato nell'interfaccia"),
  );
  await expectNoHorizontalScroll(page);
});

test("OGG-2: con dati vecchi e import in sospeso la pagina li elenca", async ({ page }) => {
  test.setTimeout(120_000);
  await page.setViewportSize({ width: 1366, height: 768 });
  await openAgenda(page, STALE_STORY);

  await expect(page.locator('[data-agenda-stale="2"]')).toHaveCount(1);
  await expect(page.locator('[data-agenda-imports="1"]')).toHaveCount(1);
  await expect(page.locator('[data-agenda-accounts="1"]')).toHaveCount(1);
  const text = compact(await page.locator("body").innerText());
  expect(text).toContain(compact("BTP 2037"));
  expect(text).toContain(compact("82 giorni"));
  expect(text).toContain(compact("USD/EUR"));
  expect(text).toContain(compact("movimenti-q3.ofx"));
  await expectNoHorizontalScroll(page);
});
