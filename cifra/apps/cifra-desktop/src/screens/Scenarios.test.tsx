import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import { setLocale } from "../lib/i18n";
import { ScenariosPreview } from "./Scenarios";
import {
  SCENARIO_CROLLO,
  SCENARIO_GOLDEN_A,
  SCENARIO_VUOTO,
} from "./ScenariosFixtures";

beforeEach(() => {
  setLocale("it");
});

function page(
  data: typeof SCENARIO_GOLDEN_A,
  privacy = false,
  error: string | null = null,
): string {
  return renderToStaticMarkup(
    <ScenariosPreview data={data} privacy={privacy} error={error} />,
  );
}

test("la pagina mostra titolo, domanda e finali del golden A §3.1", () => {
  const html = page(SCENARIO_GOLDEN_A);
  expect(html).toContain("Scenari &quot;e se…&quot;");
  expect(html).toContain("Cosa succede se va storto?");
  expect(html).toContain('data-scenarios-ready="1"');
  expect(html).toContain('data-scenarios-a="Piano"');
  expect(html).toContain('data-scenarios-b="Tre shock"');
  expect(html).toContain('data-scenarios-final-minor="12715389"');
  expect(html).toContain('data-scenarios-impact-minor="-13068559"');
  expect(html).toContain("127.153,89 €");
  expect(html).toContain("257.839,48 €");
  expect(html).toContain("70.604,04 €");
  expect(html).toContain("Scenario simulato, non previsione.");
});

test("la tabella anno per anno confronta piano e scenario del golden A §3.1", () => {
  const html = page(SCENARIO_GOLDEN_A);
  const year5 = html.match(/data-scenarios-year="5"[^>]*>/);
  expect(year5).not.toBeNull();
  expect(year5![0]).toContain('data-scenarios-year-calendar="2031"');
  expect(year5![0]).toContain('data-scenarios-year-a-minor="21922535"');
  expect(year5![0]).toContain('data-scenarios-year-b-minor="20651120"');
  expect(year5![0]).toContain('data-scenarios-year-diff-minor="-1271415"');
  const year6 = html.match(/data-scenarios-year="6"[^>]*>/);
  expect(year6![0]).toContain('data-scenarios-year-b-minor="16336184"');
  expect(year6![0]).toContain('data-scenarios-year-shocks="shock-perdita-reddito,shock-crollo,shock-inflazione"');
  const year8 = html.match(/data-scenarios-year="8"[^>]*>/);
  expect(year8![0]).toContain('data-scenarios-year-b-minor="23874713"');
  const year15 = html.match(/data-scenarios-year="15"[^>]*>/);
  expect(year15![0]).toContain('data-scenarios-year-b-minor="12715389"');
  expect(year15![0]).toContain('data-scenarios-year-diff-minor="-13068559"');
  expect(html).toContain("206.511,20 €");
  expect(html).toContain("163.361,84 €");
});

test("la decomposizione del golden A mostra i tre shock e l'interazione", () => {
  const html = page(SCENARIO_GOLDEN_A);
  expect(html).toContain("Perdita di reddito (anno 5)");
  expect(html).toContain("Crollo dei mercati (anno 6)");
  expect(html).toContain("Inflazione alta (anno 1)");
  const first = html.match(/data-scenarios-decomposition="shock-perdita-reddito"[^>]*>/);
  expect(first).not.toBeNull();
  expect(first![0]).toContain('data-scenarios-decomposition-impact-minor="-6234035"');
  const second = html.match(/data-scenarios-decomposition="shock-crollo"[^>]*>/);
  expect(second![0]).toContain('data-scenarios-decomposition-impact-minor="-3375934"');
  expect(html).toContain('data-scenarios-decomposition-interaction="2"');
  expect(html).toContain('data-scenarios-first-below="5"');
  expect(html).toContain("Anno 5");
});

