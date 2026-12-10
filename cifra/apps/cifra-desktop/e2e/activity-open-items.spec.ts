import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

test.describe.configure({ mode: "serial" });

const STORY = "/?mode=preview&story=schermate--incassi-pagamenti&theme=light&density=comfortable";
const FULL_STORY =
  "/?mode=preview&story=schermate--incassi-pagamenti-pieni&theme=dark&density=comfortable";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--incassi-pagamenti-vuoti&theme=light&density=compact";
const DOCUMENTS_STORY =
  "/?mode=preview&story=schermate--documenti&theme=light&density=comfortable";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EngineOpenItems {
  as_of: string;
  base: string;
  receivable: {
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
  activity_receivable: { issued: Money; outstanding: Money };
  payable: { issued: Money; outstanding: Money };
  ranking: {
    id: string;
    number: string;
    counterparty: string;
    counterparty_id: string;
    description: string;
    issued_on: string;
    due_on: string;
    amount: Money;
    paid_on: string | null;
    status: string;
    overdue: boolean;
    days_overdue: number;
    days_to_due: number;
    paid_amount: Money;
    residual: Money;
    share_outstanding: string | null;
    category_id: string;
    activity: boolean;
    entry_id: string | null;
    account_id: string | null;
  }[];
  payable_ranking: unknown[];
  schedule: {
    date: string;
    receivable: Money;
    payable: Money;
    count_receivable: number;
    count_payable: number;
    overdue: boolean;
    items: { number: string; residual: Money }[];
  }[];
  closed_month: {
    number: string;
    counterparty: string;
    paid_on: string | null;
    amount: Money;
    entry_id: string | null;
    account_id: string | null;
  }[];
  month: { month: string; issued: Money; issued_count: number; collected: Money; collected_count: number };
  count_debtors: number;
  average_outstanding: Money | null;
  rule: string;
  missing: string[];
  empty: boolean;
}

async function engine(
  request: APIRequestContext,
  body: Record<string, unknown>,
): Promise<EngineOpenItems> {
  const response = await request.post("/api/activity/open-items", { data: body });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineOpenItems;
}

async function openStory(page: Page, story = STORY): Promise<void> {
  test.setTimeout(180_000);
  // La pagina usa il giorno corrente del browser come `as_of`: l'orologio
  // va congelato prima della navigazione, come nella matrice visiva.
  await page.clock.install({ time: new Date("2026-12-03T12:00:00Z") });
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  const ready = page.locator('[data-open-items-ready="1"]');
  await ready.waitFor({ state: "visible" });
}

/** Storia live dei Documenti (ATT-2): il giro di incasso scrive lì. */
async function openDocumentsStory(page: Page): Promise<void> {
  test.setTimeout(180_000);
  await page.clock.install({ time: new Date("2026-12-03T12:00:00Z") });
  await page.goto(DOCUMENTS_STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  const ready = page.locator('[data-documents-ready="1"]');
  await ready.waitFor({ state: "visible" });
}

/** `as_of` letto dalla pagina: il confronto col motore usa lo stesso. */
async function asOfFromPage(page: Page): Promise<string> {
  const ready = page.locator("[data-open-items-ready]");
  return (await ready.getAttribute("data-open-items-as-of"))!;
}

/** La pagina e il motore, con la stessa data di riferimento. */
async function expectScreenMatchesEngine(page: Page): Promise<EngineOpenItems> {
  const as_of = await asOfFromPage(page);
  const data = await engine(page.request, { as_of });
  const ready = page.locator("[data-open-items-ready]");
  // L'attributo della pagina è l'ISO inviato al motore; `data.as_of` è la
  // stessa data formattata in italiano dal motore.
  await expect(ready).toHaveAttribute("data-open-items-as-of", as_of);
  await expect(ready).toHaveAttribute("data-open-items-empty", data.empty ? "1" : "0");
  await expect(ready).toHaveAttribute(
    "data-open-items-total-outstanding-minor",
    String(data.receivable.outstanding.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-open-items-total-overdue-minor",
    String(data.receivable.overdue.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-open-items-total-due30-minor",
    String(data.receivable.due_30.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-open-items-total-beyond-minor",
    String(data.receivable.beyond_30.minor),
  );
  await expect(ready).toHaveAttribute(
    "data-open-items-total-payable-minor",
    String(data.payable.outstanding.minor),
  );
  await expect(page.locator("[data-open-items-row]")).toHaveCount(data.ranking.length);
  for (const row of data.ranking) {
    const node = page.locator(`[data-open-items-row="${row.number}"]`);
    await expect(node).toHaveAttribute(
      "data-open-items-row-counterparty",
      row.counterparty,
    );
    await expect(node).toHaveAttribute(
      "data-open-items-row-minor",
      String(row.amount.minor),
    );
    await expect(node).toHaveAttribute(
      "data-open-items-row-paid-minor",
      String(row.paid_amount.minor),
    );
    await expect(node).toHaveAttribute(
      "data-open-items-row-residual-minor",
      String(row.residual.minor),
    );
    await expect(node).toHaveAttribute(
      "data-open-items-row-share-outstanding",
      row.share_outstanding ?? "",
    );
    await expect(node).toHaveAttribute("data-open-items-row-status", row.status);
    await expect(node).toHaveAttribute(
      "data-open-items-row-days-overdue",
      String(row.days_overdue),
    );
    await expect(node).toHaveAttribute(
      "data-open-items-row-days-to-due",
      String(row.days_to_due),
    );
    await expect(node).toHaveAttribute(
      "data-open-items-row-activity",
      row.activity ? "1" : "0",
    );
    await expect(node).toHaveAttribute(
      "data-open-items-row-entry-id",
      row.entry_id ?? "",
    );
  }
  await expect(page.locator("[data-open-items-schedule]")).toHaveCount(data.schedule.length);
  for (const day of data.schedule) {
    const node = page.locator(`[data-open-items-schedule="${day.date}"]`);
    await expect(node).toHaveAttribute(
      "data-open-items-schedule-receivable-minor",
      String(day.receivable.minor),
    );
    await expect(node).toHaveAttribute(
      "data-open-items-schedule-payable-minor",
      String(day.payable.minor),
    );
    await expect(node).toHaveAttribute(
      "data-open-items-schedule-overdue",
      day.overdue ? "1" : "0",
    );
  }
  await expect(page.locator("[data-open-items-month-issued-minor]")).toHaveAttribute(
    "data-open-items-month-issued-minor",
    String(data.month.issued.minor),
  );
  await expect(page.locator("[data-open-items-month-collected-minor]")).toHaveAttribute(
    "data-open-items-month-collected-minor",
    String(data.month.collected.minor),
  );
  await expect(page.locator("[data-open-items-rule]")).toContainText("graduatoria");
  return data;
}

test("ATT-4 incassi e pagamenti: la pagina live è quella del motore (seed, as_of 2026-12-03)", async ({
  page,
}) => {
  await openStory(page);
  const data = await expectScreenMatchesEngine(page);
  // Seed demo (today fisso 2026-11-30): 3 fatture aperte, 1.850,00 € scaduti.
  // Le cifre assolute qui sono invarianti rispetto al giro di scrittura di
  // ATT-2 (che crea e incassa una fattura nuova: l'incassato non cambia il
  // residuo né le quote del residuo).
  expect(data.as_of).toBe("03/12/2026");
  expect(data.receivable.outstanding.minor).toBe(381000);
  expect(data.receivable.overdue.minor).toBe(185000);
  expect(data.receivable.due_30.minor).toBe(196000);
  expect(data.receivable.beyond_30.minor).toBe(0);
  expect(data.receivable.count_open).toBe(3);
  expect(data.receivable.count_overdue).toBe(1);
  expect(data.count_debtors).toBe(3);
  expect(data.ranking.length).toBe(3);
  expect(data.schedule.length).toBe(3);
  const rossi = page.locator('[data-open-items-row="2026-0014"]');
  await expect(rossi).toHaveAttribute("data-open-items-row-counterparty", "Rossi Costruzioni");
  await expect(rossi).toHaveAttribute("data-open-items-row-residual-minor", "185000");
  await expect(rossi).toHaveAttribute("data-open-items-row-share-outstanding", "48.56");
  await expect(rossi).toHaveAttribute("data-open-items-row-status", "overdue");
  await expect(rossi).toHaveAttribute("data-open-items-row-days-overdue", "8");
  await expect(rossi).toHaveAttribute("data-open-items-row-days-to-due", "-8");
  const verdi = page.locator('[data-open-items-row="2026-0016"]');
  await expect(verdi).toHaveAttribute("data-open-items-row-share-outstanding", "32.55");
  const bianchi = page.locator('[data-open-items-row="2026-0015"]');
  await expect(bianchi).toHaveAttribute("data-open-items-row-share-outstanding", "18.90");
  const day = page.locator('[data-open-items-schedule="25/11/2026"]');
  await expect(day).toHaveAttribute("data-open-items-schedule-receivable-minor", "185000");
  await expect(day).toHaveAttribute("data-open-items-schedule-overdue", "1");
  expect(data.payable.outstanding.minor).toBe(0);
  expect(data.missing.join(" ")).toContain("fornitore");
  expect(data.missing.join(" ")).toContain("fattura ricevuta");
  expect(data.missing.join(" ")).toContain("non documentale");
});

test("ATT-4 incassi e pagamenti: la storia piena dichiara i valori del golden A §15.4", async ({
  page,
}) => {
  await openStory(page, FULL_STORY);
  const ready = page.locator("[data-open-items-ready]");
  await expect(ready).toHaveAttribute("data-open-items-total-outstanding-minor", "529000");
  await expect(ready).toHaveAttribute("data-open-items-total-overdue-minor", "185000");
  await expect(ready).toHaveAttribute("data-open-items-total-due30-minor", "246000");
  await expect(ready).toHaveAttribute("data-open-items-total-beyond-minor", "98000");
  await expect(ready).toHaveAttribute("data-open-items-total-payable-minor", "0");
  await expect(page.locator("[data-open-items-month-issued-minor]")).toHaveAttribute(
    "data-open-items-month-issued-minor",
    "344000",
  );
  await expect(page.locator("[data-open-items-month-collected-minor]")).toHaveAttribute(
    "data-open-items-month-collected-minor",
    "240000",
  );
  await expect(page.locator("[data-open-items-row]")).toHaveCount(5);

  // Graduatoria per residuo decrescente: Rossi, Verdi, Azzurra, Bianchi, privato.
  const rows = page.locator("[data-open-items-row]");
  await expect(rows.nth(0)).toHaveAttribute("data-open-items-row-number", "2026-0011");
  await expect(rows.nth(1)).toHaveAttribute("data-open-items-row-number", "2026-0013");
  await expect(rows.nth(2)).toHaveAttribute("data-open-items-row-number", "2026-0014");
  await expect(rows.nth(3)).toHaveAttribute("data-open-items-row-number", "2026-0012");
  await expect(rows.nth(4)).toHaveAttribute("data-open-items-row-number", "2026-0015");
  const rossi = page.locator('[data-open-items-row="2026-0011"]');
  await expect(rossi).toHaveAttribute("data-open-items-row-residual-minor", "185000");
  await expect(rossi).toHaveAttribute("data-open-items-row-share-outstanding", "34.97");
  await expect(rossi).toHaveAttribute("data-open-items-row-status", "overdue");
  await expect(rossi).toHaveAttribute("data-open-items-row-days-overdue", "5");
  await expect(rossi).toHaveAttribute("data-open-items-row-days-to-due", "-5");
  await expect(rossi).toHaveAttribute("data-open-items-row-entry-id", "");
  const privato = page.locator('[data-open-items-row="2026-0015"]');
  await expect(privato).toHaveAttribute("data-open-items-row-share-outstanding", "9.45");
  await expect(privato).toHaveAttribute("data-open-items-row-activity", "0");

  // Scadenzario: 5 date, somma = residuo; la prima è scaduta.
  await expect(page.locator("[data-open-items-schedule]")).toHaveCount(5);
  const firstDay = page.locator('[data-open-items-schedule="25/11/2026"]');
  await expect(firstDay).toHaveAttribute("data-open-items-schedule-receivable-minor", "185000");
  await expect(firstDay).toHaveAttribute("data-open-items-schedule-overdue", "1");
  await expect(page.locator('[data-open-items-schedule="15/01/2027"]')).toHaveAttribute(
    "data-open-items-schedule-receivable-minor",
    "98000",
  );

  // Partite chiuse nel mese: solo la 2026-0009 (pagata il 03/11).
  await expect(page.locator("[data-open-items-closed-row]")).toHaveCount(1);
  const closed = page.locator('[data-open-items-closed-row="2026-0009"]');
  await expect(closed).toHaveAttribute("data-open-items-closed-row-paid-on", "03/11/2026");
  await expect(closed).toHaveAttribute("data-open-items-closed-row-minor", "240000");

  // Ordinamento alternativo per scadenza: la scaduta resta prima, poi le altre per data.
  await page.locator("[data-open-items-sort]").selectOption("due");
  const sorted = page.locator("[data-open-items-row]");
  await expect(sorted.nth(0)).toHaveAttribute("data-open-items-row-number", "2026-0011");
  await expect(sorted.nth(1)).toHaveAttribute("data-open-items-row-number", "2026-0012");
  await expect(sorted.nth(4)).toHaveAttribute("data-open-items-row-number", "2026-0014");

  // Filtro «solo scadute»: resta solo Rossi.
  await page.locator("[data-open-items-sort]").selectOption("residual");
  await page.locator("[data-open-items-filter-overdue]").check();
  await expect(page.locator("[data-open-items-row]")).toHaveCount(1);
  await expect(page.locator("[data-open-items-row]")).toHaveAttribute(
    "data-open-items-row-number",
    "2026-0011",
  );

  // Scheda Da pagare: vuota con `missing` (E2).
  await page.getByRole("button", { name: "Da pagare", exact: true }).click();
  await expect(page.locator('[data-open-items-missing="payable"]')).toContainText(
    "Il lato da pagare non è ancora gestito",
  );
});

test("ATT-4 incassi e pagamenti: senza partite la pagina dichiara lo stato vuoto", async ({
  page,
}) => {
  await openStory(page, EMPTY_STORY);
  const ready = page.locator("[data-open-items-ready]");
  await expect(ready).toHaveAttribute("data-open-items-empty", "1");
  await expect(ready).toHaveAttribute("data-open-items-total-outstanding-minor", "0");
  await expect(page.locator("[data-open-items-empty-note]")).toContainText(
    "Nessuna partita aperta",
  );
});

test("ATT-4 incassi e pagamenti: l'incasso in ATT-2 aggiorna graduatoria e chiuse (ultimo: scrive)", async ({
  page,
}) => {
  // ATT-4 è sola lettura (E6): il giro scrive in ATT-2 e verifica che ATT-4
  // si aggiorni. Numero e cliente diversi da quelli del giro di ATT-2
  // (2026-0099): l'archivio e2e è condiviso e ricreato solo all'avvio del
  // dev server. Deve restare l'ultimo test del file.
  await openStory(page);
  const before = await expectScreenMatchesEngine(page);

  await openDocumentsStory(page);
  // La creazione valida categoria e conto contro l'archivio: il form deve
  // usare gli ID del bundle live, non quelli del demo statico iniziale.
  await page.locator('[data-bundle="live"]').waitFor({ state: "visible" });
  await page.getByLabel("Cliente").fill("Cliente di prova ATT-4");
  await page.getByLabel("Numero").fill("2026-0098");
  await page.getByLabel("Descrizione").fill("Fattura di prova ATT-4");
  await page.getByLabel("Importo").fill("120,00");
  await page.getByLabel("Emessa").fill("2026-12-03");
  await page.getByLabel("Scadenza").fill("2026-12-20");
  await page.getByRole("button", { name: "Emetti fattura" }).click();
  const docRow = page.locator('[data-documents-line="2026-0098"]');
  await docRow.waitFor({ state: "visible" });

  // La partita compare in ATT-4 come aperta, in scadenza 30 giorni.
  await openStory(page);
  const created = await expectScreenMatchesEngine(page);
  expect(created.receivable.issued.minor).toBe(before.receivable.issued.minor + 12000);
  expect(created.receivable.outstanding.minor).toBe(before.receivable.outstanding.minor + 12000);
  expect(created.receivable.due_30.minor).toBe(before.receivable.due_30.minor + 12000);
  expect(created.receivable.count_total).toBe(before.receivable.count_total + 1);
  expect(created.count_debtors).toBe(before.count_debtors + 1);
  const newRow = page.locator('[data-open-items-row="2026-0098"]');
  await expect(newRow).toHaveAttribute("data-open-items-row-status", "open");
  await expect(newRow).toHaveAttribute("data-open-items-row-residual-minor", "12000");

  // Incasso in ATT-2: la partita sparisce dalla graduatoria e compare fra
  // le chiuse nel mese, con il movimento collegato.
  await openDocumentsStory(page);
  await page.locator('[data-bundle="live"]').waitFor({ state: "visible" });
  await docRow.waitFor({ state: "visible" });
  await docRow.getByRole("button", { name: "Registra incasso" }).click();
  await expect(docRow).toHaveAttribute("data-documents-line-status", "paid");

  await openStory(page);
  const paid = await expectScreenMatchesEngine(page);
  expect(paid.receivable.issued.minor).toBe(before.receivable.issued.minor + 12000);
  expect(paid.receivable.paid.minor).toBe(before.receivable.paid.minor + 12000);
  expect(paid.receivable.outstanding.minor).toBe(before.receivable.outstanding.minor);
  expect(paid.receivable.due_30.minor).toBe(before.receivable.due_30.minor);
  expect(paid.receivable.count_paid).toBe(before.receivable.count_paid + 1);
  expect(paid.count_debtors).toBe(before.count_debtors);
  await expect(page.locator('[data-open-items-row="2026-0098"]')).toHaveCount(0);
  const closed = page.locator('[data-open-items-closed-row="2026-0098"]');
  await expect(closed).toHaveAttribute("data-open-items-closed-row-paid-on", "03/12/2026");
  await expect(closed).toHaveAttribute("data-open-items-closed-row-minor", "12000");
  const entryId = await closed.getAttribute("data-open-items-closed-row-entry-id");
  expect(entryId).not.toBeNull();
  expect(entryId).not.toBe("");
  expect(paid.month.issued.minor).toBe(before.month.issued.minor + 12000);
  expect(paid.month.collected.minor).toBe(before.month.collected.minor + 12000);
});
