import { expect, test, type Page } from "@playwright/test";

/**
 * CNT-3: la procedura di riconciliazione mostra i numeri del motore e la
 * differenza cambia quando si spunta un movimento, tornando com'era allo
 * togliere della spunta.
 */

const ENGINE = "http://127.0.0.1:8787";

async function openPage(page: Page) {
  await page.clock.install({ time: new Date("2026-12-03T12:00:00Z") });
  const bundleReady = page.waitForResponse("**/api/bundle");
  await page.goto(
    "http://127.0.0.1:61000/?mode=preview&story=schermate--riconciliazione&theme=light&density=comfortable",
  );
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await bundleReady;
  await page.evaluate(
    () => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))),
  );
}

test("CNT-3: differenza residua coerente con il motore e spunta reversibile", async ({
  page,
  request,
}) => {
  test.setTimeout(180_000);
  await openPage(page);

  const account = page.getByRole("combobox", { name: "Conto", exact: true });
  await expect(account).toBeVisible();
  const accountName = await account.locator("option:checked").textContent();
  expect(accountName?.trim()).toBe("Conto corrente");

  // Primo passo: si prosegue con il saldo del registro (estratto conto vuoto).
  await page.getByRole("button", { name: "Continua" }).click();
  const table = page.getByRole("table", { name: "Movimenti da riconciliare" });
  await expect(table).toBeVisible({ timeout: 20_000 });

  const difference = page.locator("[data-difference]");
  const initial = await difference.getAttribute("data-difference");
  expect(initial).toBeTruthy();

  // Il valore a schermo è quello del comando del motore.
  const bundle = await (await request.get(`${ENGINE}/api/bundle`)).json();
  const period = bundle.periods.find((entry: { ledger: unknown[] }) => entry.ledger.length > 0);
  const accountId = bundle.accounts.find(
    (entry: { name: string }) => entry.name === "Conto corrente",
  ).id;
  const engineState = async () =>
    (
      await request.post(`${ENGINE}/api/reconciliation`, {
        data: {
          account_id: accountId,
          start: period.start,
          end: period.end,
          statement_minor: null,
        },
      })
    ).json();
  const before = await engineState();
  expect(initial).toBe(before.difference.text);

  // Spunta una riga ancora da riconciliare: il motore ricalcola e la pagina
  // mostra il nuovo valore. Il seme ne lascia già qualcuna spuntata.
  const tickLabel = await table
    .locator('input[type="checkbox"]:not(:checked)')
    .first()
    .getAttribute("aria-label");
  expect(tickLabel).toBeTruthy();
  // Locatore stabile: il filtro `:not(:checked)` cambierebbe riga dopo la spunta.
  const firstTick = table.getByLabel(tickLabel as string);
  // La spunta è controllata dal motore: il DOM cambia alla risposta, non al clic.
  await firstTick.click();
  await expect
    .poll(async () => difference.getAttribute("data-difference"), { timeout: 20_000 })
    .not.toBe(initial);
  await expect(firstTick).toBeChecked();
  const afterTick = await engineState();
  expect(await difference.getAttribute("data-difference")).toBe(afterTick.difference.text);

  // Togliendo la spunta si torna al valore di partenza: nessun residuo.
  await firstTick.click();
  await expect(firstTick).not.toBeChecked();
  await expect
    .poll(async () => difference.getAttribute("data-difference"), { timeout: 20_000 })
    .toBe(initial);
});
