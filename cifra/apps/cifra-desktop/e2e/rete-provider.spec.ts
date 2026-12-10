import AxeBuilder from "@axe-core/playwright";
import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--rete&theme=light&density=comfortable";
const FIXTURE = "/?mode=preview&story=schermate--rete-piena&theme=dark&density=comfortable";

interface Report {
  base: string;
  consents: { purpose: string; label: string; allowed: boolean; effect: string }[];
  symbols: { symbol: string; purpose: string; state: string; blocked: boolean }[];
  calls: { date: string; symbols: string; outcome: string; origin_label: string }[];
  totals: {
    calls: number;
    ok: number;
    cached: number;
    denied: number;
    errors: number;
    symbols: number;
    available: number;
    blocked: number;
  };
  rule: string;
  policy: string;
  missing: string[];
}

async function report(request: APIRequestContext): Promise<Report> {
  const response = await request.post("/api/settings/network", {
    data: { as_of: "2026-11-30", days: 0, outcome: "all", search: "" },
  });
  expect(response.ok()).toBe(true);
  return (await response.json()) as Report;
}

async function open(page: Page, url = STORY): Promise<void> {
  test.setTimeout(180_000);
  await page.goto(url);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await page.locator('[data-network-ready="1"]').waitFor({ state: "visible" });
}

test("IMP-4: la pagina mostra gli stessi consensi e lo stesso registro del motore", async ({
  page,
}) => {
  await open(page, "/?mode=preview&story=schermate--rete&theme=light&density=comfortable");
  const panel = page.locator('[data-network-ready="1"]');
  // La finestra predefinita è di 30 giorni: la pagina legge il motore con la
  // stessa finestra e lo stesso archivio.
  const response = await page.request.post("/api/settings/network", {
    data: { as_of: new Date().toISOString().slice(0, 10), days: 30, outcome: "all", search: "" },
  });
  expect(response.ok()).toBe(true);
  const engine = (await response.json()) as Report;

  await expect(panel).toHaveAttribute("data-network-calls", String(engine.totals.calls));
  await expect(panel).toHaveAttribute("data-network-symbols", String(engine.totals.symbols));
  await expect(panel).toHaveAttribute("data-network-blocked", String(engine.totals.blocked));
  await expect(panel).toHaveAttribute("data-network-denied", String(engine.totals.denied));

  // Consensi: uno per scopo, spenti di default.
  for (const consent of engine.consents) {
    const row = page.locator(`[data-network-consent="${consent.purpose}"]`);
    await expect(row).toHaveAttribute(
      "data-network-consent-allowed",
      consent.allowed ? "1" : "0",
    );
    await expect(row).toContainText(consent.label);
  }

  // Simboli: la posizione in dollari dell'archivio dimostrativo.
  await expect(page.locator('[data-network-symbol="EURUSD=X"]')).toHaveCount(1);

  // La pagina dice che la rete è spenta e che i numeri vengono dall'archivio.
  await expect(page.locator('[data-network-banner="1"]')).toContainText("La rete è spenta");
  await expect(page.locator("[data-network-rule]")).toContainText("La rete è spenta");
  await expect(page.locator("[data-network-policy]")).toContainText("consenso vale per scopo");
});

test("IMP-4: il consenso si dà per scopo e resta salvato", async ({ page }) => {
  await open(page);
  const before = await report(page.request);
  const quotesBefore = before.consents.find((consent) => consent.purpose === "quotes");
  expect(quotesBefore?.allowed).toBe(false);

  const button = page.locator('[data-network-consent-button="quotes"]');
  await button.click();
  await expect(page.locator('[data-network-consent="quotes"]')).toHaveAttribute(
    "data-network-consent-allowed",
    "1",
  );
  const after = await report(page.request);
  const quotesAfter = after.consents.find((consent) => consent.purpose === "quotes");
  expect(quotesAfter?.allowed).toBe(true);
  // Solo quello scopo è acceso.
  expect(after.consents.filter((consent) => consent.allowed).length).toBe(1);
  expect(after.symbols.filter((symbol) => symbol.purpose === "quotes").every((s) => !s.blocked)).toBe(
    true,
  );

  // Si torna com'era: l'archivio dimostrativo resta spento.
  await button.click();
  await expect(page.locator('[data-network-consent="quotes"]')).toHaveAttribute(
    "data-network-consent-allowed",
    "0",
  );
});

test("IMP-4: la storia su fixture mostra il registro, comprese le chiamate negate", async ({
  page,
}) => {
  await open(page, FIXTURE);
  await expect(page.locator('[data-network-call-outcome="denied"]')).toContainText("Negata");
  await expect(page.locator('[data-network-call="EURUSD=X"]')).toContainText("Dimostrativa");
  await expect(page.locator('[data-network-call-outcome="error"]')).toContainText("Errore");
  await expect(page.locator('[data-network-symbol-state="richiedibile"]')).toHaveCount(2);
  await expect(page.locator('[data-network-consent="quotes"]')).toHaveAttribute(
    "data-network-consent-allowed",
    "1",
  );
  await expect(page.locator("[data-network-status]")).toContainText("Dal 18/11/2026 al 28/11/2026");
});

test("IMP-4: nessun blocco grave in chiaro e in scuro", async ({ page }) => {
  for (const theme of ["light", "dark"]) {
    test.setTimeout(120_000);
    await page.goto(`/?mode=preview&story=schermate--rete&theme=${theme}&density=comfortable`);
    await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
    await page.locator('[data-network-ready="1"]').waitFor({ state: "visible" });
    await page.evaluate(async () => {
      await document.fonts.ready;
    });
    const results = await new AxeBuilder({ page }).analyze();
    const blocking = results.violations.filter(
      (violation) => violation.impact === "serious" || violation.impact === "critical",
    );
    expect(
      blocking,
      `${theme}: ${blocking.map((violation) => `${violation.id}: ${violation.help}`).join(" | ")}`,
    ).toEqual([]);
  }
});
