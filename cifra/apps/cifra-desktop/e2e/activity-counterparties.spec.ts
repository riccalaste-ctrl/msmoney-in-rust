import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

test.describe.configure({ mode: "serial" });

const STORY = "/?mode=preview&story=schermate--controparti&theme=light&density=comfortable";
const FULL_STORY =
  "/?mode=preview&story=schermate--clienti-fornitori-pieni&theme=dark&density=comfortable";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--clienti-fornitori-vuoti&theme=light&density=compact";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EngineCounterparties {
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
  activity_totals: { issued: Money; outstanding: Money };
  suppliers: { issued: Money; outstanding: Money };
  month: { month: string; issued: Money; issued_count: number; collected: Money; collected_count: number };
  rows: {
    id: string;
    kind: string;
    name: string;
    count: number;
    count_paid: number;
    count_open: number;
    count_overdue: number;
    issued: Money;
    paid: Money;
    outstanding: Money;
    overdue: Money;
    due_30: Money;
    beyond_30: Money;
    share_outstanding: string | null;
    last_issued: string | null;
    max_days_overdue: number;
    activity: boolean;
    history: {
      number: string;
      status: string;
      days_overdue: number;
      paid_amount: Money;
      residual: Money;
      activity: boolean;
    }[];
  }[];
  rule: string;
  missing: string[];
  empty: boolean;
  count_customers: number;
  count_with_documents: number;
  count_with_open: number;
  count_overdue: number;
}

async function engine(
  request: APIRequestContext,
  body: Record<string, unknown>,
): Promise<EngineCounterparties> {
  const response = await request.post("/api/activity/counterparties", { data: body });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineCounterparties;
}

async function openStory(page: Page, story = STORY): Promise<void> {
  test.setTimeout(180_000);
  // La pagina usa il giorno corrente del browser come `as_of`: l'orologio
  // va congelato prima della navigazione, come nella matrice visiva.
  await page.clock.install({ time: new Date("2026-12-03T12:00:00Z") });
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  const ready = page.locator('[data-counterparties-ready="1"]');
  await ready.waitFor({ state: "visible" });
}

/** `as_of` letto dalla pagina: il confronto col motore usa lo stesso. */
async function asOfFromPage(page: Page): Promise<string> {
  const ready = page.locator("[data-counterparties-ready]");
  return (await ready.getAttribute("data-counterparties-as-of"))!;
}

