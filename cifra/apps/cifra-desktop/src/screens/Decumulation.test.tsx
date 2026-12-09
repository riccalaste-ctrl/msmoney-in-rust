import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import { setLocale } from "../lib/i18n";
import { DecumulationPreview } from "./Decumulation";
import {
  DECUMULATION_DEPLETION,
  DECUMULATION_EMPTY,
  DECUMULATION_FORM_GOLDEN_A,
  DECUMULATION_GOLDEN_A,
} from "./DecumulationFixtures";

beforeEach(() => {
  setLocale("it");
});

function page(
  data: typeof DECUMULATION_GOLDEN_A,
  privacy = false,
  error: string | null = null,
): string {
  return renderToStaticMarkup(
    <DecumulationPreview
      data={data}
      form={DECUMULATION_FORM_GOLDEN_A}
      privacy={privacy}
      error={error}
    />,
  );
}

test("il piano mostra titolo, domanda e totali del golden A §3.1", () => {
  const html = page(DECUMULATION_GOLDEN_A);
  expect(html).toContain("Decumulo e pensione");
  expect(html).toContain("Come trasformo il patrimonio in reddito?");
  expect(html).toContain('data-decumulation-ready="1"');
  expect(html).toContain('data-decumulation-years="30"');
  expect(html).toContain('data-decumulation-final-minor="44516388"');
  expect(html).toContain('data-decumulation-depletion-year=""');
  expect(html).toContain("445.163,88 €");
  expect(html).toContain("876.270,49 €");
  expect(html).toContain("636.552,70 €");
  expect(html).toContain("239.717,79 €");
  expect(html).toContain("Nessun esaurimento nell&#x27;orizzonte");
});

test("il golden A dichiara anno 1, anno 6 e anno 30 con i valori del motore", () => {
  const html = page(DECUMULATION_GOLDEN_A);
  expect(html).toContain('data-decumulation-year="1"');
  expect(html).toContain('data-decumulation-year-end-minor="29040000"');
  expect(html).toContain('data-decumulation-year="6"');
  expect(html).toContain('data-decumulation-year-end-minor="24918003"');
  expect(html).toContain('data-decumulation-year="30"');
  expect(html).toContain('data-decumulation-year-end-minor="44516388"');
  expect(html).toContain('data-decumulation-year-guardrail="alto"');
  expect(html).toContain("21.600,00 €");
  expect(html).toContain("19.873,45 €");
});

test("la rendita è confrontata con il prelievo sullo stesso orizzonte", () => {
  const html = page(DECUMULATION_GOLDEN_A);
  expect(html).toContain('data-decumulation-annuity="1"');
  expect(html).toContain('data-decumulation-annuity-annual-minor="1500000"');
  expect(html).toContain('data-decumulation-annuity-years="30"');
  expect(html).toContain("15.000,00 €");
  expect(html).toContain("7.990,59 €");
});

test("l'esaurimento dichiara anno 10 e scoperto anno per anno", () => {
  const html = page(DECUMULATION_DEPLETION);
  expect(html).toContain('data-decumulation-depletion-year="10"');
  expect(html).toContain('data-decumulation-year="10"');
  expect(html).toContain('data-decumulation-year-end-minor="0"');
  expect(html).toContain('data-decumulation-year-shortfall-minor="1434113"');
  expect(html).toContain('data-decumulation-year="11"');
  expect(html).toContain('data-decumulation-year-shortfall-minor="2925587"');
  expect(html).toContain("Capitale esaurito nell&#x27;anno 10");
});

test("il capitale vuoto mostra la nota e non inventa valori", () => {
  const html = page(DECUMULATION_EMPTY);
  expect(html).toContain('data-decumulation-empty="1"');
  expect(html).toContain('data-decumulation-empty-note="1"');
  expect(html).toContain('data-decumulation-final-minor="0"');
  expect(html).toContain('data-decumulation-depletion-year="1"');
  expect(html).toContain("Capitale iniziale zero");
});

test("la Modalità privacy oscura gli importi anche in tabella e curva", () => {
  const html = page(DECUMULATION_GOLDEN_A, true);
  expect(html).not.toContain("290.400,00 €");
  expect(html).not.toContain("445.163,88 €");
  expect(html).toContain("•••••");
  expect(html).toContain('data-decumulation-curve-hidden="1"');
  expect(html).toContain("Curva nascosta in Modalità privacy.");
});

test("l'errore mostra il messaggio e il bottone Riprova", () => {
  const html = page(DECUMULATION_GOLDEN_A, false, "motore non disponibile");
  expect(html).toContain("Piano di decumulo non disponibile: motore non disponibile");
  expect(html).toContain("data-decumulation-retry");
});
