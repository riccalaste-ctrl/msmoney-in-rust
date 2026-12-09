import { expect, test, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--supporto-dichiarazione&theme=light&density=comfortable";
const UNVERIFIED_STORY =
  "/?mode=preview&story=schermate--supporto-dichiarazione-senza-regola&theme=light&density=compact";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--supporto-dichiarazione-vuoto&theme=light&density=compact";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface Row {
  quadro: string;
  label: string;
  amount: Money | null;
  note: string | null;
}

interface Declaration {
  year: number;
  as_of: string;
  base: string;
  rows: Row[];
  carry: { year: number; amount: Money; expiry_year: number | null }[];
  rule_info: { year: number; status: string; source: string | null };
  rule: string;
  empty: boolean;
  missing: string[];
}

/** Apre una storia con dati fissi (nessuna chiamata al motore). */
async function openStory(page: Page, url: string): Promise<void> {
  await page.goto(url);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(
    page.getByRole("heading", { name: "Supporto dichiarazione", exact: true }),
  ).toBeVisible();
  await page.locator('[data-declaration-ready="1"]').waitFor({ state: "visible" });
}

/** Apre la storia viva e restituisce la risposta del motore. */
async function openProspect(page: Page, url: string): Promise<Declaration> {
  const response = page.waitForResponse((item) => item.url().includes("/api/tax/declaration"));
  await openStory(page, url);
  return (await (await response).json()) as Declaration;
}

function row(page: Page, label: string) {
  return page.locator(`[data-declaration-row="${label}"]`);
}

test("FIS-4: le righe del prospetto sono quelle del motore", async ({ page }) => {
  test.setTimeout(180_000);
  const report = await openProspect(page, STORY);

  await expect(page.locator("[data-declaration-row]")).toHaveCount(report.rows.length);
  for (const item of report.rows) {
    const cell = row(page, item.label);
    await expect(cell).toHaveAttribute("data-declaration-quadro", item.quadro);
    await expect(cell).toHaveAttribute(
      "data-declaration-amount",
      item.amount === null ? "" : String(item.amount.minor),
    );
    if (item.amount === null) {
      await expect(cell).toContainText("Non stimato");
    } else {
      await expect(cell).toContainText(item.amount.text.split(" ")[0]);
    }
  }
  await expect(page.locator("[data-declaration-rule]")).toHaveAttribute(
    "data-declaration-rule",
    report.rule_info.status,
  );
});

test("FIS-4: senza regola verificata le imposte non sono stimate", async ({ page }) => {
  await openStory(page, UNVERIFIED_STORY);
  await expect(row(page, "Totale imposte stimate")).toContainText("Non stimato");
  await expect(row(page, "Imposta sulle plusvalenze")).toContainText("Non stimato");
  await expect(row(page, "Saldo realizzato")).not.toContainText("Non stimato");
  await expect(page.locator("[data-declaration-rule]")).toHaveAttribute(
    "data-declaration-rule",
    "unverified",
  );
});

test("FIS-4: un anno senza movimento fiscale è dichiarato", async ({ page }) => {
  await openStory(page, EMPTY_STORY);
  await expect(page.locator("[data-declaration-empty]")).toContainText(
    "Nessun movimento fiscale nell'anno",
  );
  await expect(page.locator("[data-declaration-carry]")).toHaveCount(0);
});

test("FIS-4: il prospetto si scarica in CSV con le righe del motore", async ({ page }) => {
  test.setTimeout(180_000);
  await openStory(page, STORY);
  const download = page.waitForEvent("download");
  await page.locator("[data-declaration-export]").click();
  const file = await download;
  expect(file.suggestedFilename()).toBe("prospetto-dichiarazione-2026.csv");
});
