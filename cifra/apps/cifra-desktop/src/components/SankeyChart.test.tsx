import { beforeEach, describe, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import type { SankeyDto } from "../bindings.specta";
import { setLocale } from "../lib/i18n";
import { SankeyChart, SankeyTable } from "./SankeyChart";

function money(minor: number) {
  return { minor, currency: "EUR", text: "" };
}

const data: SankeyDto = {
  nodes: [
    { id: "src:stipendio", label: "Stipendio", kind: "income_source", amount: money(300000) },
    { id: "entrate", label: "Entrate", kind: "income_hub", amount: money(300000) },
    { id: "gruppo:essenziali", label: "Spese essenziali", kind: "group", amount: money(120000) },
    { id: "cat:casa", label: "Casa", kind: "category", amount: money(120000) },
  ],
  links: [
    { source: "src:stipendio", target: "entrate", amount: money(300000) },
    { source: "entrate", target: "gruppo:essenziali", amount: money(120000) },
    { source: "gruppo:essenziali", target: "cat:casa", amount: money(120000) },
  ],
  total_income: money(300000),
  total_expenses: money(120000),
  savings: money(180000),
  deficit: money(0),
};

function chart(privacy = false) {
  return renderToStaticMarkup(<SankeyChart data={data} privacy={privacy} onOpenLedger={() => {}} />);
}

beforeEach(() => {
  setLocale("en");
});

describe("accessibilità del Sankey", () => {
  test("il grafico espone ruolo e nome accessibile dal catalogo", () => {
    const html = chart();
    expect(html).toContain('role="group"');
    expect(html).toContain('aria-label="Income and expense flows for the period"');
  });

  test("ogni nodo è un pulsante con tab stop ed etichetta localizzata", () => {
    const html = chart();
    expect((html.match(/role="button"/g) ?? []).length).toBe(data.nodes.length);
    expect((html.match(/tabindex="0"/g) ?? []).length).toBeGreaterThanOrEqual(data.nodes.length);
    expect(html).toContain('aria-label="Casa: €1,200.00. Open the ledger"');
  });

  test("il nodo conserva l'anello di focus del design system", () => {
    const html = chart();
    expect(html).toContain("cursor-pointer");
    expect(html).not.toContain("outline-none");
  });

  test("il toggle della tabella espone stato e vista controllata", () => {
    const html = chart();
    expect(html).toContain('aria-pressed="false"');
    expect(html).toContain('aria-controls="sankey-view"');
    expect(html).toContain('id="sankey-view"');
  });

  test("in privacy l'etichetta non espone l'importo", () => {
    const html = chart(true);
    expect(html).toContain("amount hidden");
    expect(html).not.toContain("€1,200.00");
  });

  test("il grafico scala con la larghezza del contenitore", () => {
    const svg = chart().match(/<svg[^>]*role="group"[^>]*>/)?.[0] ?? "";
    expect(svg).toContain('viewBox="0 0 ');
    expect(svg).toContain('class="w-full"');
    expect(svg).not.toMatch(/\swidth="/);
    expect(svg).not.toMatch(/\sheight="/);
  });

  test("i nodi seguono l'ordine di lettura anche se il motore li elenca diverso", () => {
    const shuffled: SankeyDto = {
      ...data,
      nodes: [data.nodes[3], data.nodes[1], data.nodes[0], data.nodes[2]],
    };
    const html = renderToStaticMarkup(
      <SankeyChart data={shuffled} privacy={false} onOpenLedger={() => {}} />,
    );
    const labels = [
      ...html.matchAll(/tabindex="0" role="button"[^>]*aria-label="([^":]+):/g),
    ].map((match) => match[1]);
    expect(labels).toEqual(["Stipendio", "Entrate", "Spese essenziali", "Casa"]);
  });

  test("la tabella alternativa ha didascalia, intestazioni e importi", () => {
    const html = renderToStaticMarkup(<SankeyTable nodes={data.nodes} privacy={false} />);
    expect(html).toContain("<caption");
    expect(html).toContain('scope="col"');
    expect(html).toContain("Equivalent table for the flow chart");
    expect(html).toContain("Node");
    expect(html).toContain("Amount");
    expect(html).toContain("€1,200.00");
    expect(html).toContain('role="region"');
  });
});
