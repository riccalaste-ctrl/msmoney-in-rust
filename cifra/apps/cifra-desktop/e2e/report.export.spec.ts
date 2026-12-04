import { expect, test } from "@playwright/test";

test("M5-01: il report trimestrale si scarica in PDF e Excel", async ({ page }) => {
  await page.goto(
    "/?mode=preview&story=schermate--rendiconti&theme=light&density=comfortable",
  );
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.getByRole("heading", { name: "Esporta report" })).toBeVisible();
  await page.getByLabel("Periodo del report").selectOption("quarter");

  const [pdf] = await Promise.all([
    page.waitForEvent("download"),
    page.getByRole("button", { name: "PDF", exact: true }).click(),
  ]);
  expect(pdf.suggestedFilename()).toMatch(/^cifra-report-.+\.pdf$/);

  const [xlsx] = await Promise.all([
    page.waitForEvent("download"),
    page.getByRole("button", { name: "Excel", exact: true }).click(),
  ]);
  expect(xlsx.suggestedFilename()).toMatch(/^cifra-report-.+\.xlsx$/);
  await expect(page.getByRole("status")).toContainText("File pronto");
});
