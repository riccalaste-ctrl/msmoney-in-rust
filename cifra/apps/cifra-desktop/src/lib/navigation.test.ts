import { beforeEach, describe, expect, test } from "bun:test";
import { setLocale } from "./i18n";
import { defaultLeafFor, navigationModel } from "./navigation";

beforeEach(() => {
  setLocale("it");
});

describe("navigazione a due livelli", () => {
  test("le divisioni principali non ripetono alcuna voce interna", () => {
    const { leaves, divisions } = navigationModel();
    const divisionLabels = new Set(divisions.map((division) => division.label));
    const leafLabels = leaves.map((leaf) => leaf.label);

    expect(new Set(leafLabels).size).toBe(leafLabels.length);
    for (const leaf of leaves) {
      expect(divisionLabels.has(leaf.label)).toBe(false);
    }
  });

  test("ogni divisione ha un insieme di sezioni diverso e coerente", () => {
    const { divisions } = navigationModel();
    const signatures = divisions.map((division) =>
      division.leaves.map((leaf) => leaf.id).join("|"),
    );

    expect(new Set(signatures).size).toBe(divisions.length);
    expect(
      divisions.find((division) => division.id === "portfolio")?.leaves.map((leaf) => leaf.label),
    ).toEqual(["Posizioni", "Allocazione"]);
    expect(
      divisions.find((division) => division.id === "wealth")?.leaves.map((leaf) => leaf.label),
    ).toEqual(["Sintesi", "Voci patrimoniali"]);
    expect(
      divisions.find((division) => division.id === "decisions")?.leaves.map((leaf) => leaf.label),
    ).toEqual(["Rendiconti", "Analisi", "Pianificazione"]);
  });

  test("ogni schermata apre la sezione predefinita della propria divisione", () => {
    expect(defaultLeafFor("portfolio")).toBe("portfolio-positions");
    expect(defaultLeafFor("wealth")).toBe("wealth-summary");
    expect(defaultLeafFor("ledger")).toBe("ledger");
  });

  test("le etichette seguono la lingua attiva", () => {
    setLocale("en");
    const { divisions } = navigationModel();
    expect(
      divisions.find((division) => division.id === "portfolio")?.leaves.map((leaf) => leaf.label),
    ).toEqual(["Positions", "Allocation"]);
    expect(
      divisions.find((division) => division.id === "wealth")?.leaves.map((leaf) => leaf.label),
    ).toEqual(["Summary", "Asset items"]);
  });
});
