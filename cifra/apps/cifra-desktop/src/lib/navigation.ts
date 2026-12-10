import type { Icon } from "../components/Icons";
import { it } from "./i18n";

export type ScreenId =
  | "overview"
  | "agenda"
  | "accounts"
  | "import"
  | "ledger"
  | "rules"
  | "payees"
  | "categories"
  | "flows"
  | "income"
  | "expenses"
  | "budget"
  | "schedule"
  | "compare"
  | "savings"
  | "cashflow"
  | "insights"
  | "envelopes"
  | "reconciliation"
  | "documents"
  | "counterparties"
  | "open-items"
  | "archive-reports"
  | "vault"
  | "transfer"
  | "chronology"
  | "search"
  | "portfolio"
  | "wealth"
  | "evolution"
  | "vehicles"
  | "pension"
  | "credits"
  | "debts"
  | "reports"
  | "tax"
  | "realized"
  | "sell"
  | "declaration"
  | "tax-rules"
  | "tax-deadlines"
  | "deductible"
  | "analysis"
  | "planning"
  | "fire"
  | "decumulation"
  | "mortgage-simulator"
  | "lifeline"
  | "backtest"
  | "scenarios"
  | "activity-summary"
  | "property"
  | "bond-ladder"
  | "security"
  | "currency"
  | "network"
  | "appearance"
  | "shortcuts"
  | "about"
  | "settings";

/** Sezione interna a una schermata che espone più viste. */
export type ScreenSection =
  | "positions"
  | "allocation"
  | "risk"
  | "costs"
  | "profile"
  | "rebalance"
  | "card"
  | "operations"
  | "lots"
  | "performance"
  | "income"
  | "summary"
  | "assets"
  | "ladder"
  | "mifid";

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
  id: "daily" | "portfolio" | "wealth" | "reports" | "activity" | "archive" | "system";
  label: string;
  leaves: NavigationLeaf[];
}

export interface NavigationModel {
  leaves: NavigationLeaf[];
  divisions: Division[];
}

const DEFAULT_LEAF: Record<ScreenId, string> = {
  overview: "overview",
  agenda: "agenda",
  accounts: "accounts",
  import: "import",
  ledger: "ledger",
  rules: "rules",
  payees: "payees",
  categories: "categories",
  flows: "flows",
  income: "income",
  expenses: "expenses",
  budget: "budget",
  schedule: "schedule",
  compare: "compare",
  savings: "savings",
  cashflow: "cashflow",
  insights: "insights",
  envelopes: "envelopes",
  reconciliation: "reconciliation",
  documents: "documents",
  counterparties: "counterparties",
  "open-items": "open-items",
  "archive-reports": "archive-reports",
  vault: "archive-vault",
  transfer: "archive-transfer",
  chronology: "archive-chronology",
  search: "search",
  portfolio: "portfolio-positions",
  wealth: "wealth-summary",
  evolution: "wealth-evolution",
  vehicles: "wealth-vehicles",
  pension: "wealth-pension",
  credits: "wealth-credits",
  debts: "wealth-debts",
  reports: "reports",
  tax: "tax",
  realized: "realized",
  sell: "sell",
  declaration: "declaration",
  "tax-rules": "tax-rules",
  "tax-deadlines": "tax-deadlines",
  deductible: "deductible",
  analysis: "analysis",
  planning: "planning",
  fire: "fire",
  decumulation: "decumulation",
  "mortgage-simulator": "mortgage-simulator",
  lifeline: "lifeline",
  scenarios: "scenarios",
  backtest: "backtest",
  "activity-summary": "activity-summary",
  property: "property",
  "bond-ladder": "bond-ladder",
  settings: "settings",
  security: "security",
  currency: "currency",
  network: "network",
  appearance: "appearance",
  shortcuts: "shortcuts",
  about: "about",
};

/**
 * Modello unico della navigazione. Il primo livello sono le divisioni; il
 * secondo le sezioni interne. Nessuna etichetta può comparire in entrambi.
 */
