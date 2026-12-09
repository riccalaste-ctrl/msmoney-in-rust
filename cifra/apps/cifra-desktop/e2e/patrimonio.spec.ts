import { expect, test, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--patrimonio&theme=light&density=comfortable";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--patrimonio-vuoto&theme=light&density=compact";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface Worth {
  net: Money;
  liquid: Money;
  invested: Money;
  other_assets: Money;
  assets: Money;
  liabilities: Money;
}

interface HistoryPoint extends Worth {
  date: string;
  real_net: Money | null;
}

interface Bundle {
  wealth: {
    as_of: string;
    net_worth: Worth;
    history: HistoryPoint[];
  };
}

async function openStory(page: Page, url: string, withBundle = true): Promise<Bundle | null> {
  // La storia del vuoto usa dati fissi: nessuna chiamata al motore da attendere.
  const response = withBundle
    ? page.waitForResponse((item) => item.url().includes("/api/bundle"))
    : null;
  await page.goto(url);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(page.getByRole("heading", { name: "Stato patrimoniale", exact: true })).toBeVisible();
  await page.locator('[data-wealth-ready="1"]').waitFor({ state: "visible" });
  return response ? ((await (await response).json()) as Bundle) : null;
}

function row(page: Page, name: string) {
  return page.locator(`[data-wealth-row="${name}"]`);
}

test("PAT-1: le voci dello stato patrimoniale sono quelle del motore", async ({ page }) => {
  test.setTimeout(180_000);
  const bundle = (await openStory(page, STORY))!;
  const net = bundle.wealth.net_worth;

  await expect(page.locator("[data-wealth-ready]")).toHaveAttribute(
    "data-wealth-net",
    String(net.net.minor),
  );
  for (const [name, value] of [
    ["liquid", net.liquid],
    ["invested", net.invested],
    ["other", net.other_assets],
    ["assets", net.assets],
    ["liabilities", net.liabilities],
    ["net", net.net],
  ] as const) {
    await expect(row(page, name)).toHaveAttribute("data-wealth-amount", String(value.minor));
  }
  await expect(page.locator("[data-wealth-row]")).toHaveCount(6);
});

test("PAT-1: la macchina del tempo mostra la data scelta con i valori del motore", async ({
  page,
}) => {
  test.setTimeout(180_000);
  const bundle = (await openStory(page, STORY))!;
  const first = bundle.wealth.history[0]!;
  const last = bundle.wealth.history.at(-1)!;

  await page.getByRole("slider", { name: "Data dello stato patrimoniale" }).fill("0");
  await expect(page.locator("[data-wealth-ready]")).toHaveAttribute("data-wealth-date", first.date);
  await expect(row(page, "net")).toHaveAttribute("data-wealth-amount", String(first.net.minor));

  await page.getByRole("button", { name: "Oggi" }).click();
  await expect(page.locator("[data-wealth-ready]")).toHaveAttribute("data-wealth-date", last.date);
  await expect(row(page, "net")).toHaveAttribute("data-wealth-amount", String(last.net.minor));
});

test("PAT-1: senza attività né passività la pagina dichiara il vuoto", async ({ page }) => {
  await openStory(page, EMPTY_STORY, false);
  await expect(page.locator("[data-wealth-empty]")).toContainText(
    "Nessuna attività né passività alla data scelta",
  );
  await expect(page.locator("[data-wealth-row]")).toHaveCount(0);
});
