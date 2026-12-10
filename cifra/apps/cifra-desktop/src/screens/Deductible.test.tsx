import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "bun:test";
import { DeductiblePreview } from "./Deductible";
import { DEDUCIBILI_PIENO, DEDUCIBILI_VUOTO } from "./DeductibleFixtures";

function html(data = DEDUCIBILI_PIENO): string {
  return renderToStaticMarkup(<DeductiblePreview data={data} />);
}

describe("Spese detraibili e deducibili (FIS-5)", () => {
  it("mostra i movimenti con il tag e il prospetto dell'anno", () => {
    const out = html();
    expect(out).toContain('data-deductible-lines="5"');
    expect(out).toContain('data-deductible-tagged="4"');
    expect(out).toContain('data-deductible-untagged="1"');
    expect(out).toContain('data-deductible-year="2026"');
    expect(out).toContain('data-deductible-groups="4"');
    expect(out).toContain('data-deductible-line-tag="health"');
    expect(out).toContain('data-deductible-group="pension"');
    expect(out).toContain('data-deductible-group-kind="deduzione"');
    expect(out).toContain("rigo E27");
    expect(out).toContain("4.000,00");
    expect(out).toContain("Senza tag");
  });

  it("una regola non verificata non inventa un importo", () => {
    const out = html();
    expect(out).toContain('data-deductible-group="other"');
    expect(out).toContain('data-deductible-group-kind="non_verificata"');
    expect(out).toContain("non stimato");
    expect(out).toContain("non è una detrazione");
    expect(out).toContain("Nessuna regola verificata in catalogo");
  });

  it("senza tag il prospetto è vuoto e lo dichiara", () => {
    const out = html(DEDUCIBILI_VUOTO);
    expect(out).toContain('data-deductible-tagged="0"');
    expect(out).toContain('data-deductible-groups="0"');
    expect(out).toContain("scegline uno nella colonna");
  });
});
