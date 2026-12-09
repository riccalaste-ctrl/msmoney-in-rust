import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import type { EvolutionDto, EvolutionMonthDto } from "../bindings.specta";
import { setLocale } from "../lib/i18n";
import { EvolutionPreview } from "./Evolution";

beforeEach(() => {
  setLocale("it");
});

const money = (minor: number, text: string) => ({ minor, currency: "EUR", text });

const RULE =
  "Evoluzione del patrimonio netto: variazione mensile scomposta in risparmio (entrate − uscite), mercato (prezzo + proventi − commissioni del portafoglio), cambio (effetto dei cambi su posizioni investite e liquidità in valuta estera) e rivalutazioni (altri beni). Il residuo è la differenza fra variazione effettiva e componenti: zero per costruzione; se diverso da zero, i dati sono incompleti.";

/** Golden §3 di `evolution.rs`: ottobre, novembre e dicembre 2026. */
function month(
  monthId: string,
  end: string,
  savings: number,
  market: number,
  fx: number,
  revaluations: number,
  delta: number,
  net: number,
  shares: [string | null, string | null, string | null, string | null],
): EvolutionMonthDto {
  const text = (minor: number) => `${(minor / 100).toFixed(2)} €`;
  return {
    month: monthId,
    label: monthId,
    end,
    savings: money(savings, text(savings)),
    market: money(market, text(market)),
    fx: money(fx, text(fx)),
    revaluations: money(revaluations, text(revaluations)),
    delta_net: money(delta, text(delta)),
    residual: money(0, "0,00 €"),
    net_end: money(net, text(net)),
    savings_share: shares[0],
    market_share: shares[1],
    fx_share: shares[2],
    revaluations_share: shares[3],
  };
}

const REPORT: EvolutionDto = {
  as_of: "31/12/2026",
  base: "EUR",
  starting_net: money(3500000, "35.000,00 €"),
  ending_net: money(4089000, "40.890,00 €"),
  total_change: money(589000, "5.890,00 €"),
  total_change_percent: "0.16828571428571428",
  months: [
    month("2026-10", "31/10/2026", 150000, 88000, 0, 30000, 268000, 3768000, [
      "0.5597014925373134",
      "0.3283582089552239",
      "0",
      "0.11194029850746269",
    ]),
    month("2026-11", "30/11/2026", 150000, -36000, 0, -10000, 104000, 3872000, [
      "1.4423076923076923",
      "-0.34615384615384615",
      "0",
      "-0.09615384615384616",
    ]),
    month("2026-12", "31/12/2026", 100000, 117000, 0, 0, 217000, 4089000, [
      "0.4608294930875576",
      "0.5391705069124424",
      "0",
      "0",
    ]),
  ],
  totals: {
    savings: money(400000, "4.000,00 €"),
    market: money(169000, "1.690,00 €"),
    fx: money(0, "0,00 €"),
    revaluations: money(20000, "200,00 €"),
    delta_net: money(589000, "5.890,00 €"),
    residual: money(0, "0,00 €"),
    savings_share: "0.67911704684346357",
    market_share: "0.286926996603736",
    fx_share: "0",
    revaluations_share: "0.03395585738539898",
  },
  milestones: [
    {
      threshold: money(4000000, "40.000,00 €"),
      month: "2026-12",
      reached_on: "31/12/2026",
      net: money(4089000, "40.890,00 €"),
    },
  ],
  max_net: money(4089000, "40.890,00 €"),
  max_on: "31/12/2026",
  window_months: 3,
  window_shortened: true,
  rule: RULE,
  missing: ["Finestra accorciata a 3 mesi: i mesi senza dati non sono mostrati."],
  empty: false,
};

test("l'evoluzione mostra le cifre d'apertura del golden §3", () => {
  const page = renderToStaticMarkup(<EvolutionPreview data={REPORT} />);
  expect(page).toContain('data-evolution-start-minor="3500000"');
  expect(page).toContain('data-evolution-end-minor="4089000"');
  expect(page).toContain('data-evolution-change-minor="589000"');
  expect(page).toContain('data-evolution-change-percent="0.16828571428571428"');
  expect(page).toContain('data-evolution-months="3"');
  expect(page).toContain('data-evolution-max-minor="4089000"');
  expect(page).toContain('data-evolution-max-on="31/12/2026"');
  expect(page).toContain("35.000,00 €");
  expect(page).toContain("40.890,00 €");
  expect(page).toContain("5.890,00 €");
  expect(page).toContain("+16,83 %");
  expect(page).toContain("31/12/2026");
  expect(page).toContain("Come è cresciuto il patrimonio e perché?");
});

test("la tavola mensile scompone ogni mese con quote di Δnet e residuo zero", () => {
  const page = renderToStaticMarkup(<EvolutionPreview data={REPORT} />);
  expect(page).toContain('data-evolution-month="2026-10"');
  expect(page).toContain('data-evolution-savings-minor="150000"');
  expect(page).toContain('data-evolution-market-minor="88000"');
  expect(page).toContain('data-evolution-delta-minor="268000"');
  expect(page).toContain('data-evolution-net-minor="3768000"');
  expect(page).toContain('data-evolution-residual-minor="0"');
  expect(page).toContain("56 %");
  expect(page).toContain("32,8 %");
  expect(page).toContain("11,2 %");
  expect(page).toContain('data-evolution-month="2026-11"');
  expect(page).toContain('data-evolution-market-minor="-36000"');
  expect(page).toContain('data-evolution-revaluations-minor="-10000"');
  expect(page).toContain('data-evolution-delta-minor="104000"');
  expect(page).toContain("144,2 %");
  expect(page).toContain("-34,6 %");
  expect(page).toContain("-9,6 %");
  expect(page).toContain('data-evolution-month="2026-12"');
  expect(page).toContain('data-evolution-market-minor="117000"');
  expect(page).toContain('data-evolution-delta-minor="217000"');
  expect(page).toContain("46,1 %");
  expect(page).toContain("53,9 %");
  expect(page).toContain("Ott 2026");
  expect(page).toContain("Nov 2026");
  expect(page).toContain("Dic 2026");
  expect(page).toContain("Le percentuali sono quote della variazione netta del mese.");
  expect(page).not.toContain("Residuo diverso da zero: dati incompleti.");
});

