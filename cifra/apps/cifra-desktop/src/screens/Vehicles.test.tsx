import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import type { DurableGoodDto, VehiclesDto } from "../bindings.specta";
import { setLocale } from "../lib/i18n";
import { VehiclesPreview } from "./Vehicles";

beforeEach(() => {
  setLocale("it");
});

const money = (minor: number, text: string) => ({ minor, currency: "EUR", text });

const RULE =
  "Deprezzamento da valutazioni datate inserite dall'utente: la curva unisce i soli valori registrati, senza stime di mercato. Il costo di possesso è il solo deprezzamento finora; i costi di gestione non sono collegabili a un bene e non sono inclusi. La vendita attesa è l'ultimo valore registrato, non una stima di mercato.";

/** Golden §3 di `vehicles.rs`: Auto e Moto al 30/11/2026. */
function good(
  label: string,
  section: string,
  purchaseMinor: number,
  currentMinor: number,
  depreciationMinor: number,
  percent: string,
  rateMinor: number | null,
  points: DurableGoodDto["points"],
): DurableGoodDto {
  return {
    label,
    section,
    purchase_on: "01/01/2024",
    purchase_value: money(purchaseMinor, `${(purchaseMinor / 100).toFixed(2)} €`),
    current_on: "30/11/2026",
    current_value: money(currentMinor, `${(currentMinor / 100).toFixed(2)} €`),
    points,
    depreciation: money(depreciationMinor, `${(depreciationMinor / 100).toFixed(2)} €`),
    depreciation_percent: percent,
    days: 1064,
    years: "2.913073237508555783709787817",
    average_linear_rate_per_year:
      rateMinor === null ? null : money(rateMinor, `${(rateMinor / 100).toFixed(2)} €`),
    expected_sale: money(currentMinor, `${(currentMinor / 100).toFixed(2)} €`),
    ownership_cost: money(depreciationMinor, `${(depreciationMinor / 100).toFixed(2)} €`),
    single_valuation: false,
  };
}

const AUTO_POINTS: DurableGoodDto["points"] = [
  {
    valued_on: "01/01/2024",
    value: money(2000000, "20.000,00 €"),
    change: null,
    days_since_previous: null,
  },
  {
    valued_on: "31/12/2024",
    value: money(1800000, "18.000,00 €"),
    change: money(-200000, "-2.000,00 €"),
    days_since_previous: 365,
  },
  {
    valued_on: "31/12/2025",
    value: money(1550000, "15.500,00 €"),
    change: money(-250000, "-2.500,00 €"),
    days_since_previous: 365,
  },
  {
    valued_on: "30/11/2026",
    value: money(1400000, "14.000,00 €"),
    change: money(-150000, "-1.500,00 €"),
    days_since_previous: 334,
  },
];

const MOTO_POINTS: DurableGoodDto["points"] = [
  {
    valued_on: "01/01/2024",
    value: money(500000, "5.000,00 €"),
    change: null,
    days_since_previous: null,
  },
  {
    valued_on: "30/11/2026",
    value: money(380000, "3.800,00 €"),
    change: money(-120000, "-1.200,00 €"),
    days_since_previous: 1064,
  },
];

const REPORT: VehiclesDto = {
  as_of: "30/11/2026",
  base: "EUR",
  vehicles: [
    good("Auto", "veicolo", 2000000, 1400000, 600000, "-0.30", 205968, AUTO_POINTS),
    good("Moto", "veicolo", 500000, 380000, 120000, "-0.24", 41194, MOTO_POINTS),
  ],
  other_goods: [],
  totals: {
    purchase: money(2500000, "25.000,00 €"),
    current: money(1780000, "17.800,00 €"),
    depreciation: money(720000, "7.200,00 €"),
    depreciation_percent: "-0.2880",
  },
  rule: RULE,
  missing: [
    "I beni sono raggruppati per nome esatto: due beni con lo stesso nome si fondono in un'unica riga.",
    "Costi di gestione (carburante, assicurazione, manutenzione, bollo) non collegabili a un bene: il costo di possesso è il solo deprezzamento.",
  ],
  empty: false,
};

const EMPTY: VehiclesDto = {
  as_of: "30/11/2026",
  base: "EUR",
  vehicles: [],
  other_goods: [],
  totals: {
    purchase: money(0, "0,00 €"),
    current: money(0, "0,00 €"),
    depreciation: money(0, "0,00 €"),
    depreciation_percent: null,
  },
  rule: RULE,
  missing: ["Nessuna valutazione di veicoli o altri beni durevoli registrata."],
  empty: true,
};

test("i veicoli mostrano titolo, domanda e totali del golden §3", () => {
  const page = renderToStaticMarkup(<VehiclesPreview data={REPORT} />);
  expect(page).toContain("Veicoli e beni durevoli");
  expect(page).toContain("Quanto perdono valore le cose che compro?");
  expect(page).toContain('data-vehicles-ready="1"');
  expect(page).toContain('data-vehicles-totals-purchase-minor="2500000"');
  expect(page).toContain('data-vehicles-totals-current-minor="1780000"');
  expect(page).toContain('data-vehicles-totals-depreciation-minor="720000"');
  expect(page).toContain('data-vehicles-totals-depreciation-percent="-0.2880"');
  expect(page).toContain('data-vehicles-count="2"');
  expect(page).toContain('data-vehicles-other-count="0"');
  expect(page).toContain("25.000,00 €");
  expect(page).toContain("17.800,00 €");
  expect(page).toContain("7.200,00 €");
  expect(page).toContain("-28,8 %");
  expect(page).toContain("30/11/2026");
});

