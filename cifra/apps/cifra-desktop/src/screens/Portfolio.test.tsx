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
    section: "allocation",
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

test("l'allocazione espone classe, area, settore, valuta, HHI e TER", () => {
  const page = renderToStaticMarkup(<Portfolio {...props()} />);
  for (const text of [
    "Concentrazione e costi",
    "HHI",
    "Numero effettivo di posizioni",
    "TER ponderato",
    "Copertura TER",
    "Per classe",
    "Per area",
    "Per settore",
    "Per valuta",
    "Nord America",
    "Europa",
    "Italia",
    "Tecnologia",
    "Governativo",
    "Look-through",
    "Azioni",
    "Obbligazioni",
  ]) {
    expect(page).toContain(text);
  }
  expect(page).toContain("la composizione dei fondi usa le quote dichiarate");
});

test("i dati mancanti sono elencati e non diventano una stima", () => {
  const bundle = structuredClone(demo);
  bundle.portfolio.missing_metadata = ["ETF globale azionario · area geografica"];
  const page = renderToStaticMarkup(<Portfolio {...props(bundle)} />);
  expect(page).toContain("Dati mancanti:");
  expect(page).toContain("ETF globale azionario · area geografica");
});

test("la privacy nasconde pesi e costi ma non le dimensioni", () => {
  const page = renderToStaticMarkup(<Portfolio {...props(demo, true)} />);
  expect(page).toContain("Per area");
  expect(page).toContain("•••••");
  expect(page).toContain("Nord America");
});