test("i totali di periodo sommano le componenti del golden §3", () => {
  const page = renderToStaticMarkup(<EvolutionPreview data={REPORT} />);
  expect(page).toContain('data-evolution-totals-savings-minor="400000"');
  expect(page).toContain('data-evolution-totals-market-minor="169000"');
  expect(page).toContain('data-evolution-totals-fx-minor="0"');
  expect(page).toContain('data-evolution-totals-revaluations-minor="20000"');
  expect(page).toContain('data-evolution-totals-delta-minor="589000"');
  expect(page).toContain('data-evolution-totals-residual-minor="0"');
  expect(page).toContain("4.000,00 €");
  expect(page).toContain("1.690,00 €");
  expect(page).toContain("67,9 %");
  expect(page).toContain("28,7 %");
  expect(page).toContain("Totali di periodo");
});

test("la pietra miliare dei 40.000 € è in dicembre con il patrimonio raggiunto", () => {
  const page = renderToStaticMarkup(<EvolutionPreview data={REPORT} />);
  expect(page).toContain('data-evolution-milestones="1"');
  expect(page).toContain('data-evolution-milestone="4000000"');
  expect(page).toContain('data-evolution-milestone-month="2026-12"');
  expect(page).toContain('data-evolution-milestone-net-minor="4089000"');
  expect(page).toContain("40.000,00 €");
  expect(page).toContain("Dicembre 2026");
  expect(page).not.toContain("Nessuna pietra miliare superata nel periodo.");
});

test("regola e dati mancanti sono a margine", () => {
  const page = renderToStaticMarkup(<EvolutionPreview data={REPORT} />);
  expect(page).toContain("Regola");
  expect(page).toContain("Il residuo è la differenza fra variazione effettiva e componenti");
  expect(page).toContain("Dati mancanti");
  expect(page).toContain("Finestra accorciata a 3 mesi: i mesi senza dati non sono mostrati.");
  expect(page).toContain("Mesi mostrati");
});

test("il residuo diverso da zero è esposto con la nota «dati incompleti»", () => {
  const withResidual: EvolutionDto = {
    ...REPORT,
    totals: { ...REPORT.totals, residual: money(5000, "50,00 €") },
    months: [
      { ...REPORT.months[0]!, residual: money(5000, "50,00 €") },
      REPORT.months[1]!,
      REPORT.months[2]!,
    ],
  };
  const page = renderToStaticMarkup(<EvolutionPreview data={withResidual} />);
  expect(page).toContain('data-evolution-totals-residual-minor="5000"');
  expect(page).toContain("Residuo diverso da zero: dati incompleti.");
});

test("l'archivio vuoto dichiara l'assenza di mesi", () => {
  const empty: EvolutionDto = {
    ...REPORT,
    starting_net: money(0, "0,00 €"),
    ending_net: money(0, "0,00 €"),
    total_change: money(0, "0,00 €"),
    total_change_percent: null,
    months: [],
    totals: {
      savings: money(0, "0,00 €"),
      market: money(0, "0,00 €"),
      fx: money(0, "0,00 €"),
      revaluations: money(0, "0,00 €"),
      delta_net: money(0, "0,00 €"),
      residual: money(0, "0,00 €"),
      savings_share: null,
      market_share: null,
      fx_share: null,
      revaluations_share: null,
    },
    milestones: [],
    max_net: money(0, "0,00 €"),
    max_on: "31/12/2026",
    window_months: 0,
    missing: ["Nessun dato nel periodo: l'evoluzione è vuota."],
    empty: true,
  };
  const page = renderToStaticMarkup(<EvolutionPreview data={empty} />);
  expect(page).toContain('data-evolution-empty="1"');
  expect(page).toContain('data-evolution-months="0"');
  expect(page).toContain("evoluzione è vuota.");
  expect(page).toContain("Nessuna pietra miliare superata nel periodo.");
  expect(page).not.toContain('data-evolution-month="');
});

test("l'errore mostra Riprova", () => {
  const page = renderToStaticMarkup(<EvolutionPreview data={REPORT} error="archivio bloccato" />);
  expect(page).toContain("Evoluzione non calcolata: archivio bloccato");
  expect(page).toContain("Riprova");
});

test("la Privacy Mode oscura gli importi anche nello stato della vista", () => {
  const page = renderToStaticMarkup(<EvolutionPreview data={REPORT} privacy />);
  expect(page).toContain("•••••");
  expect(page).not.toContain("35.000,00 €");
  expect(page).not.toContain("40.890,00 €");
  expect(page).not.toContain("5.890,00 €");
  expect(page).not.toContain("4.000,00 €");
  expect(page).toContain('data-evolution-start-minor="3500000"');
  expect(page).toContain("+16,83 %");
  expect(page).toContain("56 %");
});
