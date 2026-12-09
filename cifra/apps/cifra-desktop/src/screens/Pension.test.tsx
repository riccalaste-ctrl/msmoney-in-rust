import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import type { PensionDto, RetirementHoldingDto } from "../bindings.specta";
import { setLocale } from "../lib/i18n";
import { PensionPreview } from "./Pension";

beforeEach(() => {
  setLocale("it");
});

const money = (minor: number, text: string) => ({ minor, currency: "EUR", text });

const RULE =
  "Previdenza e TFR da valutazioni datate inserite dall'utente: la curva unisce i soli valori registrati, senza stime né proiezioni. La crescita è la differenza fra l'ultimo e il primo valore registrato. La rivalutazione legale del TFR non è calcolata in questa versione. La pensione pubblica stimata, se presente, è il valore inserito dall'utente nella simulazione FIRE, mai un calcolo.";

const MISSING = [
  "I beni sono raggruppati per nome esatto: due beni con lo stesso nome si fondono in un'unica riga.",
  "Versamenti, rendimento e costi del fondo pensione non calcolabili in questa versione: non esiste alcuna fonte dati che li colleghi al fondo.",
  "Contributi pubblici non disponibili in questa versione: nessuna fonte dati.",
  "Rivalutazione legale del TFR non calcolata in questa versione: si mostrano solo i valori registrati e le variazioni fra punti.",
];

function holding(
  label: string,
  section: string,
  initialMinor: number,
  currentMinor: number,
  growthMinor: number,
  percent: string,
  rateMinor: number | null,
  points: RetirementHoldingDto["points"],
): RetirementHoldingDto {
  return {
    label,
    section,
    initial_on: "01/01/2024",
    initial_value: money(initialMinor, `${(initialMinor / 100).toFixed(2)} €`),
    current_on: "30/11/2026",
    current_value: money(currentMinor, `${(currentMinor / 100).toFixed(2)} €`),
    points,
    growth: money(growthMinor, `${(growthMinor / 100).toFixed(2)} €`),
    growth_percent: percent,
    days: 1064,
    years: "2.913073237508555783709787817",
    average_linear_rate_per_year:
      rateMinor === null ? null : money(rateMinor, `${(rateMinor / 100).toFixed(2)} €`),
    single_valuation: false,
  };
}

const TFR_POINTS: RetirementHoldingDto["points"] = [
  {
    valued_on: "01/01/2024",
    value: money(1000000, "10.000,00 €"),
    change: null,
    days_since_previous: null,
  },
  {
    valued_on: "31/12/2024",
    value: money(1240000, "12.400,00 €"),
    change: money(240000, "2.400,00 €"),
    days_since_previous: 365,
  },
  {
    valued_on: "31/12/2025",
    value: money(1510000, "15.100,00 €"),
    change: money(270000, "2.700,00 €"),
    days_since_previous: 365,
  },
  {
    valued_on: "30/11/2026",
    value: money(1730000, "17.300,00 €"),
    change: money(220000, "2.200,00 €"),
    days_since_previous: 334,
  },
];

const FUND_POINTS: RetirementHoldingDto["points"] = [
  {
    valued_on: "01/01/2024",
    value: money(800000, "8.000,00 €"),
    change: null,
    days_since_previous: null,
  },
  {
    valued_on: "31/12/2025",
    value: money(960000, "9.600,00 €"),
    change: money(160000, "1.600,00 €"),
    days_since_previous: 730,
  },
  {
    valued_on: "30/11/2026",
    value: money(1040000, "10.400,00 €"),
    change: money(80000, "800,00 €"),
    days_since_previous: 334,
  },
];

