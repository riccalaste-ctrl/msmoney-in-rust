import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

test.describe.configure({ mode: "serial" });

const STORY =
  "/?mode=preview&story=schermate--archivio-report&theme=light&density=comfortable";
const FULL_STORY =
  "/?mode=preview&story=schermate--archivio-report-pieno&theme=dark&density=comfortable";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--archivio-report-vuoto&theme=light&density=compact";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EngineArchiveReport {
  kind: string;
  period_label: string;
  start: string;
  end: string;
  statement: {
    period_label: string;
    start: string;
    end: string;
    statement: {
      income: { id: string; name: string; total: Money }[];
      expenses: { id: string; name: string; total: Money }[];
      total_income: Money;
      total_expenses: Money;
      net: Money;
      savings_rate: string;
    };
    comparison: {
      total_income: Money;
      total_expenses: Money;
      net: Money;
      income_delta: Money;
      expenses_delta: Money;
      net_delta: Money;
    };
  } | null;
  net_worth: {
    current: { net: Money; assets: Money; liabilities: Money };
    previous: { net: Money };
    net_delta: Money;
    net_delta_pct: string | null;
  } | null;
  declaration: { year: number; rows: { quadro: string; label: string }[] } | null;
  rule: string;
  missing: string[];
  empty: boolean;
}

async function engine(
  request: APIRequestContext,
  body: Record<string, unknown>,
): Promise<EngineArchiveReport> {
  const response = await request.post("/api/archive/report", { data: body });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineArchiveReport;
}

async function openStory(page: Page, story = STORY): Promise<void> {
  test.setTimeout(180_000);
  // La pagina usa il giorno corrente del browser come riferimento: l'orologio
  // va congelato prima della navigazione, come nella matrice visiva.
  await page.clock.install({ time: new Date("2026-12-03T12:00:00Z") });
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  const ready = page.locator('[data-archive-ready="1"]');
  await ready.waitFor({ state: "visible" });
}

async function expectScreenMatchesEngine(
  page: Page,
  body: Record<string, unknown>,
): Promise<EngineArchiveReport> {
  const data = await engine(page.request, body);
  const ready = page.locator("[data-archive-ready]");
  await expect(ready).toHaveAttribute("data-archive-kind", String(body.kind));
  await expect(ready).toHaveAttribute("data-archive-empty", data.empty ? "1" : "0");
  if (data.statement) {
    await expect(ready).toHaveAttribute(
      "data-archive-income-minor",
      String(data.statement.statement.total_income.minor),
    );
    await expect(ready).toHaveAttribute(
      "data-archive-expenses-minor",
      String(data.statement.statement.total_expenses.minor),
    );
    await expect(ready).toHaveAttribute(
      "data-archive-net-minor",
      String(data.statement.statement.net.minor),
    );
  }
  if (data.net_worth) {
    await expect(ready).toHaveAttribute(
      "data-archive-net-worth-minor",
      String(data.net_worth.current.net.minor),
    );
  }
  return data;
}

test("ARC-1 report: la pagina live è quella del motore (trimestrale Q4 2026, seed)", async ({
  page,
}) => {
  await openStory(page);
  const data = await expectScreenMatchesEngine(page, {
    kind: "trimestrale",
    period: "2026-Q4",
  });
  // Seed demo (today fisso 2026-11-30): novembre 2026 è l'ancora G8 —
  // entrate 2.665,00 €, uscite 2.514,32 €, saldo 150,68 €. Il trimestre
  // somma ottobre + novembre + dicembre (dicembre vuoto nel seed).
  expect(data.statement?.statement.total_income.minor).toBeGreaterThan(266500);
  expect(data.statement?.statement.total_expenses.minor).toBeGreaterThan(251432);
  expect(data.empty).toBe(false);
  expect(data.statement?.statement.net.minor).toBe(
    (data.statement?.statement.total_income.minor ?? 0) -
      (data.statement?.statement.total_expenses.minor ?? 0),
  );
  // Il confronto è con Q3 2026: stesso delta del golden G1 in forma, non
  // in valore (il seed non è il golden sintetico).
  expect(data.statement?.comparison).toBeDefined();
});

