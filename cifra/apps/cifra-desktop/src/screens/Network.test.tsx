import { beforeEach, describe, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";

import { RETE_PIENA } from "./NetworkFixtures";
import { NetworkPreview } from "./Network";
import { setLocale } from "../lib/i18n";

beforeEach(() => {
  setLocale("it");
});

describe("Rete e provider (IMP-4)", () => {
  test("mostra consensi, simboli e registro con i totali del motore", () => {
    const out = renderToStaticMarkup(<NetworkPreview data={RETE_PIENA} />);
    expect(out).toContain('data-network-ready="1"');
    expect(out).toContain('data-network-calls="4"');
    expect(out).toContain('data-network-symbols="3"');
    expect(out).toContain('data-network-blocked="1"');
    expect(out).toContain('data-network-denied="1"');

    // Consensi: quotazioni accese, cambi spenti.
    expect(out).toContain('data-network-consent="quotes"');
    expect(out).toContain('data-network-consent-allowed="1"');
    expect(out).toContain('data-network-consent="fx"');
    // Simboli con stato leggibile.
    expect(out).toContain('data-network-symbol="USDEMO"');
    expect(out).toContain('data-network-symbol-state="richiedibile"');
    expect(out).toContain('data-network-symbol-state="bloccato"');
    // Registro: la chiamata negata resta in tavola.
    expect(out).toContain('data-network-call-outcome="denied"');
    expect(out).toContain("Negata");
    expect(out).toContain("Dimostrativa");
    expect(out).toContain("consenso di rete assente: nessuna richiesta effettuata");
  });

  test("dichiara in pagina che la rete è spenta e cita la policy", () => {
    const out = renderToStaticMarkup(<NetworkPreview data={RETE_PIENA} />);
    expect(out).toContain('data-network-banner="1"');
    expect(out).toContain("La rete è spenta");
    expect(out).toContain("nessuna richiesta parte da questa pagina");
    expect(out).toContain("il consenso vale per scopo");
    expect(out).toContain("1 simboli restano bloccati");
  });

  test("registro vuoto: la pagina lo dice invece di mostrare una tavola vuota", () => {
    const out = renderToStaticMarkup(
      <NetworkPreview
        data={{
          ...RETE_PIENA,
          calls: [],
          empty: true,
          filtered_empty: true,
          totals: {
            calls: 0,
            ok: 0,
            cached: 0,
            denied: 0,
            errors: 0,
            days: 0,
            symbols: 3,
            available: 2,
            blocked: 1,
          },
          first_day: null,
          last_day: null,
        }}
      />,
    );
    expect(out).toContain('data-network-calls-empty="1"');
    expect(out).toContain("Il registro è vuoto");
    expect(out).toContain('data-network-calls="0"');
  });
});