/** Golden §3 di `pension.rs`: TFR e fondo pensione al 30/11/2026. */
const REPORT: PensionDto = {
  as_of: "30/11/2026",
  base: "EUR",
  tfr: [holding("TFR maturato", "tfr", 1000000, 1730000, 730000, "0.73", 250594, TFR_POINTS)],
  pension_funds: [
    holding("Fondo pensione", "fondo_pensione", 800000, 1040000, 240000, "0.30", 82387, FUND_POINTS),
  ],
  totals: {
    initial: money(1800000, "18.000,00 €"),
    current: money(2770000, "27.700,00 €"),
    growth: money(970000, "9.700,00 €"),
    growth_percent: "0.5388888888888888888888888889",
  },
  public_pension: {
    monthly: money(180000, "1.800,00 €"),
    from_age: 67,
    source: "inserita dall'utente nella simulazione FIRE",
  },
  rule: RULE,
  missing: MISSING,
  empty: false,
};

const EMPTY: PensionDto = {
  as_of: "30/11/2026",
  base: "EUR",
  tfr: [],
  pension_funds: [],
  totals: {
    initial: money(0, "0,00 €"),
    current: money(0, "0,00 €"),
    growth: money(0, "0,00 €"),
    growth_percent: null,
  },
  public_pension: null,
  rule: RULE,
  missing: [
    "Nessuna valutazione di TFR o fondo pensione registrata.",
    "Pensione pubblica stimata non inserita: inserirla nella simulazione FIRE per vederla qui.",
  ],
  empty: true,
};

test("la previdenza mostra titolo, domanda e totali del golden §3", () => {
  const page = renderToStaticMarkup(<PensionPreview data={REPORT} />);
  expect(page).toContain("Previdenza e TFR");
  expect(page).toContain("Cosa avrò quando smetto di lavorare?");
  expect(page).toContain('data-pension-ready="1"');
  expect(page).toContain('data-pension-totals-initial-minor="1800000"');
  expect(page).toContain('data-pension-totals-current-minor="2770000"');
  expect(page).toContain('data-pension-totals-growth-minor="970000"');
  expect(page).toContain('data-pension-totals-growth-percent="0.5388888888888888888888888889"');
  expect(page).toContain('data-pension-tfr-count="1"');
  expect(page).toContain('data-pension-funds-count="1"');
  expect(page).toContain("18.000,00 €");
  expect(page).toContain("27.700,00 €");
  expect(page).toContain("+9.700,00 €");
  expect(page).toContain("+53,89 %");
  expect(page).toContain("30/11/2026");
});

test("ogni bene dichiara iniziale, attuale, crescita con segno e tasso medio", () => {
  const page = renderToStaticMarkup(<PensionPreview data={REPORT} />);
  expect(page).toContain('data-pension-holding="tfr:TFR maturato"');
  expect(page).toContain('data-pension-holding-initial-minor="1000000"');
  expect(page).toContain('data-pension-holding-initial-on="01/01/2024"');
  expect(page).toContain('data-pension-holding-current-minor="1730000"');
  expect(page).toContain('data-pension-holding-current-on="30/11/2026"');
  expect(page).toContain('data-pension-holding-growth-minor="730000"');
  expect(page).toContain('data-pension-holding-growth-percent="0.73"');
  expect(page).toContain('data-pension-holding-rate-minor="250594"');
  expect(page).toContain('data-pension-holding-days="1064"');
  expect(page).toContain('data-pension-holding-years="2.913073237508555783709787817"');
  expect(page).toContain("10.000,00 €");
  expect(page).toContain("17.300,00 €");
  expect(page).toContain("+7.300,00 €");
  expect(page).toContain("+73 %");
  expect(page).toContain("2.505,94 €");
  expect(page).toContain("1.064 giorni");
  expect(page).toContain("2,9131 anni");
  // La scheda «Fondo pensione» è la seconda: in statico si verifica la
  // presenza della scheda, il contenuto del fondo è coperto dallo spec e2e
  // (che cambia scheda) e dai totali di pagina.
  expect(page).toContain("Fondo pensione");
});

