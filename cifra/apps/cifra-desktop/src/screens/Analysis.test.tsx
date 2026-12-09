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
  expect(page).toContain("Rendiconto periodico MiFID");
  expect(page).toContain("Rendimento lordo (MWRR)");
  expect(page).toContain("Rendimento netto (MWRR)");
  expect(page).toContain("TWR");
  expect(page).toContain("XIRR netto di controllo");
  expect(page).toContain("Giacenza media");
  expect(page).toContain("Media ponderata per i flussi");
  expect(page).toContain("Anno 2026");
  expect(page).toContain("Dettaglio trimestrale del rendiconto MiFID");
  expect(page).toContain("Flusso netto del periodo");
  expect(page).toContain("Imposte escluse");
});

test("le tabelle alternative rispettano la Privacy Mode", () => {
  const page = renderToStaticMarkup(<Analysis {...props(demo, true)} />);
  expect(page).toContain("Tabella delle spese per categoria");
  expect(page).toContain("•••••");
});