export function navigationModel(): NavigationModel {
  const leaves: NavigationLeaf[] = [
    { id: "overview", label: it.nav.overview, screen: "overview", icon: "overview" },
    { id: "agenda", label: it.nav.agenda, screen: "agenda", icon: "check" },
    { id: "search", label: it.nav.searchPage, screen: "search", icon: "search" },
    { id: "accounts", label: it.nav.accounts, screen: "accounts", icon: "wealth" },
    { id: "import", label: it.nav.import, screen: "import", icon: "upload" },
    { id: "ledger", label: it.nav.ledger, screen: "ledger", icon: "ledger" },
    { id: "rules", label: it.nav.rules, screen: "rules", icon: "analysis" },
    { id: "payees", label: it.nav.payees, screen: "payees", icon: "portfolio" },
    { id: "categories", label: it.nav.categories, screen: "categories", icon: "analysis" },
    {
      id: "reconciliation",
      label: it.nav.reconciliation,
      screen: "reconciliation",
      icon: "check",
    },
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
      id: "portfolio-risk",
      label: it.nav.risk,
      screen: "portfolio",
      section: "risk",
      icon: "alert",
    },
    {
      id: "portfolio-costs",
      label: it.nav.costs,
      screen: "portfolio",
      section: "costs",
      icon: "analysis",
    },
    {
      id: "portfolio-profile",
      label: it.nav.profile,
      screen: "portfolio",
      section: "profile",
      icon: "analysis",
    },
    {
      id: "portfolio-rebalance",
      label: it.nav.rebalance,
      screen: "portfolio",
      section: "rebalance",
      icon: "analysis",
    },
    {
      id: "portfolio-card",
      label: it.nav.securityCard,
      screen: "portfolio",
      section: "card",
      icon: "analysis",
    },
    {
      id: "portfolio-operations",
      label: it.nav.operations,
      screen: "portfolio",
      section: "operations",
      icon: "ledger",
    },
    {
      id: "portfolio-lots",
      label: it.nav.lots,
      screen: "portfolio",
      section: "lots",
      icon: "analysis",
    },
    {
      id: "portfolio-performance",
      label: it.nav.performance,
      screen: "portfolio",
      section: "performance",
      icon: "analysis",
    },
    {
      id: "portfolio-income",
      label: it.nav.portfolioIncome,
      screen: "portfolio",
      section: "income",
      icon: "analysis",
    },
    {
      id: "wealth-summary",
      label: it.nav.netWorth,
      screen: "wealth",
      section: "summary",
      icon: "wealth",
    },
    {
      id: "wealth-evolution",
      label: it.nav.evolution,
      screen: "evolution",
      icon: "wealth",
    },
    {
      id: "wealth-vehicles",
      label: it.nav.vehicles,
      screen: "vehicles",
      icon: "wealth",
    },
    {
      id: "wealth-pension",
      label: it.nav.pension,
      screen: "pension",
      icon: "wealth",
    },
    {
      id: "wealth-credits",
      label: it.nav.credits,
      screen: "credits",
      icon: "wealth",
    },
    { id: "wealth-debts", label: it.nav.debts, screen: "debts", icon: "ledger" },
    {
      id: "wealth-assets",
      label: it.nav.assetItems,
      screen: "wealth",
      section: "assets",
      icon: "ledger",
    },
    { id: "flows", label: it.nav.flows, screen: "flows", icon: "analysis" },
    { id: "income", label: it.nav.income, screen: "income", icon: "analysis" },
    { id: "expenses", label: it.nav.expenses, screen: "expenses", icon: "analysis" },
    { id: "budget", label: it.nav.budget, screen: "budget", icon: "analysis" },
    { id: "schedule", label: it.nav.schedule, screen: "schedule", icon: "analysis" },
    { id: "compare", label: it.nav.compare, screen: "compare", icon: "analysis" },
    { id: "savings", label: it.nav.savings, screen: "savings", icon: "analysis" },
    { id: "cashflow", label: it.nav.cashflow, screen: "cashflow", icon: "analysis" },
    { id: "insights", label: it.nav.insights, screen: "insights", icon: "analysis" },
    { id: "envelopes", label: it.nav.envelopes, screen: "envelopes", icon: "planning" },
    { id: "reports", label: it.nav.reports, screen: "reports", icon: "analysis" },
    { id: "tax", label: it.nav.annualTax, screen: "tax", icon: "analysis" },
    { id: "realized", label: it.nav.realized, screen: "realized", icon: "analysis" },
    { id: "sell", label: it.nav.sellToday, screen: "sell", icon: "analysis" },
    { id: "declaration", label: it.nav.declaration, screen: "declaration", icon: "analysis" },
    { id: "deductible", label: it.nav.deductible, screen: "deductible", icon: "analysis" },
    { id: "tax-deadlines", label: it.nav.taxDeadlines, screen: "tax-deadlines", icon: "check" },
    { id: "tax-rules", label: it.nav.taxRules, screen: "tax-rules", icon: "analysis" },
    { id: "analysis", label: it.nav.analysis, screen: "analysis", icon: "analysis" },
    {
      id: "analysis-mifid",
      label: it.nav.mifid,
      screen: "analysis",
      section: "mifid",
      icon: "analysis",
    },
    { id: "planning", label: it.nav.planning, screen: "planning", icon: "planning" },
    { id: "fire", label: it.nav.fire, screen: "fire", icon: "planning" },
    { id: "decumulation", label: it.nav.decumulation, screen: "decumulation", icon: "planning" },
    { id: "mortgage-simulator", label: it.nav.mortgageSimulator, screen: "mortgage-simulator", icon: "planning" },
    { id: "lifeline", label: it.nav.lifeLine, screen: "lifeline", icon: "planning" },
    { id: "backtest", label: it.nav.backtest, screen: "backtest", icon: "analysis" },
    { id: "scenarios", label: it.nav.scenarios, screen: "scenarios", icon: "planning" },
    { id: "activity-summary", label: it.nav.activitySummary, screen: "activity-summary", icon: "planning" },
    { id: "documents", label: it.nav.documents, screen: "documents", icon: "ledger" },
    { id: "counterparties", label: it.nav.counterparties, screen: "counterparties", icon: "ledger" },
    { id: "open-items", label: it.nav.openItems, screen: "open-items", icon: "ledger" },
    { id: "archive-reports", label: it.nav.archiveReports, screen: "archive-reports", icon: "analysis" },
    { id: "archive-vault", label: it.nav.vaultDocuments, screen: "vault", icon: "check" },
    { id: "archive-transfer", label: it.nav.archiveTransfer, screen: "transfer", icon: "check" },
    { id: "archive-chronology", label: it.nav.archiveChronology, screen: "chronology", icon: "check" },
    { id: "property", label: it.nav.property, screen: "property", icon: "wealth" },
    {
      id: "bond-ladder",
      label: it.nav.ladder,
      screen: "bond-ladder",
      icon: "analysis",
    },
    { id: "security", label: it.nav.security, screen: "security", icon: "lock" },
    { id: "currency", label: it.nav.currency, screen: "currency", icon: "analysis" },
    { id: "network", label: it.nav.network, screen: "network", icon: "settings" },
    { id: "appearance", label: it.nav.appearance, screen: "appearance", icon: "settings" },
    { id: "shortcuts", label: it.nav.shortcuts, screen: "shortcuts", icon: "settings" },
    { id: "about", label: it.nav.about, screen: "about", icon: "settings" },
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
        leaves: leavesOf([
          "overview",
          "agenda",
          "search",
          "accounts",
          "import",
          "ledger",
          "reconciliation",
        ]),
      },
      {
        id: "portfolio",
        label: it.nav.portfolio,
        leaves: leavesOf([
          "portfolio-positions",
          "portfolio-allocation",
          "portfolio-risk",
          "portfolio-costs",
          "portfolio-profile",
          "portfolio-rebalance",
          "portfolio-card",
          "portfolio-operations",
          "portfolio-lots",
          "portfolio-performance",
          "portfolio-income",
        ]),
      },
      {
        id: "wealth",
        label: it.nav.wealth,
        leaves: leavesOf(["wealth-summary", "wealth-evolution", "wealth-vehicles", "wealth-pension", "wealth-credits", "wealth-debts", "wealth-assets"]),
      },
      {
        id: "reports",
        label: it.nav.groupReports,
        leaves: leavesOf([
          "flows",
          "income",
          "expenses",
          "budget",
          "schedule",
          "compare",
          "savings",
          "cashflow",
          "insights",
          "envelopes",
          "reports",
          "tax",
          "realized",
          "sell",
          "declaration",
          "deductible",
          "tax-deadlines",
          "tax-rules",
          "analysis",
          "analysis-mifid",
          "planning",
          "fire",
          "decumulation",
          "mortgage-simulator",
          "lifeline",
          "backtest",
          "scenarios",
          "property",
          "bond-ladder",
        ]),
      },
      {
        id: "activity",
        label: it.nav.groupActivity,
        leaves: leavesOf(["activity-summary", "documents", "counterparties", "open-items"]),
      },
      {
        id: "archive",
        label: it.nav.groupArchive,
        leaves: leavesOf([
          "archive-reports",
          "archive-vault",
          "archive-transfer",
          "archive-chronology",
        ]),
      },
      {
        id: "system",
        label: it.nav.groupSystem,
        leaves: leavesOf(["security", "currency", "network", "appearance", "shortcuts", "about", "settings"]),
      },
    ],
  };
}

/** Voce da aprire quando si arriva a una schermata senza sezione esplicita. */
export function defaultLeafFor(screen: ScreenId): string {
  return DEFAULT_LEAF[screen];
}
