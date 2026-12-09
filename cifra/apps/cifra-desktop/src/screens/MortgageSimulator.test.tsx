import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import { setLocale } from "../lib/i18n";
import { MortgageSimulatorPreview } from "./MortgageSimulator";
import {
  MORTGAGE_FORM_GOLDEN_A,
  MORTGAGE_FORM_SURROGA,
  MORTGAGE_FORM_VUOTO,
  MORTGAGE_GOLDEN_A,
  MORTGAGE_SURROGA,
  MORTGAGE_VUOTO,
} from "./MortgageSimulatorFixtures";

beforeEach(() => {
  setLocale("it");
});

function page(
  data: typeof MORTGAGE_GOLDEN_A,
  privacy = false,
  error: string | null = null,
): string {
  return renderToStaticMarkup(
    <MortgageSimulatorPreview
      data={data}
      form={MORTGAGE_FORM_GOLDEN_A}
      privacy={privacy}
      error={error}
    />,
  );
}

test("il confronto mostra titolo, domanda e scenari del golden A §3.1", () => {
  const html = page(MORTGAGE_GOLDEN_A);
  expect(html).toContain("Mutui e debiti: simulatore");
  expect(html).toContain("Conviene estinguere, surrogare o investire?");
  expect(html).toContain('data-mortgage-simulator-ready="1"');
  expect(html).toContain('data-mortgage-simulator-scenarios="4"');
  expect(html).toContain('data-mortgage-simulator-loan="Mutuo casa"');
  expect(html).toContain("166.724,03 €");
  expect(html).toContain("52.817,23 €");
  expect(html).toContain("14.034,32 €");
  expect(html).toContain("12.555,79 €");
  expect(html).toContain("21.039,50 €");
});

test("il golden A dichiara estinzione, surroga e pareggio con i valori del motore", () => {
  const html = page(MORTGAGE_GOLDEN_A);
  const partial = html.match(/data-mortgage-scenario="partial"[^>]*>/);
  expect(partial).not.toBeNull();
  expect(partial![0]).toContain('data-mortgage-scenario-months="183"');
  expect(partial![0]).toContain('data-mortgage-scenario-saving-minor="1403432"');
  expect(partial![0]).toContain('data-mortgage-scenario-months-saved="33"');
  const full = html.match(/data-mortgage-scenario="full"[^>]*>/);
  expect(full).not.toBeNull();
  expect(full![0]).toContain('data-mortgage-scenario-saving-minor="5281723"');
  const sub = html.match(/data-mortgage-scenario="subrogation"[^>]*>/);
  expect(sub).not.toBeNull();
  expect(sub![0]).toContain('data-mortgage-scenario-payment-minor="95132"');
  expect(sub![0]).toContain('data-mortgage-scenario-saving-minor="1255579"');
  expect(sub![0]).toContain('data-mortgage-scenario-breakeven-month="24"');
  expect(html).toContain('data-mortgage-invest="1"');
  expect(html).toContain('data-mortgage-invest-outcome="investire"');
  expect(html).toContain('data-mortgage-invest-future-minor="4103950"');
  expect(html).toContain('data-mortgage-invest-gain-minor="2103950"');
  expect(html).toContain('data-mortgage-simulator-best-kind="full"');
  expect(html).toContain('data-mortgage-simulator-best-saving-minor="5281723"');
});

test("il piano residuo dichiara la rata 24 e le rate pagate", () => {
  const html = page(MORTGAGE_GOLDEN_A);
  expect(html).toContain('data-mortgage-installment="24"');
  expect(html).toContain('data-mortgage-installment-balance-minor="16672403"');
  expect(html).toContain('data-mortgage-installment-paid="1"');
  expect(html).toContain('data-mortgage-installment="25"');
  expect(html).toContain('data-mortgage-installment-paid="0"');
  expect(html).toContain("179.463,61 €");
});

test("la surroga a durata lunga risparmia meno della durata più corta", () => {
  const html = renderToStaticMarkup(
    <MortgageSimulatorPreview
      data={MORTGAGE_SURROGA}
      form={MORTGAGE_FORM_SURROGA}
      privacy={false}
    />,
  );
  const sub = html.match(/data-mortgage-scenario="subrogation"[^>]*>/);
  expect(sub).not.toBeNull();
  expect(sub![0]).toContain('data-mortgage-scenario-payment-minor="87538"');
  expect(sub![0]).toContain('data-mortgage-scenario-saving-minor="795138"');
  expect(sub![0]).toContain('data-mortgage-scenario-breakeven-month="11"');
  expect(html).toContain("7.951,38 €");
});

test("l'archivio vuoto mostra la nota e non inventa valori", () => {
  const html = renderToStaticMarkup(
    <MortgageSimulatorPreview
      data={MORTGAGE_VUOTO}
      form={MORTGAGE_FORM_VUOTO}
      privacy={false}
    />,
  );
  expect(html).toContain('data-mortgage-simulator-empty="1"');
  expect(html).toContain('data-mortgage-simulator-scenarios="0"');
  expect(html).toContain("Nessun debito da confrontare");
});

test("la modalità privacy oscura gli importi della tabella", () => {
  const html = page(MORTGAGE_GOLDEN_A, true);
  expect(html).not.toContain("166.724,03 €");
  expect(html).toContain('data-mortgage-scenario="partial"');
  expect(html).toContain('data-mortgage-scenario-saving-minor="1403432"');
});

test("l'errore mostra il messaggio con Riprova", () => {
  const html = page(MORTGAGE_GOLDEN_A, false, "rete non disponibile");
  expect(html).toContain("Simulatore mutui non disponibile: rete non disponibile");
  expect(html).toContain('data-mortgage-simulator-retry');
});
