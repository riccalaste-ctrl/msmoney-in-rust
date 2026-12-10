import AxeBuilder from "@axe-core/playwright";
import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--sicurezza&theme=light&density=comfortable";
const FIXTURE = "/?mode=preview&story=schermate--sicurezza-in-chiaro&theme=dark&density=comfortable";

// Blocco automatico e Privacy Mode vivono nell'archivio condiviso: i test
// girano in serie e rimettono sempre i valori di partenza.
test.describe.configure({ mode: "serial" });

interface State {
  auto_lock_minutes: number;
  privacy_mode: boolean;
  password_min_length: number;
  encrypted: boolean;
  last_unlock_at: string | null;
}

async function state(request: APIRequestContext): Promise<State> {
  const response = await request.get("/api/security");
  expect(response.ok()).toBe(true);
  return (await response.json()) as State;
}

async function restore(request: APIRequestContext, original: State): Promise<void> {
  await request.post("/api/security/auto-lock", { data: { minutes: original.auto_lock_minutes } });
  await request.post("/api/security/privacy", { data: { enabled: original.privacy_mode } });
}

async function open(page: Page, url = STORY): Promise<void> {
  test.setTimeout(180_000);
  await page.goto(url);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await page.locator('[data-security-ready="1"]').waitFor({ state: "visible" });
}

test("IMP-1: la pagina mostra lo stato che riporta il motore", async ({ page }) => {
  await open(page);
  const engine = await state(page.request);
  const panel = page.locator('[data-security-ready="1"]');

  await expect(page.locator("[data-security-encrypted]")).toHaveAttribute(
    "data-security-encrypted",
    engine.encrypted ? "1" : "0",
  );
  await expect(page.locator("[data-security-autolock]")).toHaveAttribute(
    "data-security-autolock",
    String(engine.auto_lock_minutes),
  );
  await expect(page.locator("[data-security-privacy]")).toHaveAttribute(
    "data-security-privacy",
    engine.privacy_mode ? "1" : "0",
  );
  await expect(panel).toContainText(`${engine.password_min_length} caratteri`);
  // Lo sblocco è stato registrato dal motore quando la preview ha aperto l'archivio.
  expect(engine.last_unlock_at).not.toBeNull();
  await expect(page.locator("[data-security-last-unlock]")).toHaveAttribute(
    "data-security-last-unlock",
    engine.last_unlock_at ?? "",
  );
  await expect(panel).toContainText("Ultimo sblocco");
  await expect(page.locator("[data-security-last-unlock]")).toContainText("Ultimo sblocco:");
  await expect(panel).not.toContainText("Nessuno sblocco registrato");
});

test("IMP-1: il blocco automatico si salva e resta dopo il ricaricamento", async ({ page }) => {
  const original = await state(page.request);
  try {
    await open(page);
    await page.locator('[data-security-autolock-select="1"]').selectOption("15");
    await expect(page.locator("[data-security-autolock]")).toHaveAttribute(
      "data-security-autolock",
      "15",
    );
    await expect(page.locator('[data-security-notice="1"]')).toContainText(
      "Blocco automatico impostato a 15 minuti",
    );
    // Il motore ha salvato davvero: la stessa risposta serve alla shell.
    expect((await state(page.request)).auto_lock_minutes).toBe(15);

    await page.reload();
    await page.locator('[data-security-ready="1"]').waitFor({ state: "visible" });
    await expect(page.locator('[data-security-autolock-select="1"]')).toHaveValue("15");
    await expect(page.locator("[data-security-autolock]")).toHaveAttribute(
      "data-security-autolock",
      "15",
    );
  } finally {
    await restore(page.request, original);
  }
});

test("IMP-1: la Privacy Mode offusca le cifre e resta accesa", async ({ page }) => {
  const original = await state(page.request);
  try {
    await open(page);
    await page.locator('[data-security-privacy-toggle="1"]').click();
    await expect(page.locator("[data-security-privacy]")).toHaveAttribute(
      "data-security-privacy",
      "1",
    );
    expect((await state(page.request)).privacy_mode).toBe(true);

    await page.reload();
    await page.locator('[data-security-ready="1"]').waitFor({ state: "visible" });
    await expect(page.locator("[data-security-privacy]")).toHaveAttribute(
      "data-security-privacy",
      "1",
    );

    // Effetto vero: nella pagina dei conti le cifre sono offuscate.
    await page.locator('nav[aria-label="Divisioni principali"] button', { hasText: "Quotidiano" }).click();
    await page.locator("aside button", { hasText: "Conti" }).click();
    await expect(page.locator("body")).toContainText("•••••");
  } finally {
    await restore(page.request, original);
  }
});

test("IMP-1: le guardie della password vengono dal motore", async ({ page }) => {
  await open(page);
  const engine = await state(page.request);

  // Password troppo corta: la soglia è quella dichiarata dallo stato.
  await page.locator('[data-security-password-current="1"]').fill("password-sbagliata");
  await page.locator('[data-security-password-new="1"]').fill("corta");
  await page.locator('[data-security-password-confirm="1"]').fill("corta");
  await page.locator('[data-security-password-submit="1"]').click();
  await expect(page.locator('[data-security-error="1"]')).toContainText(
    `almeno ${engine.password_min_length} caratteri`,
  );

  // Le due password non coincidono.
  await page.locator('[data-security-password-new="1"]').fill("password-lunga-uno");
  await page.locator('[data-security-password-confirm="1"]').fill("password-lunga-due");
  await page.locator('[data-security-password-submit="1"]').click();
  await expect(page.locator('[data-security-error="1"]')).toContainText(
    "Le due nuove password non coincidono",
  );

  // Password attuale errata: la rifiuta il portachiavi, non la pagina.
  await page.locator('[data-security-password-confirm="1"]').fill("password-lunga-uno");
  await page.locator('[data-security-password-submit="1"]').click();
  await expect(page.locator('[data-security-error="1"]')).toBeVisible();
  // La stessa richiesta, senza pagina, ha lo stesso esito: l'archivio non è cambiato.
  const rejected = await page.request.post("/api/security/password", {
    data: { current_password: "password-sbagliata", new_password: "password-lunga-uno" },
  });
  expect(rejected.status()).toBe(409);
});

test("IMP-1: la storia di fixture mostra l'archivio in chiaro", async ({ page }) => {
  await open(page, FIXTURE);
  await expect(page.locator("[data-security-encrypted]")).toHaveAttribute(
    "data-security-encrypted",
    "0",
  );
  await expect(page.locator('[data-security-ready="1"]')).toContainText(
    "Archivio in chiaro, senza password",
  );
  await expect(page.locator('[data-security-password-submit="1"]')).toBeDisabled();
  await expect(page.locator('[data-security-recovery-submit="1"]')).toBeDisabled();
});

test("IMP-1: nessun blocco grave in chiaro e in scuro", async ({ page }) => {
  for (const theme of ["light", "dark"]) {
    test.setTimeout(120_000);
    await page.goto(`/?mode=preview&story=schermate--sicurezza&theme=${theme}&density=comfortable`);
    await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
    await page.locator('[data-security-ready="1"]').waitFor({ state: "visible" });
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
