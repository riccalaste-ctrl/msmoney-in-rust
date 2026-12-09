import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import type { MifidAdequacyDto } from "../bindings.specta";
import { demo } from "../lib/demo";
import { setLocale } from "../lib/i18n";
import { MifidAdequacyPanel } from "./MifidAdequacyPanel";

beforeEach(() => {
  setLocale("it");
});

const result: MifidAdequacyDto = {
  as_of: "05/12/2026",
  client_score: 4,
  client_score_raw: "4,05",
  client_category: "Bilanciato",
  client_components: [
    {
      key: "tolleranza",
      label: "Tolleranza al rischio dichiarata",
      score: 4,
      detail: "4/7, usata come tetto di volontà.",
    },
  ],
  portfolio_score: "4,12",
  portfolio_class: 4,
  classified_weight: "100,0%",
  unclassified_weight: "0,0%",
  adequacy: "adequate_with_warnings",
  adequacy_label: "Adeguato con avvertenze",
  reasons: [
    "Rischio di portafoglio 4/7 compatibile con il profilo 4/7.",
    "Scostamento principale: Azioni +20,5 punti percentuali dal target.",
  ],
  target_allocation: [
    {
      label: "Azioni",
      current_weight: "70,5%",
      target_weight: "50,0%",
      current_value: { minor: 2356740, currency: "EUR", text: "23.567,40 €" },
      target_value: { minor: 1671120, currency: "EUR", text: "16.711,20 €" },
      drift: "20,5%",
    },
  ],
  max_theoretical_loss: { minor: 1109808, currency: "EUR", text: "11.098,08 €" },
  max_loss_ratio: "33,2%",
  loss_capacity: { minor: 1908615, currency: "EUR", text: "19.086,15 €" },
  liquidity_months: "12,4 mesi",
  instruments: [
    {
      name: "ETF globale azionario",
      kind_label: "ETF",
      asset_class: "Azioni",
      market_value: { minor: 2356740, currency: "EUR", text: "23.567,40 €" },
      weight: "70,5%",
      risk_class: 5,
      risk_source: "asset_class: Azioni (mappatura dichiarata 1–7)",
      unclassified_reason: null,
    },
    {
      name: "Fondo non classificato",
      kind_label: "Fondi",
      asset_class: null,
      market_value: { minor: 0, currency: "EUR", text: "0,00 €" },
      weight: "0,0%",
      risk_class: null,
      risk_source: null,
      unclassified_reason: "asset_class assente: rischio non classificato",
    },
  ],
  assumptions: [
    "Riferimenti: Direttiva 2014/65/UE art. 25(2); Reg. delegato (UE) 2017/565 artt. 54–55.",
  ],
};

test("il pannello MiFID mostra profilo, rischio, esito e scostamenti", () => {
  const page = renderToStaticMarkup(
    <MifidAdequacyPanel
      bundle={demo}
      period={demo.periods[0]}
      privacy={false}
      initialResult={result}
    />,
  );
  for (const text of [
    "Adeguatezza MiFID II",
    "Profilo cliente",
    "Bilanciato",
    "Rischio portafoglio",
    "4,12",
    "Adeguato con avvertenze",
    "Scostamento principale",
    "Allocazione target e scostamenti",
    "Non classificato",
    "Fondo non classificato",
    "Direttiva 2014/65/UE",
  ]) {
    expect(page).toContain(text);
  }
});

test("il pannello mostra il caricamento esplicito senza risultato", () => {
  const page = renderToStaticMarkup(
    <MifidAdequacyPanel bundle={demo} period={demo.periods[0]} privacy={false} />,
  );
  expect(page).toContain("Calcolo in corso…");
  expect(page).toContain("Il calcolo è deterministico");
});

test("senza patrimonio il pannello dichiara il dato mancante", () => {
  const missing = structuredClone(demo);
  missing.wealth.net_worth.net.minor = 0;
  missing.wealth.net_worth.net.text = "0,00 €";
  const page = renderToStaticMarkup(
    <MifidAdequacyPanel bundle={missing} period={missing.periods[0]} privacy={false} />,
  );
  expect(page).toContain("Patrimonio netto non disponibile nel bundle");
});

test("la privacy nasconde gli importi MiFID", () => {
  const page = renderToStaticMarkup(
    <MifidAdequacyPanel
      bundle={demo}
      period={demo.periods[0]}
      privacy
      initialResult={result}
    />,
  );
  expect(page).toContain("Profilo cliente");
  expect(page).toContain("•••••");
  expect(page).not.toContain("23.567,40");
});
