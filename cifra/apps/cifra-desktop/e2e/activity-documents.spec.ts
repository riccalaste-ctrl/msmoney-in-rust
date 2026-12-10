import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

test.describe.configure({ mode: "serial" });

const STORY = "/?mode=preview&story=schermate--documenti&theme=light&density=comfortable";
const FULL_STORY =
  "/?mode=preview&story=schermate--documenti-pieni&theme=dark&density=comfortable";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--documenti-vuoti&theme=light&density=compact";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EngineDocuments {
  as_of: string;
  base: string;
  totals: {
    issued: Money;
    paid: Money;
    outstanding: Money;
    overdue: Money;
    due_30: Money;
    beyond_30: Money;
    count_total: number;
    count_open: number;
    count_overdue: number;
    count_paid: number;
    count_due_30: number;
    count_beyond_30: number;
  };
  month: { month: string; issued: Money; issued_count: number; collected: Money; collected_count: number };
  lines: {
    id: string;
    number: string;
    customer: string;
    description: string;
    issued_on: string;
    due_on: string;
    amount: Money;
    paid_on: string | null;
    status: string;
    overdue: boolean;
    days_overdue: number;
    paid_amount: Money;
    residual: Money;
    category_id: string;
    activity: boolean;
    entry_id: string | null;
  }[];
  activity_totals: { issued: Money; outstanding: Money };
  rule: string;
  missing: string[];
  empty: boolean;
}

async function engine(
  request: APIRequestContext,
  body: Record<string, unknown>,
): Promise<EngineDocuments> {
  const response = await request.post("/api/activity/documents", { data: body });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineDocuments;
}

async function openStory(page: Page, story = STORY): Promise<void> {
  test.setTimeout(180_000);
  // La pagina usa il giorno corrente del browser come `as_of`: l'orologio
  // va congelato prima della navigazione, come nella matrice visiva.
  await page.clock.install({ time: new Date("2026-12-03T12:00:00Z") });
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  const ready = page.locator('[data-documents-ready="1"]');
  await ready.waitFor({ state: "visible" });
}

/** `as_of` letto dalla pagina: il confronto col motore usa lo stesso. */
async function asOfFromPage(page: Page): Promise<string> {
  const ready = page.locator("[data-documents-ready]");
  return (await ready.getAttribute("data-documents-as-of"))!;
}

