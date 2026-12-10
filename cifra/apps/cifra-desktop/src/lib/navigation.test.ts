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
    ).toEqual([
      "Posizioni",
      "Allocazione",
      "Rischio",
      "Costi",
      "Profilo investitore",
      "Ribilanciamento",
      "Scheda strumento",
      "Operazioni",
      "Lotti fiscali",
      "Performance",
      "Reddito",
    ]);
    expect(
      divisions.find((division) => division.id === "wealth")?.leaves.map((leaf) => leaf.label),
    ).toEqual(["Stato patrimoniale", "Evoluzione", "Veicoli e beni durevoli", "Previdenza e TFR", "Crediti e altri beni", "Debiti e prestiti", "Voci patrimoniali"]);
    expect(
      divisions.find((division) => division.id === "reports")?.leaves.map((leaf) => leaf.label),
    ).toEqual([
      "Flussi",
      "Entrate",
      "Uscite",
      "Budget",
      "Scadenze",
      "Confronti",
      "Risparmio",
      "Cassa",
      "Insight",
      "Salvadanai",
      "Mensile",
      "Quadro dell'anno",
      "Plus e minusvalenze",
      "Se vendo oggi",
      "Supporto dichiarazione",
      "Spese detraibili e deducibili",
      "Scadenze fiscali",
      "Regole in vigore",
      "Analisi",
      "MiFID anni",
      "Pianificazione",
      "FIRE",
      "Decumulo e pensione",
      "Mutui e debiti: simulatore",
      "Linea della vita",
      "Prova sulla storia",
      "Scenari \"e se…\"",
      "Immobili",
      "Bond ladder",
    ]);
    expect(
      divisions.find((division) => division.id === "activity")?.leaves.map((leaf) => leaf.label),
    ).toEqual(["Riepilogo", "Documenti", "Clienti e fornitori", "Incassi e pagamenti"]);
    expect(
      divisions.find((division) => division.id === "archive")?.leaves.map((leaf) => leaf.label),
    ).toEqual(["Report", "Cassaforte documenti", "Esporta e importa", "Cronologia modifiche"]);
    expect(
      divisions.find((division) => division.id === "archive")?.label,
    ).toBe("Archivio");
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
    ).toEqual([
      "Positions",
      "Allocation",
      "Risk",
      "Costs",
      "Investor profile",
      "Rebalancing",
      "Instrument card",
      "Operations",
      "Tax lots",
      "Performance",
      "Income",
    ]);
    expect(
      divisions.find((division) => division.id === "wealth")?.leaves.map((leaf) => leaf.label),
    ).toEqual(["Statement of net worth", "Growth", "Vehicles and durable goods", "Pension and severance pay", "Credits and other assets", "Debts and loans", "Asset items"]);
    expect(
      divisions.find((division) => division.id === "reports")?.leaves.map((leaf) => leaf.label),
    ).toEqual([
      "Flows",
      "Income",
      "Spending",
      "Budgets",
      "Due dates",
      "Comparisons",
      "Savings",
      "Cash flow",
      "Insights",
      "Envelopes",
      "Monthly",
      "Year in review",
      "Gains and losses",
      "If I sell today",
      "Tax return support",
      "Deductible expenses",
      "Tax deadlines",
      "Rules in force",
      "Analysis",
      "MiFID years",
      "Planning",
      "FIRE",
      "Decumulation and pension",
      "Mortgage and loan simulator",
      "Life line",
      "Evidence from history",
      "“What if…” scenarios",
      "Real estate",
      "Bond ladder",
    ]);
    expect(
      divisions.find((division) => division.id === "activity")?.leaves.map((leaf) => leaf.label),
    ).toEqual(["Summary", "Documents", "Customers and suppliers", "Receipts and payments"]);
    expect(
      divisions.find((division) => division.id === "archive")?.leaves.map((leaf) => leaf.label),
    ).toEqual(["Reports", "Document vault", "Export and import", "Change history"]);
    expect(
      divisions.find((division) => division.id === "archive")?.label,
    ).toBe("Archive");
  });
});
