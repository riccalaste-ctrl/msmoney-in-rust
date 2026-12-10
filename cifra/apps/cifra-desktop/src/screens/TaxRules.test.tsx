import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "bun:test";
import { TaxRulesPreview } from "./TaxRules";
import { REGOLE_IN_VIGORE } from "./TaxRulesFixtures";

function html(): string {
  return renderToStaticMarkup(<TaxRulesPreview data={REGOLE_IN_VIGORE} />);
}

describe("Regole in vigore (FIS-7)", () => {
  it("mostra quattro aree con la fonte accanto a ogni numero", () => {
    const out = html();
    expect(out).toContain('data-tax-rules-total="10"');
    expect(out).toContain('data-tax-rules-groups="4"');
    expect(out).toContain('data-tax-rules-years="2025,2026"');
    expect(out).toContain('data-tax-rules-group="irpef"');
    expect(out).toContain('data-tax-rules-group="capital_gains"');
    expect(out).toContain('data-tax-rules-group="deductions"');
    expect(out).toContain('data-tax-rules-group="crypto"');
    expect(out).toContain("33%");
    expect(out).toContain("13.700");
    expect(out).toMatch(/Fonte consultata il 30\/12\/2025|fonte consultata il 30\/12\/2025/);
  });

  it("dichiara la regola e le lacune: nessuna imposta calcolata qui", () => {
    const out = html();
    expect(out).toContain("non sostituisce il commercialista");
    expect(out).toContain("non verificate");
    expect(out).toContain("solo dove la regola è verificata");
    expect(out).toContain('data-tax-rules-count="1"');
  });
});