test("ogni bene dichiara acquisto, attuale, deprezzamento con segno e tasso medio", () => {
  const page = renderToStaticMarkup(<VehiclesPreview data={REPORT} />);
  expect(page).toContain('data-vehicles-good="veicolo:Auto"');
  expect(page).toContain('data-vehicles-good-purchase-minor="2000000"');
  expect(page).toContain('data-vehicles-good-purchase-on="01/01/2024"');
  expect(page).toContain('data-vehicles-good-current-minor="1400000"');
  expect(page).toContain('data-vehicles-good-current-on="30/11/2026"');
  expect(page).toContain('data-vehicles-good-depreciation-minor="600000"');
  expect(page).toContain('data-vehicles-good-depreciation-percent="-0.30"');
  expect(page).toContain('data-vehicles-good-rate-minor="205968"');
  expect(page).toContain('data-vehicles-good-days="1064"');
  expect(page).toContain('data-vehicles-good-years="2.913073237508555783709787817"');
  expect(page).toContain('data-vehicles-good-expected-minor="1400000"');
  expect(page).toContain('data-vehicles-good-ownership-minor="600000"');
  expect(page).toContain("20.000,00 €");
  expect(page).toContain("14.000,00 €");
  expect(page).toContain("6.000,00 €");
  expect(page).toContain("-30 %");
  expect(page).toContain("2.059,68 €");
  expect(page).toContain("1.064 giorni");
  expect(page).toContain("2,9131 anni");
  expect(page).toContain("ultimo valore registrato, non una stima di mercato");
  expect(page).toContain("solo deprezzamento");
  expect(page).toContain('data-vehicles-good="veicolo:Moto"');
  expect(page).toContain('data-vehicles-good-depreciation-minor="120000"');
  expect(page).toContain('data-vehicles-good-depreciation-percent="-0.24"');
  expect(page).toContain('data-vehicles-good-rate-minor="41194"');
  expect(page).toContain("-24 %");
});

test("la curva mostra i soli punti registrati con variazioni e giorni", () => {
  const page = renderToStaticMarkup(<VehiclesPreview data={REPORT} />);
  expect(page).toContain('data-vehicles-point="01/01/2024"');
  expect(page).toContain('data-vehicles-point-value-minor="2000000"');
  expect(page).toContain('data-vehicles-point-change-minor=""');
  expect(page).toContain('data-vehicles-point="31/12/2024"');
  expect(page).toContain('data-vehicles-point-value-minor="1800000"');
  expect(page).toContain('data-vehicles-point-change-minor="-200000"');
  expect(page).toContain('data-vehicles-point-days="365"');
  expect(page).toContain('data-vehicles-point="31/12/2025"');
  expect(page).toContain('data-vehicles-point-change-minor="-250000"');
  expect(page).toContain('data-vehicles-point="30/11/2026"');
  expect(page).toContain('data-vehicles-point-change-minor="-150000"');
  expect(page).toContain('data-vehicles-point-days="334"');
  expect(page).toContain("-2.000,00 €");
  expect(page).toContain("-2.500,00 €");
  expect(page).toContain("-1.500,00 €");
});

test("regola e dati mancanti sono a margine con gli avvisi C2 e C5", () => {
  const page = renderToStaticMarkup(<VehiclesPreview data={REPORT} />);
  expect(page).toContain("Deprezzamento da valutazioni datate inserite dall");
  expect(page).toContain("senza stime di mercato");
  expect(page).toContain("due beni con lo stesso nome si fondono");
  expect(page).toContain("unica riga");
  expect(page).toContain(
    "Costi di gestione (carburante, assicurazione, manutenzione, bollo) non collegabili a un bene",
  );
});

test("l'archivio vuoto dichiara l'assenza di beni", () => {
  const page = renderToStaticMarkup(<VehiclesPreview data={EMPTY} />);
  expect(page).toContain('data-vehicles-empty="1"');
  expect(page).toContain('data-vehicles-count="0"');
  expect(page).toContain('data-vehicles-totals-purchase-minor="0"');
  expect(page).toContain('data-vehicles-totals-depreciation-minor="0"');
  expect(page).toContain("Nessun veicolo né altro bene durevole in archivio");
  expect(page).toContain("Nessuna valutazione di veicoli o altri beni durevoli registrata.");
});

test("l'errore mostra Riprova", () => {
  const page = renderToStaticMarkup(
    <VehiclesPreview data={REPORT} error="motore non raggiungibile" />,
  );
  expect(page).toContain("Riprova");
  expect(page).toContain("Veicoli e beni durevoli non disponibili: motore non raggiungibile");
  expect(page).toContain("7.200,00 €");
});

test("la Privacy Mode oscura gli importi e lascia invariate percentuali e data-*", () => {
  const page = renderToStaticMarkup(<VehiclesPreview data={REPORT} privacy />);
  expect(page).toContain("•••••");
  expect(page).not.toContain("20.000,00 €");
  expect(page).not.toContain("7.200,00 €");
  expect(page).toContain("-30 %");
  expect(page).toContain("-28,8 %");
  expect(page).toContain('data-vehicles-totals-depreciation-minor="720000"');
  expect(page).toContain('data-vehicles-good-purchase-minor="2000000"');
  expect(page).toContain('data-vehicles-point-change-minor="-200000"');
});