/** La pagina e il motore, con la stessa data di riferimento. */
async function expectScreenMatchesEngine(page: Page): Promise<EngineCounterparties> {
  const as_of = await asOfFromPage(page);
  const data = await engine(page.request, { as_of });
  const ready = page.locator("[data-counterparties-ready]");
  // L'attributo della pagina è l'ISO inviato al motore; `data.as_of` è la
  // stessa data formattata in italiano dal motore.
  await expect(ready).toHaveAttribute("data-counterparties-as-of", as_of);
  await expect(ready).toHaveAttribute("data-counterparties-empty", data.empty ? "1" : "0");
  await expect(ready).toHaveAttribute(
    "data-counterparties-total-issued-minor",
    String(data.totals.issued.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-counterparties-total-paid-minor",
    String(data.totals.paid.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-counterparties-total-outstanding-minor",
    String(data.totals.outstanding.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-counterparties-total-overdue-minor",
    String(data.totals.overdue.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-counterparties-total-due30-minor",
    String(data.totals.due_30.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-counterparties-total-beyond-minor",
    String(data.totals.beyond_30.minor),
  );
  await expect(page.locator("[data-counterparties-row]")).toHaveCount(data.rows.length);
  for (const row of data.rows) {
    const node = page.locator(`[data-counterparties-row="${row.name}"]`);
    await expect(node).toHaveAttribute(
      "data-counterparties-row-issued-minor",
      String(row.issued.minor),
    );
    await expect(node).toHaveAttribute(
      "data-counterparties-row-outstanding-minor",
      String(row.outstanding.minor),
    );
    await expect(node).toHaveAttribute(
      "data-counterparties-row-overdue-minor",
      String(row.overdue.minor),
    );
    await expect(node).toHaveAttribute(
      "data-counterparties-row-due30-minor",
      String(row.due_30.minor),
    );
    await expect(node).toHaveAttribute(
      "data-counterparties-row-share",
      row.share_outstanding ?? "",
    );
    await expect(node).toHaveAttribute(
      "data-counterparties-row-count",
      String(row.count),
    );
    await expect(node).toHaveAttribute(
      "data-counterparties-row-activity",
      row.activity ? "1" : "0",
    );
  }
  await expect(page.locator("[data-counterparties-month-issued-minor]")).toHaveAttribute(
    "data-counterparties-month-issued-minor",
    String(data.month.issued.minor),
  );
  await expect(page.locator("[data-counterparties-month-collected-minor]")).toHaveAttribute(
    "data-counterparties-month-collected-minor",
    String(data.month.collected.minor),
  );
  await expect(page.locator("[data-counterparties-rule]")).toContainText("calcolati dal motore");
  return data;
}

test("ATT-3 controparti: la pagina live è quella del motore (seed, as_of 2026-12-03)", async ({
  page,
}) => {
  await openStory(page);
  const data = await expectScreenMatchesEngine(page);
  // Seed demo (today fisso 2026-11-30): 3 fatture aperte, 1.850,00 € scaduti;
  // 4 clienti in anagrafica (3 con documenti + Studio Neri senza documenti).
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
  expect(data.count_customers).toBe(4);
  expect(data.count_with_documents).toBe(3);
  expect(data.count_with_open).toBe(3);
  expect(data.count_overdue).toBe(1);
  expect(data.month.issued.minor).toBe(0);
  expect(data.month.collected.minor).toBe(0);
  const rossi = page.locator('[data-counterparties-row="Rossi Costruzioni"]');
  await expect(rossi).toHaveAttribute("data-counterparties-row-issued-minor", "185000");
  await expect(rossi).toHaveAttribute("data-counterparties-row-overdue-minor", "185000");
  await expect(rossi).toHaveAttribute("data-counterparties-row-share", "48.56");
  await expect(rossi).toHaveAttribute("data-counterparties-row-last-issued", "21/10/2026");
  await expect(rossi).toHaveAttribute("data-counterparties-row-max-overdue", "8");
  const neri = page.locator('[data-counterparties-row="Studio Neri"]');
  await expect(neri).toHaveAttribute("data-counterparties-row-issued-minor", "0");
  await expect(neri).toHaveAttribute("data-counterparties-row-share", "0.00");
  await expect(neri).toHaveAttribute("data-counterparties-row-count", "0");
  expect(data.suppliers.issued.minor).toBe(0);
  expect(data.missing.join(" ")).toContain("fornitore");
  expect(data.missing.join(" ")).toContain("fattura ricevuta");
});

test("ATT-3 controparti: la storia piena dichiara i valori del golden A §15.3", async ({
  page,
}) => {
  await openStory(page, FULL_STORY);
  const ready = page.locator("[data-counterparties-ready]");
  await expect(ready).toHaveAttribute("data-counterparties-total-issued-minor", "919000");
  await expect(ready).toHaveAttribute("data-counterparties-total-paid-minor", "390000");
  await expect(ready).toHaveAttribute("data-counterparties-total-outstanding-minor", "529000");
  await expect(ready).toHaveAttribute("data-counterparties-total-overdue-minor", "185000");
  await expect(ready).toHaveAttribute("data-counterparties-total-due30-minor", "246000");
  await expect(ready).toHaveAttribute("data-counterparties-total-beyond-minor", "98000");
  await expect(page.locator("[data-counterparties-month-issued-minor]")).toHaveAttribute(
    "data-counterparties-month-issued-minor",
    "344000",
  );
  await expect(page.locator("[data-counterparties-month-collected-minor]")).toHaveAttribute(
    "data-counterparties-month-collected-minor",
    "240000",
  );
  await expect(page.locator("[data-counterparties-row]")).toHaveCount(6);

  const rossi = page.locator('[data-counterparties-row="Rossi Costruzioni"]');
  await expect(rossi).toHaveAttribute("data-counterparties-row-issued-minor", "575000");
  await expect(rossi).toHaveAttribute("data-counterparties-row-paid-minor", "390000");
  await expect(rossi).toHaveAttribute("data-counterparties-row-outstanding-minor", "185000");
  await expect(rossi).toHaveAttribute("data-counterparties-row-overdue-minor", "185000");
  await expect(rossi).toHaveAttribute("data-counterparties-row-share", "34.97");
  await expect(rossi).toHaveAttribute("data-counterparties-row-last-issued", "20/10/2026");
  await expect(rossi).toHaveAttribute("data-counterparties-row-max-overdue", "5");
  await expect(rossi).toHaveAttribute("data-counterparties-row-activity", "1");
  const privato = page.locator('[data-counterparties-row="Vendita usato"]');
  await expect(privato).toHaveAttribute("data-counterparties-row-share", "9.45");
  await expect(privato).toHaveAttribute("data-counterparties-row-activity", "0");
  const neri = page.locator('[data-counterparties-row="Studio Neri"]');
  await expect(neri).toHaveAttribute("data-counterparties-row-share", "0.00");

  // Storico della riga Rossi: scaduta 2026-0011 prima, poi le pagate.
  await rossi.locator("button[data-counterparties-row-toggle]").click();
  await expect(rossi).toHaveAttribute("data-counterparties-row-expanded", "1");
  const scaduta = page.locator('[data-counterparties-history-line="2026-0011"]');
  await expect(scaduta).toHaveAttribute(
    "data-counterparties-history-line-residual-minor",
    "185000",
  );
  await expect(scaduta).toHaveAttribute("data-counterparties-history-line-status", "overdue");
  await expect(page.locator('[data-counterparties-history-line="2026-0008"]')).toHaveCount(1);
  await expect(page.locator('[data-counterparties-history-line="2026-0009"]')).toHaveCount(1);

  // Scheda Fornitori: vuota con `missing` (E2/E3).
  await page.getByRole("button", { name: "Fornitori", exact: true }).click();
  await expect(page.locator('[data-counterparties-missing="suppliers"]')).toContainText(
    "I fornitori non sono ancora gestiti",
  );
});

test("ATT-3 controparti: senza controparti la pagina dichiara lo stato vuoto", async ({
  page,
}) => {
  await openStory(page, EMPTY_STORY);
  const ready = page.locator("[data-counterparties-ready]");
  await expect(ready).toHaveAttribute("data-counterparties-empty", "1");
  await expect(ready).toHaveAttribute("data-counterparties-total-issued-minor", "0");
  await expect(page.locator("[data-counterparties-empty-note]")).toContainText(
    "Nessuna controparte in anagrafica",
  );
});

test("ATT-3 controparti: la creazione di un cliente aggiorna il registro (ultimo: scrive)", async ({
  page,
}) => {
  // I clienti non hanno cancellazione in v1: l'archivio e2e è ricreato a
  // ogni avvio del dev server, quindi questo giro resta nell'esecuzione
  // corrente e non contamina le altre. Deve restare l'ultimo test del file.
  await openStory(page);
  await page.locator('[data-bundle="live"]').waitFor({ state: "visible" });
  const before = await expectScreenMatchesEngine(page);

  await page.locator("[data-counterparties-new-name]").fill("Cliente di prova e2e");
  await page.getByRole("button", { name: "Crea cliente" }).click();
  const row = page.locator('[data-counterparties-row="Cliente di prova e2e"]');
  await row.waitFor({ state: "visible" });

  const created = await expectScreenMatchesEngine(page);
  expect(created.count_customers).toBe(before.count_customers + 1);
  expect(created.totals.issued.minor).toBe(before.totals.issued.minor);
  expect(created.totals.outstanding.minor).toBe(before.totals.outstanding.minor);
  await expect(row).toHaveAttribute("data-counterparties-row-issued-minor", "0");
  await expect(row).toHaveAttribute("data-counterparties-row-share", "0.00");
  await expect(row).toHaveAttribute("data-counterparties-row-count", "0");

  // Duplicato senza distinzione tra maiuscole e minuscole: rifiutato (E6).
  // L'errore arriva come frase di catalogo del codice `conflict`
  // (`src/lib/errors.ts`): il testo grezzo del server non raggiunge il DOM.
  await page.locator("[data-counterparties-new-name]").fill("cliente di prova e2e");
  await page.getByRole("button", { name: "Crea cliente" }).click();
  await expect(page.locator("[data-counterparties-form-error]")).toContainText(
    "Operazione non consentita.",
  );
  const after = await expectScreenMatchesEngine(page);
  expect(after.count_customers).toBe(created.count_customers);
});
