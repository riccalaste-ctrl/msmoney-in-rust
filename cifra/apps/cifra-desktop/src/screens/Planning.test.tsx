import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import type { ScreenProps } from "../App";
import { demo } from "../lib/demo";
import { setLocale } from "../lib/i18n";
import { Planning } from "./Planning";

beforeEach(() => {
  setLocale("it");
});

const security = {
  auto_lock_minutes: 5,
  privacy_mode: false,
  password_min_length: 8,
};

function props(privacy = false): ScreenProps {
  return {
    bundle: demo,
    period: demo.periods[0],
    privacy,
    section: "planning",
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

test("la pianificazione espone il Monte Carlo con intervallo di confidenza", () => {
  const page = renderToStaticMarkup(<Planning {...props()} />);
  for (const text of [
    "Monte Carlo",
    "Probabilità di successo",
    "Intervallo 95%",
    "10° percentile",
    "90° percentile",
    "Scenario simulato, non una previsione",
  ]) {
    expect(page).toContain(text);
  }
});

test("la privacy nasconde i risultati Monte Carlo", () => {
  const page = renderToStaticMarkup(<Planning {...props(true)} />);
  expect(page).toContain("Probabilità di successo");
  expect(page).toContain("•••••");
});
