import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--debiti&theme=light&density=comfortable";
const EMPTY_STORY =
  "/?mode=preview&story=schermate--debiti-vuoto&theme=light&density=compact";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface Debt {
  id: string;
  name: string;
  outstanding: Money;
  payment: Money;
  paid_installments: number;
  months: number;
  closed: boolean;
}

interface Debts {
  as_of: string;
  debts: Debt[];
  total_outstanding: Money;
  open_count: number;
  selected: {
    loan_id: string;
    schedule: Array<{ index: number; paid: boolean }>;
    total_installments: number;
    early: { mode: string; new_months: number; interest_saved: Money } | null;
    reset: { new_payment: Money } | null;
  } | null;
}

async function engine(request: APIRequestContext, body: object): Promise<Debts> {
  const response = await request.post("/api/debts", { data: body });
  expect(response.ok()).toBe(true);
  return (await response.json()) as Debts;
}

async function openStory(page: Page): Promise<Debts> {
  test.setTimeout(180_000);
  await page.goto(STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(page.getByRole("heading", { name: "Debiti e prestiti", exact: true })).toBeVisible();
  const ready = page.locator('[data-debts-ready="1"]');
  await ready.waitFor({ state: "visible" });
  const asOf = await ready.getAttribute("data-debts-as-of");
  return engine(page.request, { as_of: asOf });
}

test("PAT-6: i debiti in pagina sono quelli del motore", async ({ page }) => {
  const data = await openStory(page);
  const ready = page.locator("[data-debts-ready]");
  await expect(ready).toHaveAttribute("data-debts-total", String(data.total_outstanding.minor));
  await expect(ready).toHaveAttribute("data-debts-open", String(data.open_count));
  await expect(page.locator("[data-debt-row]")).toHaveCount(data.debts.length);
  for (const debt of data.debts) {
    const row = page.locator(`[data-debt-row="${debt.id}"]`);
    await expect(row).toHaveAttribute("data-debt-outstanding", String(debt.outstanding.minor));
    await expect(row).toHaveAttribute("data-debt-paid", String(debt.paid_installments));
    await expect(row).toHaveAttribute("data-debt-payment", String(debt.payment.minor));
  }
  await expect(page.locator(".ed-hero")).toHaveText(data.total_outstanding.text);
});

test("PAT-6: il piano del debito scelto ha le rate del motore e segna le pagate", async ({
  page,
}) => {
  const data = await openStory(page);
  const detail = data.selected!;
  await page.getByRole("button", { name: "Piano di ammortamento" }).click();
  await expect(page.locator("[data-debt-installment]")).toHaveCount(detail.schedule.length);
  const paid = detail.schedule.filter((row) => row.paid).length;
  await expect(page.locator('[data-debt-installment-paid="1"]')).toHaveCount(paid);
  await expect(page.getByText(`${detail.total_installments} rate`).first()).toBeVisible();
});

test("PAT-6: l'estinzione anticipata è calcolata dal motore", async ({ page }) => {
  const data = await openStory(page);
  await page.getByRole("button", { name: "Estinzione e tasso" }).click();
  await page.locator("[data-debt-early-input]").fill("10.000,00");
  await page.locator("[data-debt-early-apply]").click();

  const simulated = await engine(page.request, {
    as_of: data.as_of,
    early_amount: "10.000,00",
    early_mode: "duration",
  });
  const early = simulated.selected!.early!;
  await expect(page.locator("[data-debt-early]")).toHaveAttribute("data-debt-early", early.mode);
  await expect(page.locator("[data-debt-early-months]")).toHaveAttribute(
    "data-debt-early-months",
    String(early.new_months),
  );
  await expect(page.locator("[data-debt-early-months] td")).toContainText(
    `${early.new_months} rate`,
  );
  await expect(page.locator("[data-debt-early-saved]")).toHaveAttribute(
    "data-debt-early-saved",
    String(early.interest_saved.minor),
  );

  await page.locator("[data-debt-reset-input]").fill("5");
  await page.locator("[data-debt-reset-apply]").click();
  const reset = await engine(page.request, { as_of: data.as_of, new_rate: "5" });
  await expect(page.locator("[data-debt-reset-payment]")).toHaveAttribute(
    "data-debt-reset-payment",
    String(reset.selected!.reset!.new_payment.minor),
  );
});

test("PAT-6: senza debiti la pagina dichiara il vuoto", async ({ page }) => {
  await page.goto(EMPTY_STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("[data-debts-empty]")).toContainText("Nessun debito in archivio");
  await expect(page.locator("[data-debt-row]")).toHaveCount(0);
  await expect(page.locator("[data-debts-schedule-empty]")).toHaveCount(0);
});