test("il crollo del golden B §3.2 confronta piano e scenario senza eventi", () => {
  const html = page(SCENARIO_CROLLO);
  expect(html).toContain('data-scenarios-b="Crollo dei mercati"');
  expect(html).toContain('data-scenarios-final-minor="55307847"');
  expect(html).toContain('data-scenarios-impact-minor="-8015532"');
  expect(html).toContain("553.078,47 €");
  expect(html).toContain("410.945,45 €");
  const year5 = html.match(/data-scenarios-year="5"[^>]*>/);
  expect(year5![0]).toContain('data-scenarios-year-a-minor="31087383"');
  expect(year5![0]).toContain('data-scenarios-year-b-minor="22494557"');
  const year7 = html.match(/data-scenarios-year="7"[^>]*>/);
  expect(year7![0]).toContain('data-scenarios-year-b-minor="30496530"');
});

test("il confronto Monte Carlo appaiato mostra le due corse con lo stesso seme", () => {
  const withMc = {
    ...SCENARIO_GOLDEN_A,
    monte_carlo: {
      run_a: {
        success_probability: "100,0%",
        success_probability_value: 1,
        success_rate_ci95_low: "100,0%",
        success_rate_ci95_high: "100,0%",
        p50_final: { minor: 19157853, currency: "EUR", text: "191.578,53 €" },
        p50_final_nominal: { minor: 25783961, currency: "EUR", text: "257.839,61 €" },
        median_depletion_age: null,
        inflation_percent: "2",
      },
      run_b: {
        success_probability: "100,0%",
        success_probability_value: 1,
        success_rate_ci95_low: "100,0%",
        success_rate_ci95_high: "100,0%",
        p50_final: { minor: 7060404, currency: "EUR", text: "70.604,04 €" },
        p50_final_nominal: { minor: 12715381, currency: "EUR", text: "127.153,81 €" },
        median_depletion_age: null,
        inflation_percent: "4",
      },
      delta_success_probability: 0,
      delta_p50_final_nominal: { minor: -13068580, currency: "EUR", text: "-130.685,80 €" },
      scenarios: 50,
      seed: 7,
      mc_years: 15,
      plan_horizon_years: 15,
    },
  };
  const html = page(withMc);
  expect(html).toContain('data-scenarios-mc="1"');
  expect(html).toContain('data-scenarios-mc-seed="7"');
  expect(html).toContain("257.839,61 €");
  expect(html).toContain("127.153,81 €");
  expect(html).toContain("stesso seme (7)");
});

test("lo stato vuoto mostra il piano e il messaggio unico", () => {
  const html = page(SCENARIO_VUOTO);
  expect(html).toContain('data-scenarios-empty="1"');
  expect(html).toContain('data-scenarios-final-minor="63323379"');
  expect(html).toContain('data-scenarios-impact-minor="0"');
  expect(html).toContain('data-scenarios-saved-count="0"');
  expect(html).toContain("Nessuno scenario salvato: usa un modello o il costruttore.");
});

test("il costruttore offre i sei tipi di shock e i modelli predefiniti", () => {
  const html = page(SCENARIO_GOLDEN_A);
  expect(html).toContain("Perdita di reddito");
  expect(html).toContain("Spesa in più");
  expect(html).toContain("Imprevisto una tantum");
  expect(html).toContain("Crollo dei mercati");
  expect(html).toContain("Inflazione alta");
  expect(html).toContain("Rendimento ridotto");
  expect(html).toContain("Confronta");
  expect(html).toContain("Salva");
  expect(html).toContain("Elimina");
  expect(html).toContain("Ripristina");
  expect(html).toContain("Aggiungi shock");
});

test("in Privacy Mode gli importi sono oscurati e le curve sono nascoste", () => {
  const html = page(SCENARIO_GOLDEN_A, true);
  expect(html).not.toContain("127.153,89 €");
  expect(html).not.toContain("257.839,48 €");
  expect(html).toContain('data-scenarios-curve-hidden="1"');
  // I conteggi e gli identificativi restano invariati.
  expect(html).toContain('data-scenarios-final-minor="12715389"');
  expect(html).toContain('data-scenarios-first-below="5"');
});

test("lo stato d'errore mostra il messaggio e Riprova", () => {
  const html = page(SCENARIO_GOLDEN_A, false, "archivio bloccato");
  expect(html).toContain("Scenari non disponibili: archivio bloccato");
  expect(html).toContain("Riprova");
  expect(html).toContain("data-scenarios-retry");
});
