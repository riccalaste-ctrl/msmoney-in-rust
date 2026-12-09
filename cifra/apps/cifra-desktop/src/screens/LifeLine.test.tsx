import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import { setLocale } from "../lib/i18n";
import { LifeLinePreview } from "./LifeLine";
import {
  LIFELINE_AZZERAMENTO,
  LIFELINE_GOLDEN_A,
  LIFELINE_VUOTO,
} from "./LifeLineFixtures";

beforeEach(() => {
  setLocale("it");
});

function page(
  data: typeof LIFELINE_GOLDEN_A,
  privacy = false,
  error: string | null = null,
): string {
  return renderToStaticMarkup(
    <LifeLinePreview data={data} privacy={privacy} error={error} />,
  );
}

test("la pagina mostra titolo, domanda e finale del golden A §3.1", () => {
  const html = page(LIFELINE_GOLDEN_A);
  expect(html).toContain("Linea della vita");
  expect(html).toContain("Cosa cambierà nei prossimi anni?");
  expect(html).toContain('data-lifeline-ready="1"');
  expect(html).toContain('data-lifeline-final-minor="25783948"');
  expect(html).toContain('data-lifeline-baseline-minor="63323379"');
  expect(html).toContain('data-lifeline-impact-minor="-37539431"');
  expect(html).toContain('data-lifeline-events="4"');
  expect(html).toContain("257.839,48 €");
  expect(html).toContain("633.233,79 €");
  expect(html).toContain("Scenario simulato, non previsione");
});

test("la tabella anno per anno riporta gli anni del golden A §3.1", () => {
  const html = page(LIFELINE_GOLDEN_A);
  const year1 = html.match(/data-lifeline-year="1"[^>]*>/);
  expect(year1).not.toBeNull();
  expect(year1![0]).toContain('data-lifeline-year-calendar="2027"');
  expect(year1![0]).toContain('data-lifeline-year-end-minor="22000000"');
  const year2 = html.match(/data-lifeline-year="2"[^>]*>/);
  expect(year2).not.toBeNull();
  expect(year2![0]).toContain('data-lifeline-year-end-minor="23492000"');
  const year3 = html.match(/data-lifeline-year="3"[^>]*>/);
  expect(year3).not.toBeNull();
  expect(year3![0]).toContain('data-lifeline-year-end-minor="19055920"');
  const year8 = html.match(/data-lifeline-year="8"[^>]*>/);
  expect(year8).not.toBeNull();
  expect(year8![0]).toContain('data-lifeline-year-end-minor="30768312"');
  const year11 = html.match(/data-lifeline-year="11"[^>]*>/);
  expect(year11).not.toBeNull();
  expect(year11![0]).toContain('data-lifeline-year-end-minor="33190676"');
  const year15 = html.match(/data-lifeline-year="15"[^>]*>/);
  expect(year15).not.toBeNull();
  expect(year15![0]).toContain('data-lifeline-year-end-minor="25783948"');
  expect(html).toContain("21.941,90 €");
  expect(html).toContain("42.840,00 €");
});

test("gli eventi del golden A sono elencati con tipo, effetto e importo", () => {
  const html = page(LIFELINE_GOLDEN_A);
  expect(html).toContain("Pensionamento");
  expect(html).toContain("Acquisto casa");
  expect(html).toContain("Nascita figlio");
  expect(html).toContain("Eredità");
  expect(html).toContain('data-lifeline-event-kind="retirement"');
  expect(html).toContain('data-lifeline-event-amount-minor="-3000000"');
  expect(html).toContain('data-lifeline-event-amount-minor="-6000000"');
  expect(html).toContain('data-lifeline-event-amount-minor="600000"');
  expect(html).toContain('data-lifeline-event-amount-minor="4000000"');
  // Anno 2: solo la nascita del figlio; anno 3: figlio + acquisto casa.
  const year2 = html.match(/data-lifeline-year="2"[^>]*>/);
  expect(year2![0]).toContain('data-lifeline-year-events="evento-figlio"');
  const year3 = html.match(/data-lifeline-year="3"[^>]*>/);
  expect(year3![0]).toContain('data-lifeline-year-events="evento-figlio,evento-casa"');
});

