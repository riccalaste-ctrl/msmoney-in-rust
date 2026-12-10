import { expect, test, type Browser } from "@playwright/test";

import { screenStories } from "./stories";

const themes = ["light", "dark"] as const;
const densities = ["comfortable", "compact"] as const;
const viewports = [
  { width: 1366, height: 768 },
  { width: 1920, height: 1080 },
] as const;
const scales = [1, 1.5] as const;

/**
 * Storie che leggono il motore: lo scatto parte solo allo stato pronto della
 * schermata. Senza questa attesa la matrice fotografia il testo di caricamento
 * quando la macchina è sotto carico.
 */
/**
 * Storie fuori dal guscio: non hanno la barra di stato né il bundle della
 * shell, quindi niente attesa di `data-bundle` e niente controllo del piè.
 */
const standalone = ["accesso", "primo-avvio"];

const readySelectors: Record<string, string> = {
  "schermate--panoramica": '[data-quadro-ready="1"]',
  "schermate--quadro-vuoto": '[data-quadro-ready="1"]',
  "schermate--quadro-disavanzo": '[data-quadro-ready="1"]',
  "schermate--quadro-benchmark": '[data-quadro-ready="1"]',
  "schermate--quadro-fiscale": '[data-annual-tax-ready="1"]',
  "schermate--plus-e-minusvalenze": '[data-realized-ready="1"]',
  "schermate--se-vendo-oggi": '[data-sell-ready="1"]',
  "schermate--supporto-dichiarazione": '[data-declaration-ready="1"]',
  "schermate--agenda": '[data-agenda-ready="1"]',
  "schermate--regole": '[data-rules-ready="1"]',
  "schermate--beneficiari": '[data-payees-ready="1"]',
  "schermate--categorie": '[data-categories-ready="1"]',
  "schermate--scadenze": '[data-schedule-ready="1"]',
  "schermate--confronti": '[data-compare-ready="1"]',
  "schermate--risparmio": '[data-savings-ready="1"]',
  "schermate--previsione-cassa": '[data-cashflow-ready="1"]',
  "schermate--insight": '[data-insights-ready="1"]',
  "schermate--salvadanai": '[data-envelopes-ready="1"]',
  "schermate--budget": '[data-budget-ready="1"]',
  "schermate--uscite": '[data-expenses-ready="1"]',
  "schermate--entrate": '[data-income-ready="1"]',
  "schermate--reddito-investimenti": '[data-income-report-ready="1"]',
  "schermate--flussi": '[data-flows-ready="1"]',
  "schermate--riconciliazione": '[data-reconciliation-ready="1"]',
  "schermate--portafoglio": '[data-portfolio-ready="1"]',
  "schermate--scheda-strumento": '[data-security-card-ready="1"]',
  "schermate--operazioni": '[data-operations-ready="1"]',
  "schermate--lotti": '[data-lots-ready="1"]',
  "schermate--performance": '[data-performance-ready="1"]',
  "schermate--allocazione": '[data-allocation-ready="1"]',
  "schermate--evoluzione": '[data-evolution-ready="1"]',
  "schermate--veicoli": '[data-vehicles-ready="1"]',
  "schermate--previdenza": '[data-pension-ready="1"]',
  "schermate--crediti": '[data-credits-ready="1"]',
  "schermate--decumulo": '[data-decumulation-ready="1"]',
  "schermate--simulatore-mutui": '[data-mortgage-simulator-ready="1"]',
  "schermate--linea-vita": '[data-lifeline-ready="1"]',
  "schermate--scenari": '[data-scenarios-ready="1"]',
  "schermate--attivita": '[data-activity-ready="1"]',
  "schermate--documenti": '[data-documents-ready="1"]',
  "schermate--controparti": '[data-counterparties-ready="1"]',
  "schermate--incassi-pagamenti": '[data-open-items-ready="1"]',
  "schermate--incassi-pagamenti-pieni": '[data-open-items-ready="1"]',
  "schermate--incassi-pagamenti-vuoti": '[data-open-items-ready="1"]',
  "schermate--archivio-report": '[data-archive-ready="1"]',
  "schermate--archivio-report-pieno": '[data-archive-ready="1"]',
  "schermate--archivio-report-vuoto": '[data-archive-ready="1"]',
  "schermate--debiti": '[data-debts-ready="1"]',
  "schermate--prova-sulla-storia": '[data-backtest-ready="1"]',
  "schermate--cambi": '[data-currency-ready="1"]',
  "schermate--rete": '[data-network-ready="1"]',
  "schermate--sicurezza": '[data-security-ready="1"]',
  "schermate--aspetto": '[data-appearance-ready="1"]',
  "schermate--scorciatoie": '[data-shortcut-status="1"]',
  "schermate--informazioni": '[data-about-version]',
};

