import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import type { ScreenProps } from "../App";
import type { DemoBundle } from "../bindings.specta";
import { demo } from "../lib/demo";
import { setLocale } from "../lib/i18n";
import { Wealth, WealthPreview } from "./Wealth";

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
    section: "summary",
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

test("lo stato patrimoniale è un rendiconto con attività, passività e totale", () => {
  const page = renderToStaticMarkup(<Wealth {...props()} />);
  expect(page).toContain("Stato patrimoniale");
  expect(page).toContain("Quanto valgo, e di cosa sono fatto?");
  expect(page).toContain("Totale attività");
  expect(page).toContain("Patrimonio netto");
  expect(page).toContain("Macchina del tempo");
  expect(page).toContain('aria-label="Data dello stato patrimoniale"');
  expect(page).toContain("Nominale");
  expect(page).toContain("Reale (euro di oggi)");
  expect(page).toContain("Indice prezzi IT");
  expect(page).toContain("Tabella dei valori del patrimonio");
  expect(page).toContain("Valori del patrimonio nel tempo");
  expect(page).toContain("Tabella della composizione");
  expect(page).toContain("Voce");
  expect(page).toContain("Quota");
  expect(page).toContain("ed-total");
  expect(page.match(/<tr/g)?.length ?? 0).toBeGreaterThanOrEqual(24);
});

test("le voci patrimoniali usano le valutazioni datate, incluso il TFR", () => {
  const page = renderToStaticMarkup(<Wealth {...props()} section="assets" />);
  expect(page).toContain("Casa di proprietà");
  expect(page).toContain("Auto familiare");
  expect(page).toContain("TFR maturato");
  expect(page).toContain("Immobile");
  expect(page).toContain("Veicolo");
  expect(page).toContain("TFR");
  expect(page).toContain("Valutazioni al 30/11/2026");
});

test("senza indice prezzi i valori reali restano nascosti", () => {
  const bundle = structuredClone(demo);
  bundle.wealth.inflation = null;
  for (const point of bundle.wealth.history) point.real_net = null;
  const page = renderToStaticMarkup(<Wealth {...props(bundle)} />);
  expect(page).toContain("Indice dei prezzi non disponibile: i valori reali restano nascosti.");
  expect(page).not.toContain("Indice prezzi IT");
  expect(page).toContain("—");
});

test("la privacy nasconde importi e valori reali ma non le etichette", () => {
  const page = renderToStaticMarkup(<Wealth {...props(demo, true)} />);
  expect(page).toContain("Reale (euro di oggi)");
  expect(page).toContain("•••••");
  expect(page).not.toContain("3.200,00");
});

test("senza attività né passività la pagina dichiara il vuoto invece di elencare zeri", () => {
  const wealth = structuredClone(demo.wealth);
  const zero = { minor: 0, currency: "EUR", text: "0,00 €" };
  wealth.net_worth = {
    ...wealth.net_worth,
    liquid: zero,
    invested: zero,
    other_assets: zero,
    assets: zero,
    liabilities: zero,
    net: zero,
  };
  wealth.history = wealth.history.map((point) => ({
    ...point,
    net: zero,
    real_net: zero,
    liquid: zero,
    invested: zero,
    other_assets: zero,
    assets: zero,
    liabilities: zero,
  }));
  const page = renderToStaticMarkup(<WealthPreview wealth={wealth} />);
  expect(page).toContain('data-wealth-empty="1"');
  expect(page).toContain("Nessuna attività né passività alla data scelta: il patrimonio netto è zero.");
  expect(page).not.toContain("Totale attività");
  expect(page).toContain("Nessun dato");
});
