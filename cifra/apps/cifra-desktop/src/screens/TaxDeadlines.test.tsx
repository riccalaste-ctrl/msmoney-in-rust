import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "bun:test";
import { TaxDeadlinesPreview } from "./TaxDeadlines";
import { SCADENZE_FISCALI } from "./TaxDeadlinesFixtures";

function html(): string {
  return renderToStaticMarkup(<TaxDeadlinesPreview data={SCADENZE_FISCALI} />);
}

describe("Scadenze fiscali (FIS-6)", () => {
  it("mostra sei date in ordine, con la prossima in evidenza", () => {
    const out = html();
    expect(out).toContain('data-tax-deadlines-rows="6"');
    expect(out).toContain('data-tax-deadlines-future="1"');
    expect(out).toContain('data-tax-deadlines-past="5"');
    expect(out).toContain('data-tax-deadlines-next="imu-saldo"');
    expect(out).toContain("16/12/2026");
    expect(out).toContain("IMU 2026, seconda rata");
    expect(out).toContain("tra 6 giorni");
    expect(out).toContain("passata da 177 giorni");
    expect(out).toContain('data-tax-deadline-state="past"');
    expect(out).toContain('data-tax-deadline-state="future"');
  });

  it("ogni riga porta la fonte e la pagina non calcola importi", () => {
    const out = html();
    expect(out).toContain("Scadenzario dell&#x27;Agenzia delle Entrate");
    expect(out).toContain("non versa nulla e non calcola");
    expect(out).toContain("Non verificato su fonte ufficiale");
    expect(out).toContain("Calendario 2026");
  });
});
