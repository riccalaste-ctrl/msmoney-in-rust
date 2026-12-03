import type { Icon } from "../components/Icons";
import { it } from "./i18n";

export type ScreenId =
  | "overview"
  | "import"
  | "ledger"
  | "billing"
  | "portfolio"
  | "wealth"
  | "reports"
  | "analysis"
  | "planning"
  | "settings";

/** Sezione interna a una schermata che espone più viste. */
export type ScreenSection = "positions" | "allocation" | "summary" | "assets";

type IconName = Parameters<typeof Icon>[0]["name"];

/** Voce di secondo livello: vive dentro una sola divisione. */
export interface NavigationLeaf {
  id: string;
  label: string;
  screen: ScreenId;
  section?: ScreenSection;
  icon: IconName;
}

/** Divisione principale mostrata nella barra superiore. */
export interface Division {
  id: "daily" | "portfolio" | "wealth" | "decisions" | "system";
  label: string;
  leaves: NavigationLeaf[];
}

export interface NavigationModel {
  leaves: NavigationLeaf[];
  divisions: Division[];
}

const DEFAULT_LEAF: Record<ScreenId, string> = {
  overview: "overview",
  import: "import",
  ledger: "ledger",
  billing: "billing",
  portfolio: "portfolio-positions",
  wealth: "wealth-summary",
  reports: "reports",
  analysis: "analysis",
  planning: "planning",
  settings: "settings",
};

/**
 * Modello unico della navigazione. Il primo livello sono le divisioni; il
 * secondo le sezioni interne. Nessuna etichetta può comparire in entrambi.
 */
export function navigationModel(): NavigationModel {
  const leaves: NavigationLeaf[] = [
    { id: "overview", label: it.nav.overview, screen: "overview", icon: "overview" },
    { id: "import", label: it.nav.import, screen: "import", icon: "upload" },
    { id: "ledger", label: it.nav.ledger, screen: "ledger", icon: "ledger" },
    { id: "billing", label: it.nav.billing, screen: "billing", icon: "ledger" },
    {
      id: "portfolio-positions",
      label: it.nav.positions,
      screen: "portfolio",
      section: "positions",
      icon: "portfolio",
    },
    {
      id: "portfolio-allocation",
      label: it.nav.allocation,
      screen: "portfolio",
      section: "allocation",
      icon: "analysis",
    },
    {
      id: "wealth-summary",
      label: it.nav.summary,
      screen: "wealth",
      section: "summary",
      icon: "wealth",
    },
    {
      id: "wealth-assets",
      label: it.nav.assetItems,
      screen: "wealth",
      section: "assets",
      icon: "ledger",
    },
    { id: "reports", label: it.nav.reports, screen: "reports", icon: "analysis" },
    { id: "analysis", label: it.nav.analysis, screen: "analysis", icon: "analysis" },
    { id: "planning", label: it.nav.planning, screen: "planning", icon: "planning" },
    { id: "settings", label: it.nav.settings, screen: "settings", icon: "settings" },
  ];

  const leavesOf = (ids: string[]): NavigationLeaf[] =>
    ids.map((id) => {
      const leaf = leaves.find((entry) => entry.id === id);
      if (!leaf) throw new Error(`Voce di navigazione mancante: ${id}`);
      return leaf;
    });

  return {
    leaves,
    divisions: [
      {
        id: "daily",
        label: it.nav.groupDaily,
        leaves: leavesOf(["overview", "import", "ledger", "billing"]),
      },
      {
        id: "portfolio",
        label: it.nav.portfolio,
        leaves: leavesOf(["portfolio-positions", "portfolio-allocation"]),
      },
      {
        id: "wealth",
        label: it.nav.wealth,
        leaves: leavesOf(["wealth-summary", "wealth-assets"]),
      },
      {
        id: "decisions",
        label: it.nav.groupDecisions,
        leaves: leavesOf(["reports", "analysis", "planning"]),
      },
      {
        id: "system",
        label: it.nav.groupSystem,
        leaves: leavesOf(["settings"]),
      },
    ],
  };
}

/** Voce da aprire quando si arriva a una schermata senza sezione esplicita. */
export function defaultLeafFor(screen: ScreenId): string {
  return DEFAULT_LEAF[screen];
}