test("ARC-1 report: annuale, patrimoniale e commercialista dal motore", async ({
  page,
}) => {
  await openStory(page);
  const kindSelect = page.locator("[data-archive-kind-select]");
  await kindSelect.selectOption("annuale");
  const yearly = await expectScreenMatchesEngine(page, {
    kind: "annuale",
    period: "2026",
  });
  // Ancora G8: 12 mesi 31.500,00 / 26.077,43 / 5.422,57 nel seed. Attenzione:
  // «12 mesi» è dicembre 2025–novembre 2026, non l'anno 2026: dicembre 2025
  // ha 2.117,18 € di uscite e dicembre 2026 è vuoto, quindi l'annuale 2026
  // ha uscite 2.396.025 (non 2.607.743). I giri di scrittura di ATT-2 e ATT-4
  // (dipendenze del progetto) aggiungono entrate nel 2026: l'ancora delle
  // entrate vale come pavimento, non come valore assoluto; le uscite non
  // cambiano (l'incasso è un giroconto, non una spesa).
  expect(yearly.statement?.statement.total_income.minor).toBeGreaterThanOrEqual(3150000);
  expect(yearly.statement?.statement.total_expenses.minor).toBe(2396025);
  expect(yearly.statement?.statement.net.minor).toBe(
    (yearly.statement?.statement.total_income.minor ?? 0) -
      (yearly.statement?.statement.total_expenses.minor ?? 0),
  );

  await kindSelect.selectOption("patrimoniale");
  const worth = await expectScreenMatchesEngine(page, {
    kind: "patrimoniale",
    period: "2026",
    as_of: "31/12/2026",
  });
  expect(worth.net_worth).not.toBeNull();
  // Ancora G8 come pavimento: i giri di scrittura aggiungono crediti, quindi
  // il netto live è sopra il valore del seed (18.411.541).
  expect(worth.net_worth?.current.net.minor).toBeGreaterThanOrEqual(18411541);
  expect(worth.net_worth?.current.net.minor).toBe(
    (worth.net_worth?.current.assets.minor ?? 0) -
      (worth.net_worth?.current.liabilities.minor ?? 0),
  );
  expect(worth.statement).toBeNull();

  await kindSelect.selectOption("commercialista");
  const declaration = await expectScreenMatchesEngine(page, {
    kind: "commercialista",
    period: "2026",
  });
  expect(declaration.declaration).not.toBeNull();
  expect(declaration.declaration?.year).toBe(2026);
  expect(declaration.missing.join(" ")).toContain("non verificata");
});

test("ARC-1 report: la storia piena dichiara i valori del golden §22", async ({
  page,
}) => {
  await openStory(page, FULL_STORY);
  const ready = page.locator("[data-archive-ready]");
  await expect(ready).toHaveAttribute("data-archive-income-minor", "290000");
  await expect(ready).toHaveAttribute("data-archive-expenses-minor", "123456");
  await expect(ready).toHaveAttribute("data-archive-net-minor", "166544");
  await expect(ready).toHaveAttribute("data-archive-net-worth-minor", "18345025");
  await expect(ready).toHaveAttribute("data-archive-empty", "0");
  await expect(page.getByText("2.900,00 €").first()).toBeVisible();
  await expect(page.getByText("1.665,44 €").first()).toBeVisible();
  await expect(page.getByText("183.450,25 €").first()).toBeVisible();
  await expect(page.getByText("27,20 €").first()).toBeVisible();
});

test("ARC-1 report: senza movimenti la pagina dichiara lo stato vuoto", async ({
  page,
}) => {
  await openStory(page, EMPTY_STORY);
  const ready = page.locator("[data-archive-ready]");
  await expect(ready).toHaveAttribute("data-archive-empty", "1");
  await expect(ready).toHaveAttribute("data-archive-income-minor", "0");
  await expect(page.getByText("Nessun movimento nel periodo scelto.")).toBeVisible();
});

