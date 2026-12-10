import AxeBuilder from "@axe-core/playwright";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { expect, test, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--informazioni&theme=light&density=comfortable";

interface Sbom {
  app: { name: string; version: string };
  generated_at: string;
  totals: { components: number; rust: number; npm: number; declared: number; missing: number };
  licenses: { id: string; count: number }[];
  components: { name: string; version: string; license: string | null; kind: string }[];
}

const sbom = JSON.parse(
  readFileSync(join(process.cwd(), "src", "generated", "sbom.json"), "utf8"),
) as Sbom;
const manifest = JSON.parse(
  readFileSync(join(process.cwd(), "package.json"), "utf8"),
) as { version: string };

async function open(page: Page): Promise<void> {
  test.setTimeout(180_000);
  await page.goto(STORY);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await page.locator("[data-about-version]").first().waitFor({ state: "visible" });
}

test("IMP-7: la versione è quella del manifest e i totali sono quelli dell'SBOM", async ({
  page,
}) => {
  await open(page);
  await expect(page.locator("[data-about-version]").first()).toHaveText(manifest.version);
  await expect(page.locator("[data-about-components]")).toHaveAttribute(
    "data-about-components",
    String(sbom.totals.components),
  );
  await expect(page.locator("[data-about-components]")).toContainText(
    `${sbom.totals.components} componenti di terze parti, ${sbom.totals.declared} con licenza dichiarata.`,
  );
});

test("IMP-7: le licenze vengono dal file generato", async ({ page }) => {
  await open(page);
  const panel = page.locator('[data-about-licenses="1"]');
  const top = sbom.licenses[0]!;
  await expect(panel.locator("tbody tr").first()).toContainText(top.id);
  await expect(panel.locator("tbody tr").first()).toContainText(String(top.count));
  if (sbom.totals.missing > 0) {
    await expect(panel).toContainText("da verificare");
  }
});

test("IMP-7: la distinta elenca i pacchetti veri e il comando di rigenerazione", async ({
  page,
}) => {
  await open(page);
  await page.getByRole("button", { name: "SBOM", exact: true }).click();
  const inventory = page.locator('[data-about-sbom="1"]');
  await expect(inventory).toContainText(`${sbom.totals.rust} crate Rust`);
  await expect(inventory).toContainText(`${sbom.totals.npm} pacchetti npm`);
  const react = sbom.components.find((component) => component.name === "react");
  expect(react).toBeDefined();
  await expect(inventory).toContainText("react");
  await expect(inventory).toContainText(react!.version);

  await page.getByRole("button", { name: "Come si rigenera" }).click();
  await expect(page.locator('[data-about-regenerate="1"]')).toContainText("bun run sbom");
  await expect(page.locator("[data-about-generated]")).toHaveAttribute(
    "data-about-generated",
    sbom.generated_at,
  );
});

test("IMP-7: nessun blocco grave in chiaro e in scuro", async ({ page }) => {
  for (const theme of ["light", "dark"]) {
    test.setTimeout(120_000);
    await page.goto(`/?mode=preview&story=schermate--informazioni&theme=${theme}&density=comfortable`);
    await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
    await page.locator("[data-about-version]").first().waitFor({ state: "visible" });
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
