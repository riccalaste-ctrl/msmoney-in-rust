import { expect, test, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--scadenze-fiscali&theme=light&density=comfortable";
const FIXTURE =
  "/?mode=preview&story=schermate--scadenze-fiscali-piene&theme=dark&density=comfortable";

async function open(page: Page, story: string): Promise<void> {
  test.setTimeout(180_000);
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await page.locator('[data-tax-deadlines-ready="1"]').waitFor({ state: "visible" });
}

test("FIS-6: il calendario arriva dal motore con date, stati e fonti", async ({ page }) => {
  await open(page, STORY);
  const panel = page.locator('[data-tax-deadlines-ready="1"]');

  await expect(panel).toHaveAttribute("data-tax-deadlines-rows", "6");
  await expect(page.locator("[data-tax-deadline]")).toHaveCount(6);

  // Le date sono in ordine e la prima riga è l'acconto IMU di giugno.
  await expect(page.locator("[data-tax-deadline]").first()).toHaveAttribute(
    "data-tax-deadline",
    "imu-acconto",
  );
  await expect(page.locator("[data-tax-deadline-source]").first()).toContainText("Legge 27 dicembre 2019");

  // Una scadenza passata e una futura coesistono, con il conto dei giorni.
  await expect(page.locator("[data-tax-deadline='imu-acconto']")).toHaveAttribute(
    "data-tax-deadline-state",
    "past",
  );
  await expect(page.locator("[data-tax-deadline='imu-acconto']")).toHaveAttribute(
    "data-tax-deadline-days",
    "-177",
  );
  await expect(page.locator("[data-tax-deadlines-rule]")).toContainText("non versa nulla");
});

test("FIS-6: la storia su fixture dichiara la prossima scadenza", async ({ page }) => {
  await open(page, FIXTURE);
  await expect(page.locator('[data-tax-deadlines-ready="1"]')).toHaveAttribute(
    "data-tax-deadlines-next",
    "imu-saldo",
  );
  await expect(page.locator("[data-tax-deadlines-next-title]")).toContainText("IMU 2026, seconda rata");
  await expect(page.locator("[data-tax-deadline-when='imu-saldo']")).toContainText("tra 6 giorni");
});
