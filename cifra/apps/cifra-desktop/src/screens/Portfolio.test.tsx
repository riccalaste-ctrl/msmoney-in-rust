import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import type { ScreenProps } from "../App";
import type { DemoBundle } from "../bindings.specta";
import { demo } from "../lib/demo";
import { setLocale } from "../lib/i18n";
import { Portfolio } from "./Portfolio";

beforeEach(() => {
  setLocale("it");
});

const security = {
  auto_lock_minutes: 5,
  privacy_mode: false,
  password_min_length: 8,
};

function props(bundle: DemoBundle = demo, privacy = false): ScreenProps {
  return {
    bundle,
    period: bundle.periods[0],
    privacy,
    section: "positions",
    onNavigate: () => {},
    onOpenLedger: () => {},
    theme: "light",
    density: "comfortable",
    onTheme: () => {},
    onDensity: () => {},
    onPrivacy: () => {},
    onBundle: () => {},
    security,
    onSecurity: () => {},
    onLock: () => {},
    locale: "it",
    onLocale: () => {},
  };
}

test("la sezione posizioni espone la serie storica di mercato", () => {
  const positions = { ...props(), section: "positions" as const };
  const page = renderToStaticMarkup(<Portfolio {...positions} />);
  expect(page).toContain("Serie storica di mercato");
  expect(page).toContain("Consento la richiesta a Yahoo Finance per questo simbolo.");
  expect(page).toContain("Cache locale in app-data con TTL di 15 minuti");
  expect(page).toContain("Storico Yahoo per lo strumento");
  expect(page).toContain("Scarica storico");
  expect(page).toContain("I prezzi manuali o CSV alla stessa data restano prioritari");
});

test("la sezione dedicata espone la bond ladder secondo Ongaro", () => {
  const ladder = { ...props(), section: "ladder" as const };
  const page = renderToStaticMarkup(<Portfolio {...ladder} />);
  expect(page).toContain("Bond ladder · metodo Ongaro");
  expect(page).toContain("Bond ladder automatica");
  expect(page).toContain("Verifica la scala esistente");
  expect(page).toContain("Titoli della scala");
  expect(page).toContain("Aggiungi titolo");
  expect(page).toContain("Calcola scala");
});

test("la serie storica mostra fonte e aggiornamento anche in inglese", () => {
  setLocale("en");
  const positions = { ...props(), section: "positions" as const };
  const page = renderToStaticMarkup(<Portfolio {...positions} />);
  expect(page).toContain("Market price history");
  expect(page).toContain("Yahoo Finance · public data, no personal data sent");
  expect(page).toContain("Load series");
});

