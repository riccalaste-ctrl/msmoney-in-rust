import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

const STORY = "/?mode=preview&story=schermate--profilo&theme=light&density=comfortable";
const FULL_STORY = "/?mode=preview&story=schermate--profilo-pieno&theme=dark&density=comfortable";
const EMPTY_STORY = "/?mode=preview&story=schermate--profilo-vuoto&theme=light&density=compact";

/** Risposte del golden DOMAIN §21.1: q01–q12 = [3,3,3,2,2,2,2,2,2,2,2,2]. */
const GOLDEN_ANSWERS = [3, 3, 3, 2, 2, 2, 2, 2, 2, 2, 2, 2];

interface Money {
  minor: number;
  currency: string;
  text: string;
}

interface EngineDimension {
  key: string;
  label: string;
  points: number;
  max_points: number;
  score: number;
}

interface EngineCoherence {
  volatility: string | null;
  volatility_band: string;
  volatility_state: string;
  volatility_text: string;
  equity_weight: string | null;
  equity_target: string;
  equity_drift: string | null;
  allocation_state: string;
  outcome: string;
  text: string;
}

interface EngineAllocationRow {
  label: string;
  current_weight: string;
  target_weight: string;
  current_value: Money;
  target_value: Money;
  drift: string;
}

interface EngineProfile {
  as_of: string;
  questionnaire_version: number;
  dimensions: EngineDimension[];
  objective_label: string;
  objective_cap: number;
  knowledge_level: number;
  profile_level: number;
  profile_label: string;
  volatility_band: string;
  coherence: EngineCoherence;
  client_score_raw: string;
  target_allocation: EngineAllocationRow[];
  max_theoretical_loss: Money | null;
  max_loss_ratio: string | null;
  loss_capacity: Money;
  liquidity_months: string | null;
}

interface EngineHistory {
  latest: { profile_level: number; profile_label: string; completed_on: string } | null;
  responses: { profile_level: number; profile_label: string; completed_on: string }[];
  next_review_on: string | null;
  review_due: boolean;
}

interface Facts {
  net_worth: string;
  annual_income: string;
  annual_expenses: string;
  liquidity_reserve: string;
}

async function engine(
  request: APIRequestContext,
  asOf: string,
  facts: Facts,
  answers: number[],
): Promise<EngineProfile> {
  const response = await request.post("/api/profile", {
    data: {
      as_of: asOf,
      questionnaire_version: 1,
      ...facts,
      answers: answers.map((option_index, index) => ({
        question_id: `q${String(index + 1).padStart(2, "0")}`,
        option_index,
      })),
    },
  });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineProfile;
}

async function engineHistory(request: APIRequestContext, asOf: string): Promise<EngineHistory> {
  const response = await request.post("/api/profile/history", { data: { as_of: asOf } });
  expect(response.ok()).toBe(true);
  return (await response.json()) as EngineHistory;
}

async function openStory(page: Page, story = STORY): Promise<{ asOf: string; facts: Facts }> {
  test.setTimeout(180_000);
  await page.goto(story);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  if (story !== STORY) {
    // Le storie statiche mostrano un profilo già calcolato: niente form dei
    // fatti e niente `data-profile-ready`/`data-profile-calculated`, che
    // vivono nella procedura live. L'ancoraggio è il livello del profilo.
    await page.locator("[data-profile-level]").waitFor({ state: "visible" });
    return {
      asOf: "",
      facts: { net_worth: "", annual_income: "", annual_expenses: "", liquidity_reserve: "" },
    };
  }
  const ready = page.locator('[data-profile-ready="1"]');
  await ready.waitFor({ state: "visible" });
  const asOf = (await ready.getAttribute("data-profile-as-of"))!.split("/").reverse().join("-");
  const facts: Facts = {
    net_worth: await page.locator('[data-profile-fact="net_worth"]').inputValue(),
    annual_income: await page.locator('[data-profile-fact="annual_income"]').inputValue(),
    annual_expenses: await page.locator('[data-profile-fact="annual_expenses"]').inputValue(),
    liquidity_reserve: await page.locator('[data-profile-fact="liquidity_reserve"]').inputValue(),
  };
  return { asOf, facts };
}