test("ARC-1 report: intervallo invertito rifiutato, periodo vuoto dal motore", async ({
  page,
}) => {
  await openStory(page);
  const kindSelect = page.locator("[data-archive-kind-select]");
  await kindSelect.selectOption("personalizzato");
  await page.getByLabel("Dal", { exact: true }).fill("2026-12-15");
  await page.getByLabel("Al", { exact: true }).fill("2026-11-15");
  await page.getByRole("button", { name: "Aggiorna", exact: true }).click();
  // L'errore arriva come frase di catalogo del codice stabile (il testo
  // grezzo del server non raggiunge il DOM, come in ATT-3/ATT-4).
  await expect(page.getByRole("alert").first()).toContainText("Report non disponibile");

  // Periodo senza movimenti: vuoto, senza errore.
  const empty = await engine(page.request, {
    kind: "personalizzato",
    period: "2020-01-01..2020-01-31",
  });
  expect(empty.empty).toBe(true);
  expect(empty.statement?.statement.total_income.minor).toBe(0);
});

test("ARC-1 report: il report si scarica in PDF e Excel (ultimo: scrive il file)", async ({
  page,
}) => {
  await openStory(page);
  const [pdf] = await Promise.all([
    page.waitForEvent("download"),
    page.getByRole("button", { name: "PDF", exact: true }).click(),
  ]);
  // E8: trimestrale/annuale sono flussi, quindi il nome resta
  // `cifra-report-<inizio>-<fine>.*` (Q4 2026 = 01/10–31/12/2026).
  expect(pdf.suggestedFilename()).toMatch(/^cifra-report-2026-10-01-2026-12-31\.pdf$/);
  const [xlsx] = await Promise.all([
    page.waitForEvent("download"),
    page.getByRole("button", { name: "Excel", exact: true }).click(),
  ]);
  expect(xlsx.suggestedFilename()).toMatch(/^cifra-report-2026-10-01-2026-12-31\.xlsx$/);
  await expect(page.getByRole("status")).toContainText("File pronto");
});

test("ARC-1 report: movimento aggiunto e cancellato, risposta identica (ultimo: scrive)", async ({
  page,
}) => {
  await openStory(page);
  const before = await expectScreenMatchesEngine(page, {
    kind: "trimestrale",
    period: "2026-Q4",
  });
  const beforeIncome = before.statement?.statement.total_income.minor ?? 0;

  const bundleResponse = await page.request.get("/api/bundle");
  expect(bundleResponse.ok()).toBe(true);
  const bundle = (await bundleResponse.json()) as {
    periods: {
      ledger: { id: string; memo: string }[];
    }[];
    accounts: { id: string; kind: string }[];
    categories: { id: string; kind: string }[];
  };
  // Conti e categorie sono in cima al bundle, non nei periodi.
  const account = bundle.accounts[0];
  const category = bundle.categories.find((item) => item.kind === "income");
  expect(account).toBeDefined();
  expect(category).toBeDefined();

  const addedResponse = await page.request.post("/api/transactions/add", {
    data: {
      date: "20/11/2026",
      amount_minor: 10000,
      account_id: account!.id,
      category_id: category!.id,
      memo: "Prova ARC-1",
      payee: "Prova ARC-1",
      splits: [],
    },
  });
  expect(addedResponse.ok()).toBe(true);
  const addedBundle = (await addedResponse.json()) as {
    periods: { ledger: { id: string; memo: string }[] }[];
  };
  const added = addedBundle.periods
    .flatMap((period) => period.ledger)
    .find((row) => row.memo === "Prova ARC-1");
  expect(added).toBeDefined();

  await page.getByRole("button", { name: "Aggiorna", exact: true }).click();
  const created = await expectScreenMatchesEngine(page, {
    kind: "trimestrale",
    period: "2026-Q4",
  });
  expect(created.statement?.statement.total_income.minor).toBe(beforeIncome + 10000);

  const deletedResponse = await page.request.post("/api/transactions/delete", {
    data: { id: added!.id },
  });
  expect(deletedResponse.ok()).toBe(true);

  await page.getByRole("button", { name: "Aggiorna", exact: true }).click();
  const restored = await expectScreenMatchesEngine(page, {
    kind: "trimestrale",
    period: "2026-Q4",
  });
  expect(restored.statement?.statement.total_income.minor).toBe(beforeIncome);
});
