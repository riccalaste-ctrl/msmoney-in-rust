import { expect, test, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--primo-avvio&theme=light&density=comfortable";

async function openStory(page: Page) {
  test.setTimeout(120_000);
  await page.goto(STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(page.getByRole("heading", { name: "Primo avvio", exact: true })).toBeVisible();
  await page.locator('[data-first-run-ready="1"]').waitFor({ state: "visible" });
}

const next = (page: Page) => page.getByRole("button", { name: "Continua", exact: true });

test("GLO-7: i cinque passi controllano quello che serve prima di avanzare", async ({ page }) => {
  await openStory(page);

  // Passo 1: la cartella consigliata è proposta; un percorso vuoto blocca.
  await expect(page.getByRole("textbox", { name: "Cartella dei dati" })).toHaveValue(/Cifra/);
  await page.getByRole("radio", { name: "Scrivi il percorso" }).check();
  await page.getByRole("textbox", { name: "Cartella dei dati" }).fill("");
  await next(page).click();
  await expect(page.getByRole("alert")).toContainText("Scegli la cartella dei dati.");

  await page.getByRole("radio", { name: "Cartella consigliata" }).check();
  await expect(page.getByRole("textbox", { name: "Cartella dei dati" })).toHaveValue(/Cifra/);
  await next(page).click();

  // Passo 2: password corta e password diverse sono rifiutate.
  const password = page.getByRole("textbox", { name: "Password", exact: true });
  const confirm = page.getByRole("textbox", { name: "Ripeti la password", exact: true });
  await expect(password).toBeVisible();
  await password.fill("corta");
  await confirm.fill("corta");
  await next(page).click();
  await expect(page.getByRole("alert")).toContainText("almeno 8 caratteri");

  await password.fill("password-lunga");
  await confirm.fill("password-diversa");
  await next(page).click();
  await expect(page.getByRole("alert")).toContainText("non coincidono");

  await password.fill("password-lunga");
  await confirm.fill("password-lunga");
  await next(page).click();

  // Passo 3: la chiave va confermata, altrimenti non si prosegue.
  await expect(page.getByRole("textbox", { name: "Chiave di recupero" })).toBeVisible();
  await next(page).click();
  await expect(page.getByRole("alert")).toContainText("Conferma di aver copiato");

  await page.getByRole("checkbox", { name: /Ho copiato o stampato la chiave di recupero/ }).check();
  await next(page).click();

  // Passo 4 e 5: valuta base e primo conto.
  await expect(page.getByLabel("Valuta di riferimento")).toBeVisible();
  await next(page).click();
  await expect(page.getByLabel("Nome del conto")).toBeVisible();
  await page.getByLabel("Nome del conto").fill("Conto principale");
  await expect(page.getByRole("button", { name: /Crea il conto e apri Cifra/ })).toBeEnabled();
});

test("GLO-7: il passo della chiave mostra la chiave di recupero", async ({ page }) => {
  test.setTimeout(120_000);
  await page.goto("/?mode=preview&story=schermate--primo-avvio-chiave&theme=dark&density=comfortable");
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.getByRole("textbox", { name: "Chiave di recupero" })).toHaveValue(
    "7QK2-9WZM-4H3T-R8PA-6NDC",
  );
  await expect(page.getByRole("button", { name: "Stampa" })).toBeVisible();
});