test("gli aggiustamenti annui del golden A alimentano gli altri piani", () => {
  const html = page(LIFELINE_GOLDEN_A);
  const adj2 = html.match(/data-lifeline-adjustment-year="2"[^>]*>/);
  expect(adj2).not.toBeNull();
  expect(adj2![0]).toContain('data-lifeline-adjustment-spending-minor="612000"');
  const adj3 = html.match(/data-lifeline-adjustment-year="3"[^>]*>/);
  expect(adj3).not.toBeNull();
  expect(adj3![0]).toContain('data-lifeline-adjustment-capital-minor="-6000000"');
  const adj11 = html.match(/data-lifeline-adjustment-year="11"[^>]*>/);
  expect(adj11).not.toBeNull();
  expect(adj11![0]).toContain('data-lifeline-adjustment-income-minor="-3656983"');
  const adj15 = html.match(/data-lifeline-adjustment-year="15"[^>]*>/);
  expect(adj15).not.toBeNull();
  expect(adj15![0]).toContain('data-lifeline-adjustment-income-minor="-3958436"');
  expect(adj15![0]).toContain('data-lifeline-adjustment-spending-minor="791687"');
});

test("l'azzeramento dichiara lo scoperto e l'anno di esaurimento (mini D)", () => {
  const html = page(LIFELINE_AZZERAMENTO);
  expect(html).toContain('data-lifeline-final-minor="5350495"');
  expect(html).toContain('data-lifeline-depletion-year="1"');
  expect(html).toContain("Azzerato nell&#x27;anno 1");
  const year1 = html.match(/data-lifeline-year="1"[^>]*>/);
  expect(year1).not.toBeNull();
  expect(year1![0]).toContain('data-lifeline-year-end-minor="0"');
  expect(year1![0]).toContain('data-lifeline-year-shortfall-minor="3000000"');
  const year2 = html.match(/data-lifeline-year="2"[^>]*>/);
  expect(year2).not.toBeNull();
  expect(year2![0]).toContain('data-lifeline-year-end-minor="1224000"');
  const year5 = html.match(/data-lifeline-year="5"[^>]*>/);
  expect(year5).not.toBeNull();
  expect(year5![0]).toContain('data-lifeline-year-end-minor="5350495"');
});

test("lo stato vuoto mostra la baseline e il messaggio unico", () => {
  const html = page(LIFELINE_VUOTO);
  expect(html).toContain('data-lifeline-empty="1"');
  expect(html).toContain('data-lifeline-final-minor="63323379"');
  expect(html).toContain('data-lifeline-baseline-minor="63323379"');
  expect(html).toContain('data-lifeline-impact-minor="0"');
  expect(html).toContain("Nessun evento pianificato: la proiezione è la baseline.");
});

test("in Privacy Mode gli importi sono oscurati e la curva è nascosta", () => {
  const html = page(LIFELINE_GOLDEN_A, true);
  expect(html).not.toContain("257.839,48 €");
  expect(html).not.toContain("220.000,00 €");
  expect(html).toContain('data-lifeline-curve-hidden="1"');
  // Le date e i conteggi restano invariati.
  expect(html).toContain('data-lifeline-final-minor="25783948"');
  expect(html).toContain('data-lifeline-events="4"');
});

test("lo stato d'errore mostra il messaggio e Riprova", () => {
  const html = page(LIFELINE_GOLDEN_A, false, "archivio bloccato");
  expect(html).toContain("Linea della vita non disponibile: archivio bloccato");
  expect(html).toContain("Riprova");
  expect(html).toContain("data-lifeline-retry");
});
