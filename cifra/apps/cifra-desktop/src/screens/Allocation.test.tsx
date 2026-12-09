import { beforeEach, expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import type { AllocationReportDto } from "../bindings.specta";
import { setLocale } from "../lib/i18n";
import { AllocationPreview } from "./Allocation";

beforeEach(() => {
  setLocale("it");
});

const money = (minor: number, text: string) => ({ minor, currency: "EUR", text });

const REPORT: AllocationReportDto = {
  as_of: "30/11/2026",
  base: "EUR",
  total_value: money(2667600, "26.676,00 €"),
  dimensions: [
    {
      dimension: "asset_class",
      label: "Per classe",
      method: "diretto",
      slices: [
        { label: "Azioni", value: money(1682100, "16.821,00 €"), weight: "0.6306" },
        { label: "Obbligazioni", value: money(985500, "9.855,00 €"), weight: "0.3694" },
      ],
    },
    {
      dimension: "region",
      label: "Per area",
      method: "look-through",
      slices: [
        { label: "Nord America", value: money(1009260, "10.092,60 €"), weight: "0.3784" },
        { label: "Europa", value: money(420525, "4.205,25 €"), weight: "0.1576" },
      ],
    },
    {
      dimension: "issuer",
      label: "Per emittente",
      method: "diretto",
      slices: [
        { label: "iShares", value: money(1682100, "16.821,00 €"), weight: "0.6306" },
        { label: "Repubblica Italiana", value: money(985500, "9.855,00 €"), weight: "0.3694" },
      ],
    },
  ],
  concentration: { hhi: "0,5633", effective_positions: "1,7754", positions: 2 },
  missing: [],
  empty: false,
  rule: "Pesi sul valore di mercato delle posizioni alla data.",
  issuer_note:
    "Emittente dello strumento: per un fondo è la società di gestione, non gli emittenti dei titoli in portafoglio.",
};

test("l'allocazione formatta le frazioni del motore senza moltiplicarle di nuovo", () => {
  const page = renderToStaticMarkup(<AllocationPreview data={REPORT} />);
  expect(page).toContain('data-allocation-hhi="0,5633"');
  expect(page).toContain('data-allocation-weight="0.6306"');
  expect(page).toContain("63,1 %");
  expect(page).toContain("36,9 %");
  expect(page).not.toContain("6.306");
});

test("look-through ed emittente sono dichiarati, con nota sull'emittente", () => {
  const page = renderToStaticMarkup(<AllocationPreview data={REPORT} />);
  expect(page).toContain('data-allocation-method="look-through"');
  expect(page).toContain("Look-through");
  expect(page).toContain("Nord America");
  expect(page).toContain("Per emittente");
  expect(page).toContain("Repubblica Italiana");
  expect(page).toContain("società di gestione");
});

test("archivio vuoto e metadati mancanti sono dichiarati, non stimati", () => {
  const empty: AllocationReportDto = {
    ...REPORT,
    total_value: money(0, "0,00 €"),
    dimensions: REPORT.dimensions.map((group) => ({ ...group, slices: [] })),
    concentration: { hhi: "0", effective_positions: "0", positions: 0 },
    missing: ["ETF globale azionario · emittente"],
    empty: true,
  };
  const page = renderToStaticMarkup(<AllocationPreview data={empty} />);
  expect(page).toContain("Nessuna posizione valorizzata");
  expect(page).toContain("Dati mancanti");
  expect(page).toContain("ETF globale azionario · emittente");
});