async function answerAll(page: Page, answers: number[]): Promise<void> {
  // Passo 0: fatti finanziari già precompilati dall'archivio.
  await page.getByRole("button", { name: "Continua" }).click();
  // Un passo per dimensione, nell'ordine del questionario: Capacità q01–q04,
  // Propensione q05–q08, Conoscenza q09–q11, Obiettivo q12 (una sola domanda).
  const ranges: [number, number][] = [
    [0, 4],
    [4, 8],
    [8, 11],
    [11, 12],
  ];
  for (let group = 0; group < ranges.length; group++) {
    const [start, end] = ranges[group]!;
    for (let index = start; index < end; index++) {
      const questionId = `q${String(index + 1).padStart(2, "0")}`;
      await page.locator(`[data-profile-option="${questionId}:${answers[index]!}"]`).check();
    }
    if (group < ranges.length - 1) {
      await page.getByRole("button", { name: "Continua" }).click();
    }
  }
}

async function calculate(page: Page): Promise<void> {
  await page.locator("[data-profile-calculate]").click();
  await page.locator('[data-profile-calculated="1"]').waitFor({ state: "visible" });
}

test("INV-11: questionario, livello e coerenza sono quelli del motore", async ({ page }) => {
  const { asOf, facts } = await openStory(page);
  await answerAll(page, GOLDEN_ANSWERS);
  await calculate(page);
  const data = await engine(page.request, asOf, facts, GOLDEN_ANSWERS);

  // Livello e coerenza vivono sul contenitore del risultato (`data-profile-level`),
  // non sul div esterno che porta solo `data-profile-calculated`.
  const result = page.locator("[data-profile-level]");
  await expect(result).toHaveAttribute("data-profile-level", String(data.profile_level));
  await expect(result).toHaveAttribute("data-profile-label", data.profile_label);
  await expect(result).toHaveAttribute("data-profile-band", data.volatility_band);
  await expect(result).toHaveAttribute(
    "data-profile-volatility-state",
    data.coherence.volatility_state,
  );
  await expect(result).toHaveAttribute(
    "data-profile-volatility",
    data.coherence.volatility ?? "",
  );
  await expect(result).toHaveAttribute(
    "data-profile-allocation-state",
    data.coherence.allocation_state,
  );
  await expect(result).toHaveAttribute(
    "data-profile-equity-weight",
    data.coherence.equity_weight ?? "",
  );
  await expect(result).toHaveAttribute("data-profile-equity-target", data.coherence.equity_target);
  await expect(result).toHaveAttribute(
    "data-profile-equity-drift",
    data.coherence.equity_drift ?? "",
  );
  await expect(result).toHaveAttribute("data-profile-outcome", data.coherence.outcome);
  await expect(page.locator("[data-profile-volatility-text]")).toContainText(
    data.coherence.volatility_text,
  );
  await expect(page.locator("[data-profile-coherence-text]")).toContainText(data.coherence.text);

  for (const dimension of data.dimensions) {
    const row = page.locator(`[data-profile-dimension="${dimension.key}"]`);
    await expect(row).toHaveAttribute("data-profile-dimension-score", String(dimension.score));
    await expect(row).toHaveAttribute("data-profile-dimension-points", String(dimension.points));
    await expect(row).toHaveAttribute(
      "data-profile-dimension-max",
      String(dimension.max_points),
    );
  }
  await expect(page.locator("[data-profile-objective]")).toHaveAttribute(
    "data-profile-objective",
    data.objective_label,
  );
  await expect(page.locator("[data-profile-knowledge-level]")).toHaveAttribute(
    "data-profile-knowledge-level",
    String(data.knowledge_level),
  );
  await expect(page.locator("[data-profile-client-score]")).toHaveAttribute(
    "data-profile-client-score",
    data.client_score_raw,
  );

  for (const row of data.target_allocation) {
    const line = page.locator(`[data-profile-allocation-row="${row.label}"]`);
    await expect(line).toHaveAttribute("data-profile-allocation-target", row.target_weight);
    await expect(line).toHaveAttribute(
      "data-profile-allocation-current-minor",
      String(row.current_value.minor),
    );
    await expect(line).toHaveAttribute(
      "data-profile-allocation-target-minor",
      String(row.target_value.minor),
    );
    await expect(line).toHaveAttribute("data-profile-allocation-drift", row.drift);
  }

  if (data.max_theoretical_loss) {
    await expect(page.locator("[data-profile-max-loss-minor]")).toHaveAttribute(
      "data-profile-max-loss-minor",
      String(data.max_theoretical_loss.minor),
    );
  }
  await expect(page.locator("[data-profile-loss-capacity-minor]")).toHaveAttribute(
    "data-profile-loss-capacity-minor",
    String(data.loss_capacity.minor),
  );
  await expect(page.locator("[data-profile-liquidity-months]")).toHaveAttribute(
    "data-profile-liquidity-months",
    data.liquidity_months ?? "",
  );
  await expect(page.locator("[data-profile-disclaimer]")).toContainText(
    "Autovalutazione, non valutazione di adeguatezza",
  );
  // Osservazione del verbale INV-11: il peso azionario compare una sola
  // volta, arrotondato; il troncato della tavola non è mostrato.
  await expect(page.locator("body")).not.toContainText("63,0 %");
});

