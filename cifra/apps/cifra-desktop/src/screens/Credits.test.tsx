import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import type { CreditDto, CreditsDto } from "../bindings.specta";
import { setLocale } from "../lib/i18n";
import { CreditsPreview } from "./Credits";

beforeEach(() => {
  setLocale("it");
});

const money = (minor: number, text: string) => ({ minor, currency: "EUR", text });

const RULE =
  "Crediti da valutazioni datate inserite dall'utente: la curva unisce i soli valori registrati, senza stime di recuperabilità né proiezioni. La variazione è la differenza fra l'ultimo e il primo valore registrato; il rimborso si vede come riduzione del valore registrato. Oro, arte, collezioni, quote societarie e altri beni con valutazioni datate sono mostrati in Veicoli e beni durevoli.";

const MISSING = [
  "Oro, arte, collezioni, quote societarie e altri beni con valutazioni datate sono mostrati in Veicoli e beni durevoli; la distinzione fra queste categorie richiede una classificazione esplicita.",
  "Nessuna stima di recuperabilità: nessuna probabilità di incasso, nessuna svalutazione calcolata e nessuna scadenza attesa, perché il modello dati non registra debitore né scadenza.",
  "I crediti sono raggruppati per nome esatto: due crediti con lo stesso nome si fondono in un'unica riga.",
];

function credit(
  label: string,
  initialOn: string,
  initialMinor: number,
  currentOn: string,
  currentMinor: number,
  changeMinor: number,
  percent: string,
  days: number,
  years: string,
  rateMinor: number | null,
  points: CreditDto["points"],
): CreditDto {
  return {
    label,
    initial_on: initialOn,
    initial_value: money(initialMinor, `${(initialMinor / 100).toFixed(2)} €`),
    current_on: currentOn,
    current_value: money(currentMinor, `${(currentMinor / 100).toFixed(2)} €`),
    points,
    change: money(changeMinor, `${(changeMinor / 100).toFixed(2)} €`),
    change_percent: percent,
    days,
    years,
    average_linear_rate_per_year:
      rateMinor === null ? null : money(rateMinor, `${(rateMinor / 100).toFixed(2)} €`),
    single_valuation: false,
  };
}

const MARCO_POINTS: CreditDto["points"] = [
  {
    valued_on: "01/01/2025",
    value: money(500000, "5.000,00 €"),
    change: null,
    days_since_previous: null,
  },
  {
    valued_on: "30/06/2025",
    value: money(400000, "4.000,00 €"),
    change: money(-100000, "-1.000,00 €"),
    days_since_previous: 180,
  },
  {
    valued_on: "31/12/2025",
    value: money(250000, "2.500,00 €"),
    change: money(-150000, "-1.500,00 €"),
    days_since_previous: 184,
  },
  {
    valued_on: "30/11/2026",
    value: money(100000, "1.000,00 €"),
    change: money(-150000, "-1.500,00 €"),
    days_since_previous: 334,
  },
];

const ANTICIPO_POINTS: CreditDto["points"] = [
  {
    valued_on: "01/03/2025",
    value: money(200000, "2.000,00 €"),
    change: null,
    days_since_previous: null,
  },
  {
    valued_on: "30/11/2026",
    value: money(200000, "2.000,00 €"),
    change: money(0, "0,00 €"),
    days_since_previous: 639,
  },
];

/** Golden §3 di `credits.rs`: «Prestito a Marco» e «Anticipo fornitore» al 30/11/2026. */
const REPORT: CreditsDto = {
  as_of: "30/11/2026",
  base: "EUR",
  credits: [
    credit(
      "Anticipo fornitore",
      "01/03/2025",
      200000,
      "30/11/2026",
      200000,
      0,
      "0",
      639,
      "1.749486652977412731006160164",
      0,
      ANTICIPO_POINTS,
    ),
    credit(
      "Prestito a Marco",
      "01/01/2025",
      500000,
      "30/11/2026",
      100000,
      -400000,
      "-0.8",
      698,
      "1.911019849418206707734428474",
      -209312,
      MARCO_POINTS,
    ),
  ],
  totals: {
    initial: money(700000, "7.000,00 €"),
    current: money(300000, "3.000,00 €"),
    change: money(-400000, "-4.000,00 €"),
    change_percent: "-0.5714285714285714285714285714",
  },
  rule: RULE,
  missing: MISSING,
  empty: false,
};

const EMPTY: CreditsDto = {
  as_of: "30/11/2026",
  base: "EUR",
  credits: [],
  totals: {
    initial: money(0, "0,00 €"),
    current: money(0, "0,00 €"),
    change: money(0, "0,00 €"),
    change_percent: null,
  },
  rule: RULE,
  missing: [
    "Oro, arte, collezioni, quote societarie e altri beni con valutazioni datate sono mostrati in Veicoli e beni durevoli; la distinzione fra queste categorie richiede una classificazione esplicita.",
    "Nessuna stima di recuperabilità: nessuna probabilità di incasso, nessuna svalutazione calcolata e nessuna scadenza attesa, perché il modello dati non registra debitore né scadenza.",
    "Nessun credito registrato.",
  ],
  empty: true,
};

test("i crediti mostrano titolo, domanda e totali del golden §3", () => {
  const page = renderToStaticMarkup(<CreditsPreview data={REPORT} />);
  expect(page).toContain("Crediti e altri beni");
  expect(page).toContain("Cosa ho che non è in nessun conto?");
  expect(page).toContain('data-credits-ready="1"');
  expect(page).toContain('data-credits-totals-initial-minor="700000"');
  expect(page).toContain('data-credits-totals-current-minor="300000"');
  expect(page).toContain('data-credits-totals-change-minor="-400000"');
  expect(page).toContain('data-credits-totals-change-percent="-0.5714285714285714285714285714"');
  expect(page).toContain('data-credits-count="2"');
  expect(page).toContain("7.000,00 €");
  expect(page).toContain("3.000,00 €");
  expect(page).toContain("-4.000,00 €");
  expect(page).toContain("-57,14 %");
  expect(page).toContain("30/11/2026");
});

