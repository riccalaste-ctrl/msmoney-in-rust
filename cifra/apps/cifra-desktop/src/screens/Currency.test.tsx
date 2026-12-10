import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it } from "bun:test";
import { setLocale } from "../lib/i18n";
import { CurrencyPreview } from "./Currency";
import { CAMBI_PIENO } from "./CurrencyFixtures";

beforeEach(() => {
  setLocale("it");
});

function html(data = CAMBI_PIENO): string {
  return renderToStaticMarkup(<CurrencyPreview data={data} />);
}

describe("Valute e cambi (IMP-3)", () => {
  it("mostra posizioni, conversione ed effetto cambio separato dal rendimento", () => {
    const out = html();
    expect(out).toContain('data-currency-ready="1"');
    expect(out).toContain('data-currency-base="EUR"');
    expect(out).toContain('data-currency-rate-year="2025"');
    expect(out).toContain('data-currency-rows="4"');
    expect(out).toContain('data-currency-foreign-share="78,02 %"');
    expect(out).toContain('data-currency-covered-share="100,00 %"');
    expect(out).toContain('data-currency-weighted-fx="15,41 %"');
    // Le tre colonne del rendimento restano distinte.
    expect(out).toContain("Resa in valuta");
    expect(out).toContain("Resa in EUR");
    expect(out).toContain("Effetto cambio");
    expect(out).toContain('data-currency-row="ETF Mondo"');
    expect(out).toContain('data-currency-row-fx="-1,81 %"');
    expect(out).toContain('data-currency-row-effect="23,27 %"');
    // La liquidità non ha un effetto cambio inventato.
    expect(out).toContain("senza costo");
    // Le valute estere hanno la loro riga di esposizione con 1 e 5 anni.
    expect(out).toContain('data-currency-exposure="USD"');
    expect(out).toContain('data-currency-exposure="CHF"');
    expect(out).toContain("-4,21 %");
    expect(out).toContain("14,25 %");
    expect(out).toContain('data-currency-chart="1"');
  });

  it("dichiara che i tassi sono incorporati e cita fonte e licenza", () => {
    const out = html();
    expect(out).toContain('data-currency-banner="1"');
    expect(out).toContain("non un download live");
    expect(out).toContain("non usa la rete");
    expect(out).toContain("Eurostat");
    expect(out).toContain('data-currency-source-url="');
    expect(out).toContain("eurostat");
    expect(out).toContain("CC BY 4.0");
    expect(out).toContain('data-currency-missing-line="');
    expect(out).toContain("2026");
    expect(out).toContain("non sommato a mano");
  });

  it("senza posizioni estere dichiara che non c'è cambio da misurare", () => {
    const out = renderToStaticMarkup(
      <CurrencyPreview
        data={{
          ...CAMBI_PIENO,
          rows: [],
          exposures: [],
          series: [],
          foreign_share: "0,00 %",
          covered_share: "0,00 %",
          weighted_fx_effect: null,
        }}
      />,
    );
    expect(out).toContain('data-currency-rows="0"');
    expect(out).toContain('data-currency-empty="1"');
    expect(out).toContain("cambio da misurare");
    expect(out).not.toContain('data-currency-chart="1"');
    expect(out).not.toContain("NaN");
  });
});
