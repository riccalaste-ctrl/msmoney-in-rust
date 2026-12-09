import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import type { DemoBundle } from "../bindings.specta";
import { demo } from "../lib/demo";
import { setLocale } from "../lib/i18n";
import { BondLadder } from "./BondLadder";

beforeEach(() => {
  setLocale("it");
});

function withExpenses(annualMinor: number): DemoBundle {
  return {
    ...demo,
    planning: {
      ...demo.planning,
      annual_expenses: { ...demo.planning.annual_expenses, minor: annualMinor },
    },
  };
}

test("la schermata principale parte dalle spese reali del vault", () => {
  const page = renderToStaticMarkup(
    <BondLadder
      bundle={demo}
      period={demo.periods[0]}
      privacy={false}
      onNavigate={() => {}}
      onOpenLedger={() => {}}
      theme="light"
      density="comfortable"
      onTheme={() => {}}
      onDensity={() => {}}
      onPrivacy={() => {}}
      onBundle={() => {}}
      security={{
        auto_lock_minutes: 5,
        privacy_mode: false,
        password_min_length: 8,
      }}
      onSecurity={() => {}}
      onLock={() => {}}
      locale="it"
      onLocale={() => {}}
    />,
  );
  expect(page).toContain("Bond ladder automatica");
  expect(page).toContain("Spese annue da coprire");
  expect(page).toContain("Base reale:");
  expect(page).toContain(demo.planning.annual_expenses.text);
  expect(page).toContain("Costruisci e salva scala");
});

test("un vault senza spese non produce una tabella finta", () => {
  const page = renderToStaticMarkup(
    <BondLadder
      bundle={withExpenses(0)}
      period={demo.periods[0]}
      privacy={false}
      onNavigate={() => {}}
      onOpenLedger={() => {}}
      theme="light"
      density="comfortable"
      onTheme={() => {}}
      onDensity={() => {}}
      onPrivacy={() => {}}
      onBundle={() => {}}
      security={{
        auto_lock_minutes: 5,
        privacy_mode: false,
        password_min_length: 8,
      }}
      onSecurity={() => {}}
      onLock={() => {}}
      locale="it"
      onLocale={() => {}}
    />,
  );
  expect(page).toContain("non ha spese utilizzabili");
  expect(page).not.toContain("Copertura delle spese");
});