test("ogni credito dichiara iniziale, attuale, variazione con segno e tasso medio", () => {
  const page = renderToStaticMarkup(<CreditsPreview data={REPORT} />);
  expect(page).toContain('data-credits-credit="Prestito a Marco"');
  expect(page).toContain('data-credits-credit-initial-minor="500000"');
  expect(page).toContain('data-credits-credit-initial-on="01/01/2025"');
  expect(page).toContain('data-credits-credit-current-minor="100000"');
  expect(page).toContain('data-credits-credit-current-on="30/11/2026"');
  expect(page).toContain('data-credits-credit-change-minor="-400000"');
  expect(page).toContain('data-credits-credit-change-percent="-0.8"');
  expect(page).toContain('data-credits-credit-rate-minor="-209312"');
  expect(page).toContain('data-credits-credit-days="698"');
  expect(page).toContain('data-credits-credit-years="1.911019849418206707734428474"');
  expect(page).toContain("5.000,00 €");
  expect(page).toContain("1.000,00 €");
  expect(page).toContain("-4.000,00 €");
  expect(page).toContain("-80 %");
  expect(page).toContain("-2.093,12 €");
  expect(page).toContain("698 giorni");
  expect(page).toContain("1,911 anni");
  expect(page).toContain('data-credits-credit="Anticipo fornitore"');
  expect(page).toContain('data-credits-credit-initial-minor="200000"');
  expect(page).toContain('data-credits-credit-current-minor="200000"');
  expect(page).toContain('data-credits-credit-change-minor="0"');
  expect(page).toContain('data-credits-credit-change-percent="0"');
  expect(page).toContain('data-credits-credit-rate-minor="0"');
  expect(page).toContain('data-credits-credit-days="639"');
  expect(page).toContain("2.000,00 €");
  expect(page).toContain("0 %");
});

test("la curva mostra i soli punti registrati con variazioni e giorni", () => {
  const page = renderToStaticMarkup(<CreditsPreview data={REPORT} />);
  expect(page).toContain('data-credits-point="01/01/2025"');
  expect(page).toContain('data-credits-point-value-minor="500000"');
  expect(page).toContain('data-credits-point-change-minor=""');
  expect(page).toContain('data-credits-point="30/06/2025"');
  expect(page).toContain('data-credits-point-value-minor="400000"');
  expect(page).toContain('data-credits-point-change-minor="-100000"');
  expect(page).toContain('data-credits-point-days="180"');
  expect(page).toContain('data-credits-point="31/12/2025"');
  expect(page).toContain('data-credits-point-change-minor="-150000"');
  expect(page).toContain('data-credits-point-days="184"');
  expect(page).toContain('data-credits-point="30/11/2026"');
  expect(page).toContain('data-credits-point-change-minor="-150000"');
  expect(page).toContain('data-credits-point-days="334"');
  expect(page).toContain("-1.000,00 €");
  expect(page).toContain("-1.500,00 €");
});

test("regola e dati mancanti sono a margine con i rinvii E1, E2 ed E3", () => {
  const page = renderToStaticMarkup(<CreditsPreview data={REPORT} />);
  expect(page).toContain("Crediti da valutazioni datate inserite dall");
  expect(page).toContain("senza stime di recuperabilità");
  expect(page).toContain("Veicoli e beni durevoli");
  expect(page).toContain("Oro, arte, collezioni, quote societarie");
  expect(page).toContain("classificazione esplicita");
  expect(page).toContain("Nessuna stima di recuperabilità");
  expect(page).toContain("nessuna svalutazione calcolata");
  expect(page).toContain("due crediti con lo stesso nome si fondono");
  expect(page).toContain("unica riga");
});

test("l'archivio vuoto dichiara l'assenza di crediti", () => {
  const page = renderToStaticMarkup(<CreditsPreview data={EMPTY} />);
  expect(page).toContain('data-credits-empty="1"');
  expect(page).toContain('data-credits-count="0"');
  expect(page).toContain('data-credits-totals-current-minor="0"');
  expect(page).toContain("Nessun credito in archivio");
  expect(page).toContain("Nessun credito registrato.");
  expect(page).toContain("Oro, arte, collezioni, quote societarie");
  expect(page).toContain("Nessuna stima di recuperabilità");
});

test("l'errore mostra Riprova", () => {
  const page = renderToStaticMarkup(
    <CreditsPreview data={REPORT} error="motore non raggiungibile" />,
  );
  expect(page).toContain("Riprova");
  expect(page).toContain("Crediti e altri beni non disponibili: motore non raggiungibile");
  expect(page).toContain("3.000,00 €");
});

test("la Privacy Mode oscura gli importi e lascia invariate percentuali e data-*", () => {
  const page = renderToStaticMarkup(<CreditsPreview data={REPORT} privacy />);
  expect(page).toContain("•••••");
  expect(page).not.toContain("5.000,00 €");
  expect(page).not.toContain("3.000,00 €");
  expect(page).not.toContain("2.093,12 €");
  expect(page).toContain("-80 %");
  expect(page).toContain("-57,14 %");
  expect(page).toContain('data-credits-totals-change-minor="-400000"');
  expect(page).toContain('data-credits-credit-initial-minor="500000"');
  expect(page).toContain('data-credits-point-change-minor="-100000"');
});