test("INV-11: senza tutte le risposte il calcolo non parte", async ({ page }) => {
  await openStory(page);
  await page.getByRole("button", { name: "Continua" }).click();
  await page.locator('[data-profile-option="q01:3"]').check();
  await page.getByRole("button", { name: "Continua" }).click();
  await page.getByRole("button", { name: "Continua" }).click();
  await page.getByRole("button", { name: "Continua" }).click();
  await expect(page.locator("[data-profile-calculate]")).toBeDisabled();
  await expect(page.locator("[data-profile-incomplete]")).toBeVisible();
  await expect(page.locator('[data-profile-calculated="1"]')).toHaveCount(0);
});

test("INV-11: cambiare una risposta aggiorna il profilo", async ({ page }) => {
  const { asOf, facts } = await openStory(page);
  await answerAll(page, GOLDEN_ANSWERS);
  await calculate(page);
  await expect(page.locator("[data-profile-level]")).toHaveAttribute(
    "data-profile-level",
    "5",
  );

  await page.locator("[data-profile-reassess]").click();
  await expect(page.locator('[data-profile-calculated="1"]')).toHaveCount(0);
  await page.getByRole("button", { name: "Continua" }).click();
  await page.getByRole("button", { name: "Continua" }).click();
  await page.getByRole("button", { name: "Continua" }).click();
  await page.getByRole("button", { name: "Continua" }).click();
  await page.locator('[data-profile-option="q12:0"]').check();
  await calculate(page);

  const changed = [...GOLDEN_ANSWERS];
  changed[11] = 0;
  const data = await engine(page.request, asOf, facts, changed);
  expect(data.profile_level).toBe(2);
  expect(data.profile_label).toBe("Prudente");
  await expect(page.locator("[data-profile-level]")).toHaveAttribute(
    "data-profile-level",
    "2",
  );
  await expect(page.locator("[data-profile-level]")).toHaveAttribute(
    "data-profile-label",
    "Prudente",
  );
});

test("INV-11: salvataggio e storico", async ({ page }) => {
  const { asOf, facts } = await openStory(page);
  const before = await engineHistory(page.request, asOf);
  await answerAll(page, GOLDEN_ANSWERS);
  await calculate(page);
  const data = await engine(page.request, asOf, facts, GOLDEN_ANSWERS);

  await page.locator("[data-profile-save]").click();
  await page.locator("[data-profile-saved-note]").waitFor({ state: "visible" });

  const after = await engineHistory(page.request, asOf);
  expect(after.responses.length).toBe(before.responses.length + 1);
  expect(after.latest?.profile_level).toBe(data.profile_level);
  expect(after.latest?.profile_label).toBe(data.profile_label);
  expect(after.next_review_on).not.toBeNull();
  expect(after.review_due).toBe(false);
  const history = page.locator("[data-profile-history]");
  await expect(history).toHaveAttribute(
    "data-profile-history-count",
    String(after.responses.length),
  );
  await expect(history).toHaveAttribute("data-profile-next-review", after.next_review_on!);
  // Più salvataggi possono condividere la data: la prima riga è l'ultima
  // compilazione e ha comunque il livello appena calcolato.
  await expect(page.locator("[data-profile-history-row]").first()).toHaveAttribute(
    "data-profile-history-level",
    String(data.profile_level),
  );
});

