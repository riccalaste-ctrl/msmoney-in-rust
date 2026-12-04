import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import type { ScreenProps } from "../App";
import type { DemoBundle } from "../bindings.specta";
import { demo } from "../lib/demo";
import { setLocale } from "../lib/i18n";
import { Analysis } from "./Analysis";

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
    section: "analysis",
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

test("ogni grafico dell'Analisi ha la sua tabella alternativa", () => {
  const page = renderToStaticMarkup(<Analysis {...props()} />);
  expect(page).toContain("Categorie principali");
  expect(page).toContain("Tabella delle spese per categoria");
  expect(page).toContain('aria-label="Tabella delle spese per categoria"');
  expect(page).toContain("Tabella di entrate e uscite mensili");
  expect(page).toContain('aria-label="Tabella di entrate e uscite mensili"');
  expect(page).toContain("Categoria");
  expect(page).toContain("Importo");
});

test("le tabelle alternative rispettano la Privacy Mode", () => {
  const page = renderToStaticMarkup(<Analysis {...props(demo, true)} />);
  expect(page).toContain("Tabella delle spese per categoria");
  expect(page).toContain("•••••");
});
