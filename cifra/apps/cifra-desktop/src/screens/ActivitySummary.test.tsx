import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import { setLocale } from "../lib/i18n";
import { ActivitySummaryPreview } from "./ActivitySummary";
import {
  ACTIVITY_GOLDEN_A,
  ACTIVITY_IN_PERDITA,
  ACTIVITY_VUOTO,
} from "./ActivitySummaryFixtures";

beforeEach(() => {
  setLocale("it");
});

function page(
  data: typeof ACTIVITY_GOLDEN_A,
  privacy = false,
  error: string | null = null,
): string {
  return renderToStaticMarkup(
    <ActivitySummaryPreview data={data} privacy={privacy} error={error} />,
  );
}

test("la pagina mostra titolo, domanda e margine del golden A §15.1", () => {
  const html = page(ACTIVITY_GOLDEN_A);
  expect(html).toContain("Riepilogo");
  expect(html).toContain("Come va l&#x27;attività?");
  expect(html).toContain('data-activity-ready="1"');
  expect(html).toContain('data-activity-revenue-minor="640000"');
  expect(html).toContain('data-activity-costs-minor="230000"');
  expect(html).toContain('data-activity-margin-minor="410000"');
  expect(html).toContain('data-activity-margin-pct="64.06"');
  expect(html).toContain("6.400,00 €");
  expect(html).toContain("2.300,00 €");
  expect(html).toContain("4.100,00 €");
  expect(html).toContain("64,06 %");
  expect(html).toContain("Non è uno strumento di fatturazione elettronica né di conservazione a norma.");
});

test("i delta vs precedente del golden A sono esposti con le percentuali giuste", () => {
  const html = page(ACTIVITY_GOLDEN_A);
  expect(html).toContain("+600,00 €");
  expect(html).toContain("+10,34 %");
  expect(html).toContain("+250,00 €");
  expect(html).toContain("+12,20 %");
  expect(html).toContain("+350,00 €");
  expect(html).toContain("+9,33 %");
  // Punti percentuali sulle frazioni non arrotondate: -0,59, non -0,60.
  expect(html).toContain("-0,59 %");
  expect(html).not.toContain("-0,60 %");
  expect(html).toContain("3.750,00 €");
  expect(html).toContain("64,66 %");
  expect(html).toContain('data-activity-previous-period="02/10/2026 – 31/10/2026"');
});

test("le tavole per categoria riportano quote e importi del golden A", () => {
  const html = page(ACTIVITY_GOLDEN_A);
  expect(html).toContain("Fatturato");
  expect(html).toContain("Materiali");
  expect(html).toContain("Servizi professionali");
  expect(html).toContain('data-activity-category="Materiali"');
  expect(html).toContain('data-activity-category-minor="125000"');
  expect(html).toContain('data-activity-category-share="54.35"');
  expect(html).toContain('data-activity-category-share="45.65"');
  expect(html).toContain("54,35 %");
  expect(html).toContain("45,65 %");
  expect(html).toContain("100,00 %");
});

test("gli incassi attesi del golden A mostrano scaduto, incassato e fatture", () => {
  const html = page(ACTIVITY_GOLDEN_A);
  expect(html).toContain("3.810,00 €");
  expect(html).toContain("1.850,00 €");
  expect(html).toContain("2.400,00 €");
  expect(html).toContain("Già compreso nei ricavi: non si somma.");
  expect(html).toContain("2026-0011");
  expect(html).toContain("Rossi Costruzioni");
  expect(html).toContain("Scaduta (5 giorni di ritardo)");
  expect(html).toContain('data-activity-invoice-status="overdue"');
  expect(html).toContain('data-activity-invoice-days-overdue="5"');
  expect(html).toContain("2026-0012");
  expect(html).toContain("Aperta");
});

test("le scadenze in arrivo del golden A mostrano saldo atteso ed elenco", () => {
  const html = page(ACTIVITY_GOLDEN_A);
  expect(html).toContain("1.960,00 €");
  expect(html).toContain("770,00 €");
  expect(html).toContain("1.190,00 €");
  expect(html).toContain("Canone studio");
  expect(html).toContain("Bolletta studio");
  expect(html).toContain("Scadenza programmata");
  expect(html).toContain("Fattura");
  expect(html).toContain('data-activity-upcoming-date="01/12/2026"');
  expect(html).toContain('data-activity-upcoming-minor="-65000"');
});

test("l'andamento del golden C riporta i sei mesi con totali e media", () => {
  const html = page(ACTIVITY_GOLDEN_A);
  expect(html).toContain("Giugno 2026");
  expect(html).toContain("Novembre 2026");
  expect(html).toContain('data-activity-month="Ottobre 2026"');
  expect(html).toContain('data-activity-month-revenue-minor="580000"');
  expect(html).toContain('data-activity-month-margin-minor="410000"');
  expect(html).toContain("34.000,00 €");
  expect(html).toContain("12.500,00 €");
  expect(html).toContain("21.500,00 €");
  expect(html).toContain("3.583,33 €");
});

test("il mese in perdita del golden D mostra margine negativo e avviso", () => {
  const html = page(ACTIVITY_IN_PERDITA);
  expect(html).toContain("-650,00 €");
  expect(html).toContain("-54,17 %");
  expect(html).toContain("-230,00 %");
  expect(html).toContain("-79,17 %");
  expect(html).toContain("In perdita");
  expect(html).toContain('data-activity-loss="1"');
});

test("lo stato vuoto del golden B dichiara l'assenza di attività", () => {
  const html = page(ACTIVITY_VUOTO);
  expect(html).toContain('data-activity-empty="1"');
  expect(html).toContain("Nessuna attività classificata in questo periodo");
  expect(html).toContain("Nessuna categoria taggata `attività`");
  expect(html).toContain("Nessuna fattura aperta di attività.");
  expect(html).toContain("Nessuna scadenza nei prossimi 30 giorni.");
});

test("la modalità privacy oscura gli importi della pagina", () => {
  const html = page(ACTIVITY_GOLDEN_A, true);
  expect(html).toContain("•••••");
  expect(html).not.toContain("6.400,00 €");
  expect(html).not.toContain("4.100,00 €");
});

test("lo stato d'errore mostra il messaggio con Riprova", () => {
  const html = page(ACTIVITY_GOLDEN_A, false, "archivio bloccato");
  expect(html).toContain("Riepilogo dell&#x27;attività non disponibile: archivio bloccato");
  expect(html).toContain("Riprova");
  expect(html).toContain('data-activity-retry');
});