async function openStory(
  browser: Browser,
  story: string,
  theme: (typeof themes)[number],
  density: (typeof densities)[number],
  viewport: (typeof viewports)[number],
  scale: (typeof scales)[number],
) {
  const context = await browser.newContext({
    viewport,
    deviceScaleFactor: scale,
    colorScheme: theme,
  });
  const page = await context.newPage();
  // Le scadenze dei Documenti usano il giorno corrente: la matrice
  // deve restare riproducibile anche domani e in CI.
  await page.clock.install({ time: new Date("2026-12-03T12:00:00Z") });
  // La matrice usa la preview dedicata del progetto `chromium` (baseURL), che
  // parla con il server Rust 8788 e con un archivio mai toccato dai test.
  const baseURL = test.info().project.use.baseURL ?? "http://127.0.0.1:61000";
  await page.goto(
    `${baseURL}/?story=${story}&theme=${theme}&density=${density}&mode=preview`,
    { waitUntil: "domcontentloaded" },
  );
  // Animazioni e transizioni non devono mai entrare nello scatto: le fermo
  // prima del primo paint utile invece di aspettare che finiscano.
  await page.addStyleTag({
    content:
      "*, *::before, *::after { animation: none !important; transition: none !important; } html { caret-color: transparent !important; }",
  });
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0, { timeout: 5_000 });
  await page.evaluate(async () => {
    await document.fonts.ready;
  });
  // La shell parte dal demo statico e passa al motore quando `/api/bundle`
  // risponde: senza questa attesa lo scatto catturava a volte il demo, con
  // date e saldi diversi dall'archivio. Le storie con un bundle proprio
  // (`initialBundle`) lo dichiarano con `data-bundle-fixed`; le storie senza
  // shell (accesso a parte) si riconoscono dalla pagina fuori dal guscio.
  const inShell = !standalone.some((name) => story.includes(name));
  if (inShell) {
    await page
      .locator('[data-bundle="live"], [data-bundle-fixed="1"], .ed-page:not(.ed-page-embedded)')
      .first()
      .waitFor({ state: "visible" });
  }
  // Le pagine che leggono il motore con una propria chiamata aspettano la
  // risposta: la matrice non deve fotografare lo stato vuoto iniziale.
  const ready = readySelectors[story];
  if (ready) await page.locator(ready).waitFor({ state: "visible" });

  // Le animazioni di ingresso durano 200 ms; lo screenshot parte a layout fermo.
  await page.waitForTimeout(400);

  if (inShell) {
    const layout = await page.evaluate(() => {
      const footer = document.querySelector("footer");
      return {
        scrollWidth: document.documentElement.scrollWidth,
        innerWidth: window.innerWidth,
        footerBottom: footer ? footer.getBoundingClientRect().bottom : null,
        innerHeight: window.innerHeight,
      };
    });
    expect(layout.scrollWidth, `${story}: overflow orizzontale`).toBeLessThanOrEqual(
      layout.innerWidth + 1,
    );
    expect(layout.footerBottom, `${story}: barra di stato fuori dalla finestra`).not.toBeNull();
    expect(layout.footerBottom!).toBeLessThanOrEqual(layout.innerHeight + 1);
  }
  return { context, page };
}

for (const story of screenStories) {
  test(`${story} rispetta la matrice visiva`, async ({ browser }) => {
    test.setTimeout(300_000);
    for (const theme of themes) {
      for (const density of densities) {
        for (const viewport of viewports) {
          for (const scale of scales) {
            const { context, page } = await openStory(
              browser,
              story,
              theme,
              density,
              viewport,
              scale,
            );
            try {
              await expect(page).toHaveScreenshot(
                `m1-05/${story}_${theme}_${density}_${viewport.width}x${viewport.height}_${scale}x.png`,
                {
                  animations: "disabled",
                  caret: "hide",
                  maxDiffPixelRatio: 0.002,
                  timeout: 15_000,
                },
              );
            } finally {
              await context.close();
            }
          }
        }
      }
    }
  });
}