/** La pagina e il motore, con la stessa data di riferimento. */
async function expectScreenMatchesEngine(page: Page): Promise<EngineDocuments> {
  const as_of = await asOfFromPage(page);
  const data = await engine(page.request, { as_of });
  const ready = page.locator("[data-documents-ready]");
  // L'attributo della pagina è l'ISO inviato al motore; `data.as_of` è la
  // stessa data formattata in italiano dal motore.
  await expect(ready).toHaveAttribute("data-documents-as-of", as_of);
  await expect(ready).toHaveAttribute("data-documents-empty", data.empty ? "1" : "0");
  await expect(ready).toHaveAttribute(
    "data-documents-total-issued-minor",
    String(data.totals.issued.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-documents-total-paid-minor",
    String(data.totals.paid.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-documents-total-outstanding-minor",
    String(data.totals.outstanding.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-documents-total-overdue-minor",
    String(data.totals.overdue.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-documents-total-due30-minor",
    String(data.totals.due_30.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-documents-total-beyond-minor",
    String(data.totals.beyond_30.minor),
  );
  await expect(page.locator("[data-documents-line]")).toHaveCount(data.lines.length);
  for (const line of data.lines) {
    const row = page.locator(`[data-documents-line="${line.number}"]`);
    await expect(row).toHaveAttribute("data-documents-line-minor", String(line.amount.minor));
    await expect(row).toHaveAttribute(
      "data-documents-line-paid-minor",
      String(line.paid_amount.minor),
    );
    await expect(row).toHaveAttribute(
      "data-documents-line-residual-minor",
      String(line.residual.minor),
    );
    await expect(row).toHaveAttribute(
      "data-documents-line-status",
      line.status === "paid" ? "paid" : line.status === "overdue" ? "overdue" : "open",
    );
    await expect(row).toHaveAttribute(
      "data-documents-line-days-overdue",
      String(line.days_overdue),
    );
    await expect(row).toHaveAttribute(
      "data-documents-line-activity",
      line.activity ? "1" : "0",
    );
  }
  await expect(page.locator("[data-documents-month-issued-minor]")).toHaveAttribute(
    "data-documents-month-issued-minor",
    String(data.month.issued.minor),
  );
  await expect(page.locator("[data-documents-month-collected-minor]")).toHaveAttribute(
    "data-documents-month-collected-minor",
    String(data.month.collected.minor),
  );
  await expect(page.locator("[data-documents-rule]")).toContainText("calcolati dal motore");
  return data;
}

test("ATT-2 documenti: la pagina live è quella del motore (seed, as_of 2026-12-03)", async ({
  page,
}) => {
  await openStory(page);
  const data = await expectScreenMatchesEngine(page);
  // Seed demo (today fisso 2026-11-30): 3 fatture aperte, 1.850,00 € scaduti.
  expect(data.as_of).toBe("03/12/2026");
  expect(data.totals.issued.minor).toBe(381000);
  expect(data.totals.paid.minor).toBe(0);
  expect(data.totals.outstanding.minor).toBe(381000);
  expect(data.totals.overdue.minor).toBe(185000);
  expect(data.totals.due_30.minor).toBe(196000);
  expect(data.totals.beyond_30.minor).toBe(0);
  expect(data.totals.count_total).toBe(3);
  expect(data.totals.count_open).toBe(3);
  expect(data.totals.count_overdue).toBe(1);
  expect(data.month.issued.minor).toBe(0);
  expect(data.month.collected.minor).toBe(0);
  const overdue = page.locator('[data-documents-line="2026-0014"]');
  await expect(overdue).toHaveAttribute("data-documents-line-status", "overdue");
  await expect(overdue).toHaveAttribute("data-documents-line-days-overdue", "8");
  const personal = page.locator('[data-documents-line="2026-0015"]');
  await expect(personal).toHaveAttribute("data-documents-line-activity", "0");
  expect(data.missing.join(" ")).toContain("fattura ricevuta");
  expect(data.missing.join(" ")).toContain("preventivo");
});

test("ATT-2 documenti: la storia piena dichiara i valori del golden A §15.2", async ({
  page,
}) => {
  await openStory(page, FULL_STORY);
  const ready = page.locator("[data-documents-ready]");
  await expect(ready).toHaveAttribute("data-documents-total-issued-minor", "919000");
  await expect(ready).toHaveAttribute("data-documents-total-paid-minor", "390000");
  await expect(ready).toHaveAttribute("data-documents-total-outstanding-minor", "529000");
  await expect(ready).toHaveAttribute("data-documents-total-overdue-minor", "185000");
  await expect(ready).toHaveAttribute("data-documents-total-due30-minor", "246000");
  await expect(ready).toHaveAttribute("data-documents-total-beyond-minor", "98000");
  await expect(page.locator("[data-documents-month-issued-minor]")).toHaveAttribute(
    "data-documents-month-issued-minor",
    "344000",
  );
  await expect(page.locator("[data-documents-month-collected-minor]")).toHaveAttribute(
    "data-documents-month-collected-minor",
    "240000",
  );

  const overdue = page.locator('[data-documents-line="2026-0011"]');
  await expect(overdue).toHaveAttribute("data-documents-line-minor", "185000");
  await expect(overdue).toHaveAttribute("data-documents-line-status", "overdue");
  await expect(overdue).toHaveAttribute("data-documents-line-days-overdue", "5");
  await expect(overdue).toHaveAttribute("data-documents-line-activity", "1");
  const personal = page.locator('[data-documents-line="2026-0015"]');
  await expect(personal).toHaveAttribute("data-documents-line-activity", "0");
  const paid = page.locator('[data-documents-line="2026-0009"]');
  await expect(paid).toHaveAttribute("data-documents-line-status", "paid");
  await expect(paid).toHaveAttribute("data-documents-line-paid-minor", "240000");
  await expect(paid).toHaveAttribute("data-documents-line-residual-minor", "0");
});

test("ATT-2 documenti: senza documenti la pagina dichiara lo stato vuoto", async ({
  page,
}) => {
  await openStory(page, EMPTY_STORY);
  const ready = page.locator("[data-documents-ready]");
  await expect(ready).toHaveAttribute("data-documents-empty", "1");
  await expect(ready).toHaveAttribute("data-documents-total-issued-minor", "0");
  await expect(page.locator("[data-documents-empty-note]")).toContainText(
    "Nessun documento emesso fino a questa data",
  );
});

test("ATT-2 documenti: emissione e incasso aggiornano il registro (ultimo: scrive)", async ({
  page,
}) => {
  // Le fatture non hanno cancellazione in v1: l'archivio e2e è ricreato a
  // ogni avvio del dev server, quindi questo giro resta nell'esecuzione
  // corrente e non contamina le altre. Deve restare l'ultimo test del file.
  await openStory(page);
  // La creazione valida categoria e conto contro l'archivio: il form deve
  // usare gli ID del bundle live, non quelli del demo statico iniziale.
  await page.locator('[data-bundle="live"]').waitFor({ state: "visible" });
  const before = await expectScreenMatchesEngine(page);

  await page.getByLabel("Cliente").fill("Cliente di prova");
  await page.getByLabel("Numero").fill("2026-0099");
  await page.getByLabel("Descrizione").fill("Fattura di prova e2e");
  await page.getByLabel("Importo").fill("120,00");
  await page.getByLabel("Emessa").fill("2026-12-03");
  await page.getByLabel("Scadenza").fill("2026-12-20");
  await page.getByRole("button", { name: "Emetti fattura" }).click();
  const row = page.locator('[data-documents-line="2026-0099"]');
  await row.waitFor({ state: "visible" });

  const created = await expectScreenMatchesEngine(page);
  expect(created.totals.issued.minor).toBe(before.totals.issued.minor + 12000);
  expect(created.totals.outstanding.minor).toBe(before.totals.outstanding.minor + 12000);
  expect(created.totals.due_30.minor).toBe(before.totals.due_30.minor + 12000);
  expect(created.totals.count_total).toBe(before.totals.count_total + 1);
  await expect(row).toHaveAttribute("data-documents-line-status", "open");
  await expect(row).toHaveAttribute("data-documents-line-residual-minor", "12000");

  await row.getByRole("button", { name: "Registra incasso" }).click();
  await expect(row).toHaveAttribute("data-documents-line-status", "paid");

  const paid = await expectScreenMatchesEngine(page);
  expect(paid.totals.issued.minor).toBe(before.totals.issued.minor + 12000);
  expect(paid.totals.paid.minor).toBe(before.totals.paid.minor + 12000);
  expect(paid.totals.outstanding.minor).toBe(before.totals.outstanding.minor);
  expect(paid.totals.due_30.minor).toBe(before.totals.due_30.minor);
  expect(paid.totals.count_paid).toBe(before.totals.count_paid + 1);
  await expect(row).toHaveAttribute("data-documents-line-paid-minor", "12000");
  await expect(row).toHaveAttribute("data-documents-line-residual-minor", "0");
});