test("la curva mostra i soli punti registrati con variazioni e giorni", () => {
  const page = renderToStaticMarkup(<PensionPreview data={REPORT} />);
  expect(page).toContain('data-pension-point="01/01/2024"');
  expect(page).toContain('data-pension-point-value-minor="1000000"');
  expect(page).toContain('data-pension-point-change-minor=""');
  expect(page).toContain('data-pension-point="31/12/2024"');
  expect(page).toContain('data-pension-point-value-minor="1240000"');
  expect(page).toContain('data-pension-point-change-minor="240000"');
  expect(page).toContain('data-pension-point-days="365"');
  expect(page).toContain('data-pension-point="31/12/2025"');
  expect(page).toContain('data-pension-point-change-minor="270000"');
  expect(page).toContain('data-pension-point="30/11/2026"');
  expect(page).toContain('data-pension-point-change-minor="220000"');
  expect(page).toContain('data-pension-point-days="334"');
  expect(page).toContain("+2.400,00 €");
  expect(page).toContain("+2.700,00 €");
  expect(page).toContain("+2.200,00 €");
});

test("la pensione pubblica stimata mostra importo mensile, età e fonte", () => {
  const page = renderToStaticMarkup(<PensionPreview data={REPORT} />);
  expect(page).toContain("Pensione pubblica stimata");
  expect(page).toContain('data-pension-public-present="1"');
  expect(page).toContain('data-pension-public-monthly-minor="180000"');
  expect(page).toContain('data-pension-public-from-age="67"');
  expect(page).toContain('data-pension-public-source="inserita dall');
  expect(page).toContain("1.800,00 €");
  expect(page).toContain("67 anni");
  // L'apostrofo è serializzato come entità HTML nel markup statico.
  expect(page).toContain("Fonte: inserita dall");
  expect(page).toContain("nella simulazione FIRE");
});

test("regola e dati mancanti sono a margine con gli avvisi D2, D3 e D5", () => {
  const page = renderToStaticMarkup(<PensionPreview data={REPORT} />);
  expect(page).toContain("Previdenza e TFR da valutazioni datate inserite dall");
  expect(page).toContain("senza stime né proiezioni");
  expect(page).toContain("rivalutazione legale del TFR non è calcolata");
  expect(page).toContain("due beni con lo stesso nome si fondono");
  expect(page).toContain("unica riga");
  expect(page).toContain(
    "Versamenti, rendimento e costi del fondo pensione non calcolabili in questa versione",
  );
  expect(page).toContain("Contributi pubblici non disponibili in questa versione");
  expect(page).toContain("Rivalutazione legale del TFR non calcolata in questa versione");
});

test("l'archivio vuoto dichiara l'assenza di beni e di pensione pubblica", () => {
  const page = renderToStaticMarkup(<PensionPreview data={EMPTY} />);
  expect(page).toContain('data-pension-empty="1"');
  expect(page).toContain('data-pension-tfr-count="0"');
  expect(page).toContain('data-pension-funds-count="0"');
  expect(page).toContain('data-pension-totals-current-minor="0"');
  expect(page).toContain('data-pension-public-present="0"');
  expect(page).toContain("Nessun TFR né fondo pensione in archivio");
  expect(page).toContain("Nessuna valutazione di TFR o fondo pensione registrata.");
  expect(page).toContain("Pensione pubblica stimata non inserita");
});

test("l'errore mostra Riprova", () => {
  const page = renderToStaticMarkup(
    <PensionPreview data={REPORT} error="motore non raggiungibile" />,
  );
  expect(page).toContain("Riprova");
  expect(page).toContain("Previdenza e TFR non disponibili: motore non raggiungibile");
  expect(page).toContain("27.700,00 €");
});

test("la Privacy Mode oscura gli importi e lascia invariate percentuali e data-*", () => {
  const page = renderToStaticMarkup(<PensionPreview data={REPORT} privacy />);
  expect(page).toContain("•••••");
  expect(page).not.toContain("10.000,00 €");
  expect(page).not.toContain("27.700,00 €");
  expect(page).not.toContain("1.800,00 €");
  expect(page).toContain("+73 %");
  expect(page).toContain("+53,89 %");
  expect(page).toContain('data-pension-totals-growth-minor="970000"');
  expect(page).toContain('data-pension-holding-initial-minor="1000000"');
  expect(page).toContain('data-pension-point-change-minor="240000"');
  expect(page).toContain('data-pension-public-monthly-minor="180000"');
});