test("INV-11: la storia completa dichiara livello, coerenza e storico", async ({ page }) => {
  await openStory(page, FULL_STORY);
  const result = page.locator("[data-profile-level]");
  await expect(result).toHaveAttribute("data-profile-level", "5");
  await expect(result).toHaveAttribute("data-profile-label", "Bilanciato");
  await expect(result).toHaveAttribute("data-profile-band", "13,0%–17,0%");
  await expect(result).toHaveAttribute("data-profile-volatility-state", "sopra_fascia");
  await expect(result).toHaveAttribute("data-profile-volatility", "20,2%");
  await expect(result).toHaveAttribute("data-profile-equity-weight", "63,1%");
  await expect(result).toHaveAttribute("data-profile-equity-target", "65,0%");
  await expect(result).toHaveAttribute("data-profile-equity-drift", "-1,9%");
  await expect(result).toHaveAttribute("data-profile-allocation-state", "in_linea");
  await expect(result).toHaveAttribute("data-profile-outcome", "scostamenti");
  await expect(page.locator('[data-profile-dimension="capacita"]')).toHaveAttribute(
    "data-profile-dimension-score",
    "7",
  );
  await expect(page.locator('[data-profile-allocation-row="Azioni"]')).toHaveAttribute(
    "data-profile-allocation-current-minor",
    "1682100",
  );
  await expect(page.locator("[data-profile-max-loss-minor]")).toHaveAttribute(
    "data-profile-max-loss-minor",
    "806220",
  );
  await expect(page.locator("[data-profile-loss-capacity-minor]")).toHaveAttribute(
    "data-profile-loss-capacity-minor",
    "9543076",
  );
  await expect(page.locator("[data-profile-history]")).toHaveAttribute(
    "data-profile-history-count",
    "1",
  );
  await expect(page.locator("[data-profile-history]")).toHaveAttribute(
    "data-profile-next-review",
    "30/11/2027",
  );
  await expect(page.locator("[data-profile-history]")).toHaveAttribute(
    "data-profile-review-due",
    "0",
  );
  await expect(page.locator("body")).not.toContainText("63,0 %");
  await expect(page.locator("[data-profile-disclaimer]")).toContainText(
    "Autovalutazione, non valutazione di adeguatezza",
  );
});

test("INV-11: senza misure la pagina dichiara la coerenza non verificabile", async ({
  page,
}) => {
  await openStory(page, EMPTY_STORY);
  const result = page.locator("[data-profile-level]");
  await expect(result).toHaveAttribute("data-profile-level", "1");
  await expect(result).toHaveAttribute("data-profile-label", "Prudente");
  await expect(result).toHaveAttribute("data-profile-volatility-state", "non_calcolabile");
  await expect(result).toHaveAttribute("data-profile-volatility", "");
  await expect(result).toHaveAttribute("data-profile-equity-weight", "");
  await expect(result).toHaveAttribute("data-profile-allocation-state", "non_calcolabile");
  await expect(result).toHaveAttribute("data-profile-outcome", "non_verificabile");
  await expect(page.locator("[data-profile-coherence-text]")).toContainText(
    "Coerenza non verificabile",
  );
  await expect(page.locator("[data-profile-missing]")).toContainText(
    "Volatilità non calcolabile",
  );
  await expect(page.locator("[data-profile-history]")).toHaveAttribute(
    "data-profile-history-count",
    "0",
  );
  await expect(page.locator("[data-profile-history-empty]")).toContainText(
    "Nessuna compilazione salvata.",
  );
});
