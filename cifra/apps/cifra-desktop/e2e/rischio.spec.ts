import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--rischio&theme=light&density=comfortable";
const FULL_STORY = "/?mode=preview&story=schermate--rischio-piena&theme=dark&density=comfortable";
const EMPTY_STORY = "/?mode=preview&story=schermate--rischio-vuoto&theme=light&density=compact";

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EngineSlice {
  label: string;
  value: Money;
  weight: string;
}

interface EngineDimension {
  dimension: string;
  label: string;
  top: EngineSlice[];
  hhi: string;
  effective: string;
  warning: boolean;
}

interface EngineCoverage {
  kind: string;
  label: string;
  need: Money;
  coverage: Money;
  gap: Money;
  status: string;
  active_policies: number;
  premium: Money;
}

interface EnginePolicy {
  id: string;
  kind: string;
  insurer: string;
  capital: Money;
  active: boolean;
}

interface EngineRisk {
  as_of: string;
  metrics: { window_months: number; samples: number };
  concentration: EngineDimension[];
  coverage: EngineCoverage[];
  policies: EnginePolicy[];
  total_premium: Money;
  gaps: number;
  empty: boolean;
  rule: string;
}

async function engine(request: APIRequestContext): Promise<EngineRisk> {
  const response = await request.post("/api/risk", { data: { as_of: "2026-11-30" } });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineRisk;
}

async function openStory(page: Page, story = STORY): Promise<EngineRisk | null> {
  test.setTimeout(180_000);
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  const ready = page.locator('[data-risk-ready="1"]');
  await ready.waitFor({ state: "visible" });
  if (story !== STORY) return null;
  const asOf = await ready.getAttribute("data-risk-as-of");
  const response = await page.request.post("/api/risk", {
    data: { as_of: asOf!.split("/").reverse().join("-") },
  });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineRisk;
}

test("INV-6: misure, concentrazione e copertura sono quelle del motore", async ({ page }) => {
  const data = (await openStory(page))!;
  const ready = page.locator("[data-risk-ready]");
  await expect(ready).toHaveAttribute("data-risk-samples", String(data.metrics.samples));
  await expect(ready).toHaveAttribute("data-risk-gaps", String(data.gaps));
  await expect(ready).toHaveAttribute("data-risk-policies", String(data.policies.length));

  for (const dimension of data.concentration) {
    const section = page.locator(`[data-risk-dimension="${dimension.dimension}"]`);
    await expect(section).toHaveAttribute("data-risk-hhi", dimension.hhi);
    await expect(section).toHaveAttribute("data-risk-warning", dimension.warning ? "1" : "0");
    await expect(section.locator("[data-risk-slice]")).toHaveCount(dimension.top.length);
    for (const slice of dimension.top) {
      await expect(
        page.locator(`[data-risk-slice="${dimension.dimension}:${slice.label}"]`),
      ).toHaveAttribute("data-risk-weight", slice.weight);
    }
  }

  for (const need of data.coverage) {
    const row = page.locator(`[data-risk-need="${need.kind}"]`);
    await expect(row).toHaveAttribute("data-risk-status", need.status);
    await expect(row).toHaveAttribute("data-risk-need-minor", String(need.need.minor));
    await expect(row).toHaveAttribute("data-risk-coverage-minor", String(need.coverage.minor));
    await expect(row).toHaveAttribute("data-risk-gap-minor", String(need.gap.minor));
  }
});

test("INV-6: una polizza registrata copre il bisogno e la cancellazione lo riapre", async ({
  page,
}) => {
  const before = (await openStory(page))!;
  const life = before.coverage.find((need) => need.kind === "life")!;

  await page.locator("[data-risk-policy-insurer]").fill("Prova Vita");
  await page.locator("[data-risk-policy-capital]").fill("20.000,00");
  await page.locator("[data-risk-policy-premium]").fill("120,00");
  await page.locator("[data-risk-policy-starts]").fill("2026-01-01");
  await page.getByRole("button", { name: "Salva polizza" }).click();

  await expect(page.locator("[data-risk-policy]")).toHaveCount(before.policies.length + 1);
  await expect(page.getByText("Prova Vita").last()).toBeVisible();
  const created = page.locator("[data-risk-policy]").filter({ hasText: "Prova Vita" });
  await expect(created).toHaveAttribute("data-risk-policy-capital", "2000000");
  const lifeRow = page.locator('[data-risk-need="life"]');
  await expect(lifeRow).toHaveAttribute(
    "data-risk-coverage-minor",
    String(life.coverage.minor + 2_000_000),
  );

  await created.locator("[data-risk-policy-remove]").click();
  await expect(page.locator("[data-risk-policy]")).toHaveCount(before.policies.length);
  await expect(lifeRow).toHaveAttribute("data-risk-coverage-minor", String(life.coverage.minor));
});

test("INV-6: la storia completa dichiara la concentrazione oltre soglia", async ({ page }) => {
  await openStory(page, FULL_STORY);
  const ready = page.locator("[data-risk-ready]");
  await expect(ready).toHaveAttribute("data-risk-gaps", "2");
  await expect(ready).toHaveAttribute("data-risk-policies", "1");
  await expect(page.locator('[data-risk-dimension="issuer"]')).toHaveAttribute(
    "data-risk-warning",
    "1",
  );
  await expect(page.locator('[data-risk-dimension="issuer"] [data-risk-slice]')).toHaveCount(2);
  await expect(page.locator("[data-risk-concentration-warning]").first()).toBeVisible();
  await expect(page.locator("[data-risk-need]")).toHaveCount(3);
  await expect(page.locator('[data-risk-need="life"]')).toHaveAttribute(
    "data-risk-status",
    "parziale",
  );
  await expect(page.getByText("150.000,00 €").first()).toBeVisible();
});

test("INV-6: senza posizioni e senza polizze la pagina dichiara i limiti", async ({ page }) => {
  await openStory(page, EMPTY_STORY);
  const ready = page.locator("[data-risk-ready]");
  await expect(ready).toHaveAttribute("data-risk-samples", "0");
  await expect(ready).toHaveAttribute("data-risk-gaps", "3");
  await expect(page.locator("[data-risk-samples-warning]")).toBeVisible();
  await expect(page.locator("[data-risk-policies-empty]")).toContainText(
    "Nessuna polizza registrata",
  );
  await expect(page.locator("[data-risk-slice]")).toHaveCount(0);
  await expect(page.locator('[data-risk-need="disability"]')).toHaveAttribute(
    "data-risk-status",
    "scoperto",
  );
});
