// Anteprima nel browser: un registro in memoria, nessun file reale.
// `api.ts` lo usa solo in sviluppo; la build di produzione non lo contiene.

interface MockAccount {
  id: string;
  name: string;
  kind: string;
  balance_minor: number;
}

interface MockCategory {
  id: string;
  name: string;
  kind: "expense" | "income";
}

interface MockTx {
  id: string;
  date: string;
  amount_minor: number;
  merchant: string | null;
  memo: string;
  account_id: string;
  category_id: string | null;
  kind: "expense" | "income" | "transfer" | "opening";
  transfer_account_id: string | null;
}

interface MockBudget {
  category_id: string;
  month: string;
  amount_minor: number;
}

let demoScriptableLevel = "off";

const now = new Date();
const iso = (date: Date): string =>
  `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, "0")}-${String(date.getDate()).padStart(2, "0")}`;
const monthKey = (date = now): string =>
  `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, "0")}`;
const daysAgo = (days: number): string => {
  const date = new Date(now);
  date.setDate(date.getDate() - days);
  return iso(date);
};

/// Quante volte l'anteprima ha chiesto lo stato del pairing: la seconda
/// consegna risulta avvenuta, così la schermata mostra anche lo stato finale.
let syncPolls = 0;

const state = {
  created: false,
  unlocked: false,
  password: null as string | null,
  accounts: [
    { id: "acc-contanti", name: "Contanti", kind: "asset", balance_minor: 0 },
    { id: "acc-banca", name: "Conto corrente", kind: "asset", balance_minor: 0 },
    { id: "acc-carta", name: "Carta", kind: "asset", balance_minor: 0 },
  ] as MockAccount[],
  categories: [
    { id: "cat-alimentari", name: "Alimentari", kind: "expense" },
    { id: "cat-bar", name: "Bar e ristoranti", kind: "expense" },
    { id: "cat-trasporti", name: "Trasporti", kind: "expense" },
    { id: "cat-casa", name: "Casa", kind: "expense" },
    { id: "cat-salute", name: "Salute", kind: "expense" },
    { id: "cat-svago", name: "Svago", kind: "expense" },
    { id: "cat-altro", name: "Altro", kind: "expense" },
    { id: "cat-stipendio", name: "Stipendio", kind: "income" },
    { id: "cat-altre", name: "Altre entrate", kind: "income" },
  ] as MockCategory[],
  txs: [] as MockTx[],
  budgets: [{ category_id: "cat-alimentari", month: monthKey(), amount_minor: 40000 }] as MockBudget[],
  queue: [] as {
    id: string;
    amount_minor: number;
    currency: string;
    merchant: string | null;
    source: string;
    state: string;
    occurred_at: string;
  }[],
  issues: [] as { file: string; reason: string }[],
};

function seed(): void {
  if (state.txs.length > 0) return;
  state.txs = [
    {
      id: "tx-1",
      date: daysAgo(0),
      amount_minor: -1240,
      merchant: "Bar Roma",
      memo: "Bar Roma",
      account_id: "acc-carta",
      category_id: "cat-bar",
      kind: "expense",
      transfer_account_id: null,
    },
    {
      id: "tx-2",
      date: daysAgo(1),
      amount_minor: -4790,
      merchant: "Supermercato",
      memo: "Supermercato",
      account_id: "acc-carta",
      category_id: "cat-alimentari",
      kind: "expense",
      transfer_account_id: null,
    },
    {
      id: "tx-3",
      date: daysAgo(3),
      amount_minor: -4500,
      merchant: "Bolletta luce",
      memo: "Bolletta luce",
      account_id: "acc-banca",
      category_id: "cat-casa",
      kind: "expense",
      transfer_account_id: null,
    },
    {
      id: "tx-4",
      date: daysAgo(7),
      amount_minor: 185000,
      merchant: "Stipendio",
      memo: "Stipendio",
      account_id: "acc-banca",
      category_id: "cat-stipendio",
      kind: "income",
      transfer_account_id: null,
    },
    {
      id: "tx-5",
      date: daysAgo(12),
      amount_minor: -3290,
      merchant: "Farmacia",
      memo: "Farmacia",
      account_id: "acc-contanti",
      category_id: "cat-salute",
      kind: "expense",
      transfer_account_id: null,
    },
  ];
  state.txs.forEach(apply);
}

function revert(tx: MockTx): void {
  const account = state.accounts.find((entry) => entry.id === tx.account_id);
  if (!account) return;
  if (tx.kind === "transfer" && tx.transfer_account_id) {
    account.balance_minor += tx.amount_minor;
    const target = state.accounts.find((entry) => entry.id === tx.transfer_account_id);
    if (target) target.balance_minor -= tx.amount_minor;
    return;
  }
  if (tx.kind === "income" || tx.kind === "opening") account.balance_minor -= tx.amount_minor;
  else account.balance_minor += Math.abs(tx.amount_minor);
}

function apply(tx: MockTx): void {
  const account = state.accounts.find((entry) => entry.id === tx.account_id);
  if (!account) return;
  if (tx.kind === "transfer" && tx.transfer_account_id) {
    account.balance_minor -= tx.amount_minor;
    const target = state.accounts.find((entry) => entry.id === tx.transfer_account_id);
    if (target) target.balance_minor += tx.amount_minor;
    return;
  }
  if (tx.kind === "income" || tx.kind === "opening") account.balance_minor += tx.amount_minor;
  else account.balance_minor -= Math.abs(tx.amount_minor);
}

function accountName(id: string | null): string {
  return state.accounts.find((entry) => entry.id === id)?.name ?? "Conto";
}

function categoryName(id: string | null): string | null {
  return state.categories.find((entry) => entry.id === id)?.name ?? null;
}

function row(tx: MockTx) {
  return {
    id: tx.id,
    date: tx.date,
    amount_minor: tx.kind === "transfer" ? tx.amount_minor : tx.amount_minor,
    currency: "EUR",
    merchant: tx.merchant,
    memo: tx.memo,
    account_id: tx.account_id,
    account_name: accountName(tx.account_id),
    category_id: tx.category_id,
    category_name: categoryName(tx.category_id),
    kind: tx.kind,
    transfer_account_id: tx.transfer_account_id,
    transfer_account_name: tx.transfer_account_id ? accountName(tx.transfer_account_id) : null,
  };
}

function inPeriod(date: string, from: string, to: string): boolean {
  return date >= from && date <= to;
}

function monthBounds(month: string): { from: string; to: string } {
  const [year, m] = month.split("-").map(Number);
  const start = new Date(year, m - 1, 1);
  const end = new Date(year, m, 0);
  return { from: iso(start), to: iso(end) };
}

function totals(from: string, to: string) {
  const rows = state.txs.filter((tx) => inPeriod(tx.date, from, to));
  const income = rows
    .filter((tx) => tx.kind === "income")
    .reduce((sum, tx) => sum + tx.amount_minor, 0);
  const expense = rows
    .filter((tx) => tx.kind === "expense")
    .reduce((sum, tx) => sum + Math.abs(tx.amount_minor), 0);
  const byCategory = new Map<string, number>();
  rows
    .filter((tx) => tx.kind === "expense" && tx.category_id)
    .forEach((tx) => {
      const key = tx.category_id!;
      byCategory.set(key, (byCategory.get(key) ?? 0) + Math.abs(tx.amount_minor));
    });
  const categories = [...byCategory.entries()]
    .map(([id, total]) => ({
      id,
      name: categoryName(id) ?? "Categoria",
      kind: "expense",
      total_minor: total,
    }))
    .sort((a, b) => b.total_minor - a.total_minor);
  return { income, expense, categories };
}

function arg<T>(args: Record<string, unknown> | undefined, camel: string, snake = camel): T | undefined {
  if (!args) return undefined;
  return (args[camel] ?? args[snake]) as T | undefined;
}

/// Importo del motore in anteprima: stessa forma di `MoneyDto`.
const money = (minor: number) => ({
  minor,
  currency: "EUR",
  text: `${(minor / 100).toLocaleString("it-IT", {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  })} €`,
});

const demoLines = () => [
  {
    security_id: "sec-csspx",
    name: "iShares Core S&P 500",
    kind: "etf",
    kind_label: "ETF",
    currency: "EUR",
    accounts: [{ id: "acc-titoli", name: "Titoli", quantity: "40" }],
    quantity: "40",
    average_cost: "250.00",
    price: "300.00",
    cost: money(10_000_00),
    market_value: money(12_000_00),
    unrealized_gain: money(2_000_00),
    realized_gain: money(0),
    weight: "0.4528",
    priced: true,
    price_on: iso(now),
  },
  {
    security_id: "sec-spxs",
    name: "Invesco S&P 500",
    kind: "etf",
    kind_label: "ETF",
    currency: "EUR",
    accounts: [{ id: "acc-titoli", name: "Titoli", quantity: "25" }],
    quantity: "25",
    average_cost: "240.00",
    price: "260.00",
    cost: money(6_000_00),
    market_value: money(6_500_00),
    unrealized_gain: money(500_00),
    realized_gain: money(120_00),
    weight: "0.2453",
    priced: true,
    price_on: iso(now),
  },
  {
    security_id: "sec-btp",
    name: "BTP 2033 3,25%",
    kind: "bond",
    kind_label: "Obbligazione",
    currency: "EUR",
    accounts: [{ id: "acc-titoli", name: "Titoli", quantity: "8" }],
    quantity: "8",
    average_cost: "100.00",
    price: "100.00",
    cost: money(8_000_00),
    market_value: money(8_000_00),
    unrealized_gain: money(0),
    realized_gain: money(0),
    weight: "0.3019",
    priced: true,
    price_on: iso(now),
  },
];

export async function mockInvoke<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  await new Promise((resolve) => setTimeout(resolve, 60));

  switch (command) {
    case "vault_status":
      return {
        exists: state.created,
        unlocked: state.unlocked,
        path: "anteprima/vault.cifra",
        capture_public: state.created ? "9f3a0c55d1e7b284a6f1c0d8e5b7392c" : null,
      } as T;

    case "create_vault": {
      const password = String(arg(args, "password") ?? "");
      if (password.length < 8) throw new Error("La password deve avere almeno 8 caratteri.");
      state.created = true;
      state.unlocked = true;
      state.password = password;
      seed();
      return "CIFRA-RECUPERO-ANTEPRIMA-7Q4M-2K9X-DEMO" as T;
    }

    case "unlock_vault": {
      if (!state.created) throw new Error("Archivio inesistente.");
      if (state.password !== null && String(arg(args, "password") ?? "") !== state.password) {
        throw new Error("Password errata.");
      }
      state.unlocked = true;
      seed();
      return undefined as T;
    }

    case "lock_vault":
      state.unlocked = false;
      return undefined as T;

    case "pending_events":
      return { events: state.queue.map((event) => ({ ...event })), issues: [...state.issues] } as T;

    case "ack_event": {
      const id = String(arg(args, "id") ?? "");
      state.queue = state.queue.filter((event) => event.id !== id);
      return undefined as T;
    }

    case "ledger_accounts":
      return state.accounts
        .map(({ id, name, kind, balance_minor }) => ({ id, name, kind, currency: "EUR", balance_minor }))
        .sort((a, b) => a.name.localeCompare(b.name)) as T;

    case "ledger_account_add": {
      const name = String(arg(args, "name") ?? "").trim();
      if (!name) throw new Error("Nome del conto mancante.");
      const opening = Number(arg(args, "openingMinor") ?? 0);
      const account = {
        id: `acc-${Date.now()}`,
        name,
        kind: "asset",
        balance_minor: opening,
      };
      state.accounts.push(account);
      return undefined as T;
    }

    case "ledger_account_rename": {
      const id = String(arg(args, "id") ?? "");
      const name = String(arg(args, "name") ?? "").trim();
      const account = state.accounts.find((entry) => entry.id === id);
      if (!account || !name) throw new Error("Conto non valido.");
      account.name = name;
      return undefined as T;
    }

    case "ledger_account_delete": {
      const id = String(arg(args, "id") ?? "");
      if (state.txs.some((tx) => tx.account_id === id || tx.transfer_account_id === id)) {
        throw new Error("Il conto ha movimenti: elimina prima quelli.");
      }
      state.accounts = state.accounts.filter((entry) => entry.id !== id);
      return undefined as T;
    }

    case "ledger_categories": {
      const from = String(arg(args, "from") ?? "");
      const to = String(arg(args, "to") ?? "");
      const { categories } = totals(from, to);
      return state.categories.map((category) => ({
        id: category.id,
        name: category.name,
        kind: category.kind,
        total_minor: categories.find((row) => row.id === category.id)?.total_minor ?? 0,
      })) as T;
    }

    case "ledger_category_add": {
      const name = String(arg(args, "name") ?? "").trim();
      const kind = String(arg(args, "kind") ?? "expense") as "expense" | "income";
      if (!name) throw new Error("Nome della categoria mancante.");
      if (state.categories.some((entry) => entry.kind === kind && entry.name.toLowerCase() === name.toLowerCase())) {
        throw new Error("Categoria già presente.");
      }
      state.categories.push({ id: `cat-${Date.now()}`, name, kind });
      return undefined as T;
    }

    case "ledger_category_delete": {
      const id = String(arg(args, "id") ?? "");
      state.categories = state.categories.filter((entry) => entry.id !== id);
      state.budgets = state.budgets.filter((entry) => entry.category_id !== id);
      state.txs.forEach((tx) => {
        if (tx.category_id === id) tx.category_id = null;
      });
      return undefined as T;
    }

    case "ledger_month": {
      const from = String(arg(args, "from") ?? "");
      const to = String(arg(args, "to") ?? "");
      const search = String(arg(args, "search") ?? "").toLowerCase();
      const accountId = arg<string | null>(args, "accountId");
      const rows = state.txs
        .filter((tx) => inPeriod(tx.date, from, to))
        .filter((tx) => !accountId || tx.account_id === accountId)
        .filter((tx) => {
          if (!search) return true;
          return `${tx.merchant ?? ""} ${tx.memo} ${categoryName(tx.category_id) ?? ""}`
            .toLowerCase()
            .includes(search);
        })
        .sort((a, b) => (a.date < b.date ? 1 : a.date > b.date ? -1 : 0))
        .map(row);
      const { income, expense, categories } = totals(from, to);
      const month = from.slice(0, 7);
      return {
        transactions: rows,
        summary: {
          income_minor: income,
          expense_minor: expense,
          net_minor: income - expense,
          categories,
        },
        categories: state.categories.map((category) => ({
          id: category.id,
          name: category.name,
          kind: category.kind,
          total_minor: categories.find((entry) => entry.id === category.id)?.total_minor ?? 0,
        })),
        budgets: state.budgets
          .filter((budget) => budget.month === month)
          .map((budget) => ({
            category_id: budget.category_id,
            category_name: categoryName(budget.category_id) ?? "Categoria",
            amount_minor: budget.amount_minor,
            spent_minor:
              categories.find((entry) => entry.id === budget.category_id)?.total_minor ?? 0,
          })),
      } as T;
    }

    case "ledger_search": {
      const query = String(arg(args, "query") ?? "").toLowerCase();
      const accountId = arg<string | null>(args, "accountId");
      if (!query) return [] as T;
      return state.txs
        .filter((tx) => !accountId || tx.account_id === accountId)
        .filter((tx) =>
          `${tx.merchant ?? ""} ${tx.memo} ${categoryName(tx.category_id) ?? ""}`
            .toLowerCase()
            .includes(query),
        )
        .sort((a, b) => (a.date < b.date ? 1 : a.date > b.date ? -1 : 0))
        .slice(0, 300)
        .map(row) as T;
    }

    case "ledger_transaction_import": {
      const inputs = (arg<Record<string, unknown>[]>(args, "inputs") ?? []) as Record<string, unknown>[];
      let count = 0;
      for (const input of inputs) {
        const tx: MockTx = {
          id: `tx-${Date.now()}-${count}`,
          date: String(input.date ?? iso(now)),
          amount_minor: Number(input.amount_minor ?? 0),
          merchant: (input.merchant as string | null) ?? null,
          memo: String(input.memo ?? input.merchant ?? "Movimento"),
          account_id: String(input.account_id ?? ""),
          category_id: (input.category_id as string | null) ?? null,
          kind: String(input.kind ?? "expense") as MockTx["kind"],
          transfer_account_id: null,
        };
        if (!tx.amount_minor) continue;
        tx.amount_minor =
          tx.kind === "expense" ? -Math.abs(tx.amount_minor) : Math.abs(tx.amount_minor);
        apply(tx);
        state.txs.push(tx);
        count += 1;
      }
      return count as T;
    }

    case "ledger_transactions": {
      const from = String(arg(args, "from") ?? "");
      const to = String(arg(args, "to") ?? "");
      const search = String(arg(args, "search") ?? "").toLowerCase();
      const accountId = arg<string | null>(args, "accountId");
      return state.txs
        .filter((tx) => inPeriod(tx.date, from, to))
        .filter((tx) => !accountId || tx.account_id === accountId)
        .filter((tx) => {
          if (!search) return true;
          return `${tx.merchant ?? ""} ${tx.memo}`.toLowerCase().includes(search);
        })
        .sort((a, b) => (a.date < b.date ? 1 : a.date > b.date ? -1 : 0))
        .map(row) as T;
    }

    case "ledger_transaction_add": {
      const input = (arg<Record<string, unknown>>(args, "input") ?? {}) as Record<string, unknown>;
      const tx: MockTx = {
        id: `tx-${Date.now()}`,
        date: String(input.date ?? iso(now)),
        amount_minor: Number(input.amount_minor ?? 0),
        merchant: (input.merchant as string | null) ?? null,
        memo: String(input.memo ?? input.merchant ?? "Movimento"),
        account_id: String(input.account_id ?? ""),
        category_id: (input.category_id as string | null) ?? null,
        kind: String(input.kind ?? "expense") as MockTx["kind"],
        transfer_account_id: (input.transfer_account_id as string | null) ?? null,
      };
      if (!tx.amount_minor || tx.amount_minor <= 0) throw new Error("Importo non valido.");
      tx.amount_minor =
        tx.kind === "expense" ? -Math.abs(tx.amount_minor) : Math.abs(tx.amount_minor);
      apply(tx);
      state.txs.push(tx);
      return undefined as T;
    }

    case "ledger_transaction_update": {
      const id = String(arg(args, "id") ?? "");
      const old = state.txs.find((tx) => tx.id === id);
      if (!old) throw new Error("Movimento non trovato.");
      revert(old);
      state.txs = state.txs.filter((tx) => tx.id !== id);
      return mockInvoke<T>("ledger_transaction_add", args);
    }

    case "ledger_transaction_delete": {
      const id = String(arg(args, "id") ?? "");
      const old = state.txs.find((tx) => tx.id === id);
      if (old) revert(old);
      state.txs = state.txs.filter((tx) => tx.id !== id);
      return undefined as T;
    }

    case "ledger_summary": {
      const from = String(arg(args, "from") ?? "");
      const to = String(arg(args, "to") ?? "");
      const { income, expense, categories } = totals(from, to);
      return { income_minor: income, expense_minor: expense, net_minor: income - expense, categories } as T;
    }

    case "ledger_trend": {
      const months = Number(arg(args, "months") ?? 6);
      const points = [];
      for (let back = months - 1; back >= 0; back -= 1) {
        const date = new Date(now.getFullYear(), now.getMonth() - back, 1);
        const month = monthKey(date);
        const { from, to } = monthBounds(month);
        const { income, expense } = totals(from, to);
        points.push({ month, income_minor: income, expense_minor: expense });
      }
      return points as T;
    }

    case "ledger_budgets": {
      const month = String(arg(args, "month") ?? monthKey());
      const { from, to } = monthBounds(month);
      const { categories } = totals(from, to);
      return state.budgets
        .filter((budget) => budget.month === month)
        .map((budget) => ({
          category_id: budget.category_id,
          category_name: categoryName(budget.category_id) ?? "Categoria",
          amount_minor: budget.amount_minor,
          spent_minor: categories.find((row) => row.id === budget.category_id)?.total_minor ?? 0,
        })) as T;
    }

    case "ledger_budget_set": {
      const categoryId = String(arg(args, "categoryId") ?? "");
      const month = String(arg(args, "month") ?? monthKey());
      const amount = Number(arg(args, "amountMinor") ?? 0);
      state.budgets = state.budgets.filter(
        (budget) => !(budget.category_id === categoryId && budget.month === month),
      );
      if (amount > 0) state.budgets.push({ category_id: categoryId, month, amount_minor: amount });
      return undefined as T;
    }

    case "analytics_fire": {
      const i = (arg<Record<string, unknown>>(args, "input") ?? {}) as Record<string, unknown>;
      const current = Number(i.current_age ?? 40);
      const independence = Number(i.independence_age ?? 55);
      const final = Number(i.final_age ?? 85);
      const initial = Number(i.initial_minor ?? 0) / 100;
      const contribution = Number(i.annual_contribution_minor ?? 0) / 100;
      const expenses = Number(i.annual_expenses_minor ?? 0) / 100;
      const swr = Number(i.withdrawal_rate ?? 0.04);
      const equity = Number(i.equity_share ?? 0.6);
      const expected =
        equity * Number(i.expected_equity_return ?? 0.07) +
        (1 - equity) * Number(i.expected_bond_return ?? 0.03);
      const inflation = Number(i.inflation ?? 0.02);
      const fireNumber = expenses / swr;
      const paths = [];
      let value = initial;
      for (let age = current; age <= final; age += 1) {
        const year = age - current;
        const nominal = initial * Math.pow(1 + expected, year) +
          contribution * (Math.pow(1 + expected, year) - 1) / Math.max(expected, 0.0001);
        const real = nominal / Math.pow(1 + inflation, year);
        paths.push({
          age,
          median_minor: Math.round(real * 100),
          p10_minor: Math.round(real * 0.55 * 100),
          p90_minor: Math.round(real * 1.55 * 100),
          survival: Math.max(0.4, Math.min(0.99, real / Math.max(fireNumber, 1))),
        });
        value = real;
      }
      const success = Math.max(0.05, Math.min(0.95, value / Math.max(fireNumber, 1)));
      const years = Math.max(1, final - current);
      return {
        success_probability: success,
        success_ci95_low: Math.max(0, success - 0.04),
        success_ci95_high: Math.min(1, success + 0.04),
        fire_number_minor: Math.round(fireNumber * 100),
        fire_reached_probability: Math.min(1, success + 0.1),
        p10_final_nominal_minor: paths[paths.length - 1].p10_minor,
        p50_final_nominal_minor: paths[paths.length - 1].median_minor,
        p90_final_nominal_minor: paths[paths.length - 1].p90_minor,
        p10_final_minor: paths[paths.length - 1].p10_minor,
        p50_final_minor: paths[paths.length - 1].median_minor,
        p90_final_minor: paths[paths.length - 1].p90_minor,
        p10_at_independence_minor: Math.round(initial * 0.8 * 100),
        p50_at_independence_minor: Math.round(initial * 1.2 * 100),
        p90_at_independence_minor: Math.round(initial * 1.7 * 100),
        fire_number_at_independence_minor: Math.round(fireNumber * 1.2 * 100),
        sustainable_monthly_withdrawal_minor: Math.round((value * swr / 12) * 100),
        required_capital_at_independence_minor: Math.round(fireNumber * 100),
        funding_gap_minor: Math.round((fireNumber - value) * 100),
        median_years_to_fire: Math.round(years / 2),
        median_fire_age: independence,
        median_depletion_age: null,
        years_to_independence: Math.max(0, independence - current),
        paths,
        scenarios: Number(i.scenarios ?? 2000),
        seed: Number(i.seed ?? 42),
        disclaimer: "Anteprima: valori indicativi, non il motore Rust.",
      } as T;
    }

    case "analytics_montecarlo": {
      const i = (arg<Record<string, unknown>>(args, "input") ?? {}) as Record<string, unknown>;
      const initial = Number(i.initial_minor ?? 0) / 100;
      const monthly = Number(i.monthly_contribution_minor ?? 0) / 100;
      const years = Number(i.years ?? 20);
      const rate = Number(i.expected_return ?? 0.06);
      const vol = Number(i.volatility ?? 0.15);
      const target = Number(i.target_minor ?? 0) / 100;
      const gross = initial * Math.pow(1 + rate, years) +
        monthly * 12 * (Math.pow(1 + rate, years) - 1) / Math.max(rate, 0.0001);
      const spread = gross * vol * Math.sqrt(years) * 0.5;
      return {
        p10_minor: Math.round(Math.max(0, gross - spread) * 100),
        p50_minor: Math.round(gross * 100),
        p90_minor: Math.round((gross + spread) * 100),
        success_probability: Math.min(0.98, Math.max(0.02, gross / Math.max(target, 1))),
        success_ci95_low: Math.min(0.95, Math.max(0, gross / Math.max(target, 1) - 0.04)),
        success_ci95_high: Math.min(1, gross / Math.max(target, 1) + 0.04),
        scenarios: Number(i.scenarios ?? 2000),
        seed: Number(i.seed ?? 42),
        disclaimer: "Anteprima: valori indicativi, non il motore Rust.",
      } as T;
    }

    case "analytics_bond_ladder": {
      const i = (arg<Record<string, unknown>>(args, "input") ?? {}) as Record<string, unknown>;
      const positions = (i.positions ?? []) as Record<string, unknown>[];
      const rows = positions.map((p) => {
        const nominal = Number(p.nominal_minor ?? 0) / 100;
        const price = Number(p.purchase_price_per_100 ?? 100);
        const ytm = Number(p.ytm ?? 0.03);
        const maturity = String(p.maturity ?? iso(now));
        const yearsLeft = Math.max(0, (new Date(maturity).getTime() - now.getTime()) / (365.25 * 86_400_000));
        const coupon = Number(p.coupon_rate ?? 0.03);
        const market = nominal * (price / 100) * (1 + (coupon - ytm) * yearsLeft);
        const book = nominal * (price / 100);
        return {
          name: String(p.name ?? "Titolo"),
          isin: (p.isin as string | null) ?? null,
          maturity,
          nominal_minor: Math.round(nominal * 100),
          book_value_minor: Math.round(book * 100),
          market_value_minor: Math.round(market * 100),
          clean_market_value_minor: Math.round(market * 100),
          accrued_interest_minor: 0,
          market_value_after_shock_minor: Math.round(market * 0.99 * 100),
          pnl_minor: Math.round((market - book) * 100),
          pnl_percent: book > 0 ? (market - book) / book : 0,
          macaulay_duration: yearsLeft,
          modified_duration: yearsLeft / (1 + ytm),
        };
      });
      const nominal = rows.reduce((sum, row) => sum + row.nominal_minor, 0);
      const book = rows.reduce((sum, row) => sum + row.book_value_minor, 0);
      const market = rows.reduce((sum, row) => sum + row.market_value_minor, 0);
      const rungs = [...new Set(rows.map((row) => Number(row.maturity.slice(0, 4))))]
        .sort((a, b) => a - b)
        .map((year) => {
          const inYear = rows.filter((row) => row.maturity.startsWith(String(year)));
          const rungNominal = inYear.reduce((sum, row) => sum + row.nominal_minor, 0);
          return {
            year,
            positions: inYear.length,
            nominal_minor: rungNominal,
            market_value_minor: inYear.reduce((sum, row) => sum + row.market_value_minor, 0),
            nominal_share: nominal > 0 ? rungNominal / nominal : 0,
          };
        });
      return {
        rows,
        nominal_total_minor: nominal,
        book_total_minor: book,
        market_total_minor: market,
        monthly_coupon_minor: Math.round(market * 0.03 / 12),
        forward_coupon_minor: Math.round(market * 0.03),
        weighted_duration: rows.reduce((sum, row) => sum + row.macaulay_duration, 0) / Math.max(1, rows.length),
        weighted_modified_duration: rows.reduce((sum, row) => sum + row.modified_duration, 0) / Math.max(1, rows.length),
        dv01_minor: Math.round(market * 0.0001 * 8),
        rungs,
        missing_years: [],
        warnings: [],
        shock_bp: Number(i.shock_bp ?? 100),
        disclaimer: "Anteprima: valori indicativi, non il motore Rust.",
      } as T;
    }

    case "analytics_mortgage": {
      const i = (arg<Record<string, unknown>>(args, "input") ?? {}) as Record<string, unknown>;
      const principal = Number(i.principal_minor ?? 0) / 100;
      const annual = Number(i.annual_rate ?? 0.03);
      const months = Number(i.months ?? 240);
      const monthlyRate = annual / 12;
      const payment = monthlyRate > 0
        ? principal * monthlyRate / (1 - Math.pow(1 + monthlyRate, -months))
        : principal / months;
      let balance = principal;
      const rows = [];
      for (let index = 1; index <= months; index += 1) {
        const interest = balance * monthlyRate;
        let principalPart = payment - interest;
        let paid = payment;
        if (index === months) {
          principalPart = balance;
          paid = balance + interest;
        }
        balance = Math.max(0, balance - principalPart);
        const due = new Date(now.getFullYear(), now.getMonth() + index - 1, 1);
        rows.push({
          index,
          due_on: iso(due),
          payment_minor: Math.round(paid * 100),
          interest_minor: Math.round(interest * 100),
          principal_minor: Math.round(principalPart * 100),
          balance_minor: Math.round(balance * 100),
        });
      }
      return {
        payment_minor: Math.round(payment * 100),
        total_interest_minor: rows.reduce((sum, row) => sum + row.interest_minor, 0),
        total_paid_minor: rows.reduce((sum, row) => sum + row.payment_minor, 0),
        months,
        rows,
      } as T;
    }

    case "analytics_growth": {
      const i = (arg<Record<string, unknown>>(args, "input") ?? {}) as Record<string, unknown>;
      const initial = Number(i.initial_minor ?? 0) / 100;
      const monthly = Number(i.monthly_minor ?? 0) / 100;
      const rate = Number(i.annual_rate_pct ?? 0) / 100 / 12;
      const inflation = Number(i.inflation_pct ?? 0) / 100;
      const years = Math.max(1, Math.min(60, Number(i.years ?? 10)));
      let balance = initial;
      let deposited = initial;
      const rows = [];
      for (let year = 1; year <= years; year += 1) {
        for (let month = 0; month < 12; month += 1) {
          balance = balance * (1 + rate) + monthly;
          deposited += monthly;
        }
        const deflator = Math.pow(1 + inflation, year);
        const real = deflator > 0 ? balance / deflator : balance;
        rows.push({
          year,
          deposited_minor: Math.round(deposited * 100),
          balance_minor: Math.round(balance * 100),
          real_balance_minor: Math.round(real * 100),
          interest_minor: Math.round((balance - deposited) * 100),
          real_interest_minor: Math.round((real - deposited) * 100),
        });
      }
      const effective = (Math.pow(1 + rate, 12) - 1) * 100;
      return {
        rows,
        final_minor: Math.round(balance * 100),
        final_real_minor: Math.round((balance / Math.pow(1 + inflation, years)) * 100),
        deposited_minor: Math.round(deposited * 100),
        interest_minor: Math.round((balance - deposited) * 100),
        interest_real_minor: Math.round((balance / Math.pow(1 + inflation, years) - deposited) * 100),
        multiplier_nominal: initial > 0 ? balance / initial : 0,
        multiplier_real: initial > 0 ? balance / Math.pow(1 + inflation, years) / initial : 0,
        effective_annual_pct: effective,
        doubling_years: effective > 0 ? Math.log(2) / Math.log(1 + effective / 100) : null,
        doubling_years_real: null,
        purchasing_power_loss_pct: (1 - 1 / Math.pow(1 + inflation, years)) * 100,
        rule: "Anteprima: interesse composto con versamenti a fine mese.",
        missing: ["Anteprima: valori indicativi, non il motore Rust."],
      } as T;
    }

    case "analytics_pension": {
      const i = (arg<Record<string, unknown>>(args, "input") ?? {}) as Record<string, unknown>;
      const items = (i.valuations ?? []) as Record<string, unknown>[];
      const groups = new Map<string, Record<string, unknown>[]>();
      for (const item of items) {
        const key = `${String(item.kind)}|${String(item.label)}`;
        const list = groups.get(key) ?? [];
        list.push(item);
        groups.set(key, list);
      }
      const holdings = [...groups.entries()].map(([key, values]) => {
        values.sort((a, b) => String(a.valued_on).localeCompare(String(b.valued_on)));
        const first = values[0];
        const last = values[values.length - 1];
        const initial = Number(first.value_minor ?? 0);
        const current = Number(last.value_minor ?? 0);
        return {
          label: String(last.label ?? ""),
          section: key.split("|")[0],
          initial_on: String(first.valued_on),
          initial_minor: initial,
          current_on: String(last.valued_on),
          current_minor: current,
          growth_minor: current - initial,
          growth_percent: initial !== 0 ? (current - initial) / initial : null,
          points: values.map((value) => ({
            valued_on: String(value.valued_on),
            value_minor: Number(value.value_minor ?? 0),
            change_minor: null,
          })),
          days: Math.round((new Date(String(last.valued_on)).getTime() - new Date(String(first.valued_on)).getTime()) / 86_400_000),
          years: null,
          average_linear_rate_per_year_minor: null,
          single_valuation: values.length === 1,
        };
      });
      const totals = holdings.reduce(
        (sum, item) => ({
          initial_minor: sum.initial_minor + item.initial_minor,
          current_minor: sum.current_minor + item.current_minor,
          growth_minor: sum.growth_minor + item.growth_minor,
        }),
        { initial_minor: 0, current_minor: 0, growth_minor: 0 },
      );
      const publicMonthly = Number(i.public_pension_minor ?? 0);
      return {
        tfr: holdings.filter((item) => item.section === "tfr"),
        pension_funds: holdings.filter((item) => item.section === "pension"),
        totals: {
          ...totals,
          growth_percent: totals.initial_minor !== 0 ? totals.growth_minor / totals.initial_minor : null,
        },
        public_pension_monthly_minor: publicMonthly > 0 ? publicMonthly : null,
        public_pension_age: publicMonthly > 0 ? Number(i.public_pension_age ?? 67) : null,
        rule: "Anteprima: crescita fra la prima e l'ultima valutazione registrata.",
        missing: ["Anteprima: valori indicativi, non il motore Rust."],
        empty: holdings.length === 0,
      } as T;
    }

    case "analytics_lifeline":
    case "analytics_scenario": {
      const i = (arg<Record<string, unknown>>(args, "input") ?? {}) as Record<string, unknown>;
      const base = command === "analytics_scenario" ? ((i.base ?? {}) as Record<string, unknown>) : i;
      const events = (base.events ?? []) as Record<string, unknown>[];
      const startYear = Number(String(base.as_of ?? iso(now)).slice(0, 4));
      const horizon = Math.max(1, Math.min(50, Number(base.horizon_years ?? 10)));
      const net = Number(base.net_return ?? 0.04);
      const inflation = Number(base.inflation ?? 0.02);
      const preset = command === "analytics_scenario" ? Number(i.preset ?? 0) : -1;
      const crashYear = preset === 1 ? 5 : 0;
      let capital = Number(base.initial_minor ?? 0) / 100;
      const baselineFinal = (() => {
        let value = capital;
        for (let t = 1; t <= horizon; t += 1) {
          value = value * (1 + net) + Number(base.income_minor ?? 0) / 100 * Math.pow(1 + inflation, t - 1) - Number(base.spending_minor ?? 0) / 100 * Math.pow(1 + inflation, t - 1);
        }
        return value;
      })();
      const rows = [];
      for (let t = 1; t <= horizon; t += 1) {
        const start = capital;
        let income = Number(base.income_minor ?? 0) / 100 * Math.pow(1 + inflation, t - 1);
        let spending = Number(base.spending_minor ?? 0) / 100 * Math.pow(1 + inflation, t - 1);
        let capitalEvent = 0;
        for (const event of events) {
          const at = Number(String(event.starts_on ?? "").slice(0, 4)) - startYear;
          const recurring = event.recurrence === "recurring";
          const matches = at === t || (recurring && t >= at);
          if (!matches) continue;
          const amount = Number(event.amount_minor ?? 0) / 100;
          if (event.effect === "income") income += amount;
          else if (event.effect === "spending") spending += amount;
          else capitalEvent += amount;
        }
        if (preset === 0 && t <= 3) income -= 12_000;
        let flow = income - spending + capitalEvent;
        if (t === crashYear) flow -= start * 0.3;
        if (t === crashYear + 2) flow += start * 0.3 * 0.4;
        capital = Math.max(0, start * (1 + (preset === 2 ? net - 0.03 : net)) + flow);
        rows.push({
          year: t,
          calendar_year: startYear + t,
          start_minor: Math.round(start * 100),
          income_minor: Math.round(income * 100),
          spending_minor: Math.round(spending * 100),
          total_return_minor: Math.round(start * net * 100),
          capital_events_minor: Math.round(capitalEvent * 100),
          end_minor: Math.round(capital * 100),
          plan_end_minor: Math.round(baselineFinal * 100),
          shortfall_minor: 0,
        });
      }
      const finalCapital = Math.round(capital * 100);
      const planFinal = Math.round(baselineFinal * 100);
      if (command === "analytics_lifeline") {
        return {
          years: rows,
          income_total_minor: rows.reduce((sum, row) => sum + row.income_minor, 0),
          spending_total_minor: rows.reduce((sum, row) => sum + row.spending_minor, 0),
          return_total_minor: rows.reduce((sum, row) => sum + row.total_return_minor, 0),
          capital_events_total_minor: rows.reduce((sum, row) => sum + row.capital_events_minor, 0),
          shortfall_total_minor: 0,
          final_capital_minor: finalCapital,
          baseline_final_minor: planFinal,
          impact_minor: finalCapital - planFinal,
          first_below_baseline_year: null,
          depletion_year: null,
          excluded_count: 0,
          rule: "Anteprima: rendimento e inflazione costanti, eventi applicati per anno.",
          missing: ["Anteprima: valori indicativi, non il motore Rust."],
          empty: events.length === 0,
        } as T;
      }
      return {
        preset_name: ["Perdita del lavoro", "Crollo dei mercati", "Inflazione alta"][preset] ?? "Scenario",
        years: rows,
        final_capital_minor: finalCapital,
        plan_final_minor: planFinal,
        impact_minor: finalCapital - planFinal,
        final_real_minor: finalCapital,
        plan_final_real_minor: planFinal,
        shortfall_total_minor: 0,
        first_below_plan_year: null,
        depletion_year: null,
        decomposition: [{ label: "Shock", impact_minor: finalCapital - planFinal }],
        interaction_minor: 0,
        excluded_count: 0,
        rule: "Anteprima: piano contro piano con shock predefinito.",
        missing: ["Anteprima: valori indicativi, non il motore Rust."],
      } as T;
    }

    case "analytics_decumulation": {
      const i = (arg<Record<string, unknown>>(args, "input") ?? {}) as Record<string, unknown>;
      let capital = (Number(i.liquid_minor ?? 0) + Number(i.invested_minor ?? 0) + Number(i.pension_minor ?? 0)) / 100;
      const horizon = Math.max(1, Math.min(100, Number(i.horizon_years ?? 30)));
      const net = Number(i.net_return ?? 0.04);
      const inflation = Number(i.inflation ?? 0.02);
      const expenses = Number(i.annual_expenses_minor ?? 0) / 100;
      const pension = Number(i.pension_monthly_minor ?? 0) / 100 * 12;
      const rows = [];
      for (let t = 1; t <= horizon; t += 1) {
        const target = expenses * Math.pow(1 + inflation, t - 1);
        const pensionYear = t >= Number(i.pension_start_year ?? 1) ? pension * Math.pow(1 + inflation, t - 1) : 0;
        const need = Math.max(0, target - pensionYear);
        const withdrawal = Math.min(need, capital);
        const end = Math.max(0, capital * (1 + net) - withdrawal);
        rows.push({
          year: t,
          age: i.current_age ? Number(i.current_age) + t - 1 : null,
          start_minor: Math.round(capital * 100),
          target_spending_minor: Math.round(target * 100),
          withdrawal_rate: capital > 0 ? target / capital : null,
          guardrail: "nessuno",
          effective_spending_minor: Math.round((pensionYear + withdrawal) * 100),
          pension_minor: Math.round(pensionYear * 100),
          need_minor: Math.round(need * 100),
          total_return_minor: Math.round(capital * net * 100),
          withdrawal_minor: Math.round(withdrawal * 100),
          end_minor: Math.round(end * 100),
          shortfall_minor: Math.round(Math.max(0, need - withdrawal) * 100),
        });
        capital = end;
      }
      return {
        years: rows,
        effective_spending_total_minor: rows.reduce((sum, row) => sum + row.effective_spending_minor, 0),
        pension_total_minor: rows.reduce((sum, row) => sum + row.pension_minor, 0),
        withdrawal_total_minor: rows.reduce((sum, row) => sum + row.withdrawal_minor, 0),
        return_total_minor: rows.reduce((sum, row) => sum + row.total_return_minor, 0),
        final_capital_minor: Math.round(capital * 100),
        average_withdrawal_minor: Math.round((rows.reduce((sum, row) => sum + row.withdrawal_minor, 0) / horizon)),
        average_effective_spending_minor: Math.round((rows.reduce((sum, row) => sum + row.effective_spending_minor, 0) / horizon)),
        depletion_year: capital === 0 ? horizon : null,
        guard_high_years: 0,
        guard_low_years: 0,
        annuity_annual_minor: null,
        annuity_average_withdrawal_minor: null,
        rule: "Anteprima: prelievi annui dalla spesa obiettivo, senza soglie di guardia.",
        missing: ["Anteprima: valori indicativi, non il motore Rust."],
        empty: capital === 0,
      } as T;
    }

    case "analytics_disposal": {
      const i = (arg<Record<string, unknown>>(args, "input") ?? {}) as Record<string, unknown>;
      const lots = ((i.lots ?? []) as Record<string, unknown>[]).map((lot) => ({
        id: String(lot.id ?? ""),
        acquired_on: String(lot.acquired_on ?? ""),
        qty: Number(lot.qty ?? 0),
        unit_cost: Number(lot.unit_cost ?? 0),
      }));
      const method = String(i.method ?? "fifo");
      let ordered = [...lots];
      if (method === "specific") {
        ordered = ordered.filter((lot) => lot.id === String(i.specific_lot ?? ""));
      } else if (method === "lifo") {
        ordered.sort((a, b) => b.acquired_on.localeCompare(a.acquired_on));
      } else {
        ordered.sort((a, b) => a.acquired_on.localeCompare(b.acquired_on));
      }
      let left = Number(i.sale_qty ?? 0);
      const total = lots.reduce((sum, lot) => sum + lot.qty, 0);
      const average = total > 0 ? lots.reduce((sum, lot) => sum + lot.qty * lot.unit_cost, 0) / total : 0;
      let cost = 0;
      const slices = [];
      for (const lot of ordered) {
        if (left <= 0) break;
        const take = Math.min(left, lot.qty);
        const unit = method === "average" ? average : lot.unit_cost;
        cost += take * unit;
        slices.push({ lot_id: lot.id, qty: take, unit_cost: unit });
        left -= take;
      }
      const proceeds = Number(i.proceeds_minor ?? 0);
      const gain = proceeds - Math.round(cost * 100);
      return {
        method: method.toUpperCase(),
        qty: Number(i.sale_qty ?? 0),
        cost_minor: Math.round(cost * 100),
        proceeds_minor: proceeds,
        gain_minor: gain,
        gain_percent: cost > 0 ? gain / Math.round(cost * 100) : 0,
        slices,
        remaining_qty: total - Number(i.sale_qty ?? 0),
        disclaimer: "Anteprima: plusvalenza al lordo delle imposte.",
      } as T;
    }

    case "analytics_taxes": {
      const i = (arg<Record<string, unknown>>(args, "input") ?? {}) as Record<string, unknown>;
      const gain = Number(i.gain_minor ?? 0);
      const losses = ((i.losses ?? []) as Record<string, unknown>[])
        .map((loss) => ({ year: Number(loss.year ?? 0), amount_minor: Number(loss.amount_minor ?? 0) }))
        .sort((a, b) => a.year - b.year);
      let taxable = Math.max(0, gain);
      let used = 0;
      const remaining = [];
      for (const loss of losses) {
        const take = Math.min(loss.amount_minor, taxable);
        taxable -= take;
        used += take;
        if (loss.amount_minor - take > 0) remaining.push({ ...loss, amount_minor: loss.amount_minor - take });
      }
      const tax = Math.round(taxable * Number(i.rate ?? 0.26));
      return {
        gross_gain_minor: gain,
        compensable_loss_minor: used,
        taxable_gain_minor: taxable,
        tax_minor: tax,
        net_gain_minor: gain - tax,
        effective_rate: gain > 0 ? tax / gain : 0,
        remaining_losses: remaining,
        expiring: [],
        disclaimer: "Anteprima: compensazione dalla minusvalenza più vecchia.",
      } as T;
    }

    case "analytics_property": {
      const i = (arg<Record<string, unknown>>(args, "input") ?? {}) as Record<string, unknown>;
      const current = Number(i.current_minor ?? 0) / 100;
      const purchase = Number(i.purchase_minor ?? 0) / 100;
      const rent = Number(i.annual_rent_minor ?? 0) / 100;
      const expenses = Number(i.annual_expenses_minor ?? 0) / 100;
      const mortgage = Number(i.mortgage_minor ?? 0) / 100;
      const years = Number(i.years ?? 10);
      const growth = Number(i.revaluation ?? 0.02);
      const inflation = Number(i.inflation ?? 0.02);
      const projected = current * Math.pow(1 + growth, years);
      return {
        label: String(i.label ?? "Immobile"),
        current_minor: Math.round(current * 100),
        projected_minor: Math.round(projected * 100),
        real_projected_minor: Math.round((projected / Math.pow(1 + inflation, years)) * 100),
        equity_minor: Math.round((current - mortgage) * 100),
        noi_minor: Math.round((rent - expenses) * 100),
        gross_yield: current > 0 ? rent / current : null,
        net_yield: current > 0 ? (rent - expenses) / current : null,
        ltv: current > 0 ? mortgage / current : null,
        value_gain_minor: Math.round((current - purchase) * 100),
        cagr: purchase > 0 ? Math.pow(current / purchase, 1 / 10) - 1 : null,
        share_of_net_worth: Number(i.net_worth_minor ?? 0) > 0 ? current / (Number(i.net_worth_minor) / 100) : null,
        warnings: ["Anteprima: valori indicativi, non il motore Rust."],
        missing: [],
      } as T;
    }

    case "analytics_vehicles": {
      const i = (arg<Record<string, unknown>>(args, "input") ?? {}) as Record<string, unknown>;
      const purchase = Number(i.purchase_minor ?? 0);
      const current = Number(i.current_minor ?? 0);
      return {
        label: String(i.label ?? "Veicolo"),
        purchase_minor: purchase,
        current_minor: current,
        depreciation_minor: purchase - current,
        depreciation_percent: purchase > 0 ? (current - purchase) / purchase : null,
        total_purchase_minor: purchase,
        total_current_minor: current,
        rule: "Anteprima: differenza fra acquisto e ultima valutazione.",
        missing: ["Anteprima: valori indicativi, non il motore Rust."],
      } as T;
    }

    case "analytics_credits": {
      const i = (arg<Record<string, unknown>>(args, "input") ?? {}) as Record<string, unknown>;
      const rows = (i.rows ?? []) as Record<string, unknown>[];
      const values = rows.map((row) => ({ on: String(row.valued_on ?? ""), value: Number(row.value_minor ?? 0) }));
      values.sort((a, b) => a.on.localeCompare(b.on));
      const initial = values[0]?.value ?? 0;
      const current = values[values.length - 1]?.value ?? 0;
      return {
        initial_minor: initial,
        current_minor: current,
        change_minor: current - initial,
        change_percent: initial !== 0 ? (current - initial) / initial : null,
        count: new Set(rows.map((row) => String(row.label ?? ""))).size,
        empty: rows.length === 0,
        rule: "Anteprima: somma delle valutazioni per credito.",
        missing: ["Anteprima: valori indicativi, non il motore Rust."],
      } as T;
    }

    case "analytics_portfolio": {
      const i = (arg<Record<string, unknown>>(args, "input") ?? {}) as Record<string, unknown>;
      const holdings = (i.holdings ?? []) as Record<string, unknown>[];
      const total = holdings.reduce((sum, row) => sum + Number(row.value_minor ?? 0), 0);
      const rows = holdings.map((row) => {
        const value = Number(row.value_minor ?? 0);
        return { label: String(row.label ?? ""), value_minor: value, weight: total > 0 ? value / total : 0 };
      });
      const hhiValue = rows.reduce((sum, row) => sum + row.weight * row.weight, 0);
      const contribution = Number(i.contribution_minor ?? 0);
      const totalAfter = total + contribution;
      const rebalance = holdings.map((row) => {
        const value = Number(row.value_minor ?? 0);
        const target = total * (Number(row.target_pct ?? 0) / 100);
        const deficit = Math.max(0, target - value);
        return {
          label: String(row.label ?? ""),
          current_minor: value,
          target_minor: Math.round(target),
          drift_minor: Math.round(value - target),
          add_minor: Math.round(deficit),
          weight_after: totalAfter > 0 ? (value + deficit) / totalAfter : 0,
        };
      });
      return {
        total_minor: total,
        rows,
        hhi: hhiValue,
        effective_positions: hhiValue > 0 ? 1 / hhiValue : 0,
        rebalance,
        contribution_minor: contribution,
        demo: true,
      } as T;
    }

    case "analytics_returns": {
      const i = (arg<Record<string, unknown>>(args, "input") ?? {}) as Record<string, unknown>;
      const flows = ((i.flows ?? []) as Record<string, unknown>[]).map((flow) => ({
        on: String(flow.on ?? ""),
        amount: Number(flow.amount_minor ?? 0) / 100,
      }));
      flows.sort((a, b) => a.on.localeCompare(b.on));
      let xirr: number | null = null;
      if (flows.length >= 2) {
        const invested = -flows.reduce((sum, flow) => sum + Math.min(0, flow.amount), 0);
        const gained = flows.reduce((sum, flow) => sum + flow.amount, 0) + invested;
        const first = new Date(flows[0].on).getTime();
        const last = new Date(flows[flows.length - 1].on).getTime();
        const years = Math.max(1 / 365, (last - first) / (365 * 86_400_000));
        xirr = invested > 0 ? Math.pow((invested + gained) / invested, 1 / years) - 1 : null;
      }
      const monthly = ((i.monthly_returns ?? []) as number[]).map(Number);
      const mean = monthly.length ? monthly.reduce((a, b) => a + b, 0) / monthly.length : 0;
      const variance = monthly.length > 1
        ? monthly.reduce((sum, value) => sum + (value - mean) ** 2, 0) / (monthly.length - 1)
        : 0;
      const vol = Math.sqrt(variance) * Math.sqrt(12);
      let peak = 1;
      let value = 1;
      let worst = 0;
      for (const item of monthly) {
        value *= 1 + item;
        peak = Math.max(peak, value);
        worst = Math.min(worst, value / peak - 1);
      }
      const nominal = Number(i.nominal ?? 0);
      const inflation = Number(i.inflation ?? 0);
      return {
        xirr,
        volatility: vol,
        sharpe: vol > 0 ? (mean * 12 - Number(i.risk_free ?? 0)) / vol : null,
        max_drawdown: worst,
        real_return: (1 + nominal) / (1 + inflation) - 1,
        periods_per_year: 12,
        missing: ["Anteprima: valori indicativi, non il motore Rust."],
        demo: true,
      } as T;
    }

    case "analytics_salary": {
      const i = (arg<Record<string, unknown>>(args, "input") ?? {}) as Record<string, unknown>;
      const gross = Number(i.gross_annual_minor ?? 0);
      const inps = Math.round(gross * Number(i.inps_pct ?? 9.19) / 100);
      const taxable = gross - inps;
      const irpef = Math.round(taxable * 0.23);
      const regional = Math.round(taxable * Number(i.regional_pct ?? 1.23) / 100);
      const municipal = Math.round(taxable * Number(i.municipal_pct ?? 0.8) / 100);
      const net = gross - inps - irpef - regional - municipal;
      const months = Number(i.months ?? 13);
      return {
        gross_minor: gross,
        contributions_minor: inps,
        taxable_minor: taxable,
        irpef_minor: irpef,
        regional_minor: regional,
        municipal_minor: municipal,
        net_minor: net,
        net_monthly_minor: months > 0 ? Math.round(net / months) : 0,
        effective_rate_pct: gross > 0 ? (gross - net) / gross * 100 : 0,
        rule: "Anteprima: IRPEF a scaglioni, addizionali e contributi.",
        missing: ["Anteprima: valori indicativi, non il motore Rust."],
      } as T;
    }

    case "analytics_rentbuy": {
      const i = (arg<Record<string, unknown>>(args, "input") ?? {}) as Record<string, unknown>;
      const price = Number(i.price_minor ?? 0) / 100;
      const down = Math.min(price, Number(i.down_payment_minor ?? 0) / 100);
      const loan = price - down;
      const rate = Number(i.mortgage_rate_pct ?? 3.5) / 100 / 12;
      const months = Number(i.mortgage_years ?? 25) * 12;
      const payment = rate > 0 ? loan * rate / (1 - Math.pow(1 + rate, -months)) : loan / months;
      const years = Number(i.horizon_years ?? 20);
      const buyerFinal = price * Math.pow(1 + Number(i.property_growth_pct ?? 2) / 100, years) - loan * 0.6;
      const renterFinal = down * Math.pow(1 + Number(i.invest_return_pct ?? 5) / 100, years);
      return {
        payment_minor: Math.round(payment * 100),
        buyer_monthly_minor: Math.round((payment + price * Number(i.maintenance_pct ?? 1) / 100 / 12) * 100),
        buyer_final_minor: Math.round(buyerFinal * 100),
        renter_final_minor: Math.round(renterFinal * 100),
        difference_minor: Math.round((buyerFinal - renterFinal) * 100),
        break_even_year: null,
        winner: buyerFinal >= renterFinal ? "buy" : "rent",
        rule: "Anteprima: confronto semplificato acquisto contro affitto.",
        missing: ["Anteprima: valori indicativi, non il motore Rust."],
      } as T;
    }

    case "analytics_dti": {
      const i = (arg<Record<string, unknown>>(args, "input") ?? {}) as Record<string, unknown>;
      const income = Number(i.monthly_income_minor ?? 0);
      const installments = ((i.installments_minor ?? []) as number[]).map(Number);
      const total = installments.reduce((a, b) => a + b, 0);
      const ratio = income > 0 ? total / income * 100 : 0;
      return {
        total_minor: total,
        count: installments.length,
        ratio_pct: ratio,
        state: ratio > Number(i.threshold_pct ?? 35) ? "high" : ratio > 30 ? "watch" : "ok",
        threshold_pct: Number(i.threshold_pct ?? 35),
        max_installment_minor: income > 0 ? Math.round(income * 0.35) : 0,
        headroom_minor: Math.max(0, Math.round(income * 0.35) - total),
        rule: "Anteprima: rapporto rate su reddito mensile.",
        missing: ["Anteprima: valori indicativi, non il motore Rust."],
      } as T;
    }

    case "analytics_payoff": {
      const i = (arg<Record<string, unknown>>(args, "input") ?? {}) as Record<string, unknown>;
      const debts = ((i.debts ?? []) as Record<string, unknown>[]).map((row) => ({
        name: String(row.name ?? ""),
        balance: Number(row.balance_minor ?? 0),
        rate: Number(row.rate_pct ?? 0),
        minimum: Number(row.minimum_minor ?? 0),
      }));
      const extra = Number(i.extra_minor ?? 0);
      const simulate = (ordered: typeof debts, add: number) => {
        let months = 0;
        let interest = 0;
        let open = ordered.map((debt) => ({ ...debt }));
        while (open.some((debt) => debt.balance > 0) && months < 600) {
          months += 1;
          let budget = extra + add;
          for (const debt of open) {
            if (debt.balance <= 0) continue;
            debt.balance += debt.balance * debt.rate / 100 / 12;
            const pay = debt.minimum + budget;
            const used = Math.min(pay, debt.balance);
            debt.balance -= used;
            budget = 0;
            interest += used;
          }
        }
        return { months, interest: Math.round(interest) };
      };
      const snowball = simulate([...debts].sort((a, b) => a.balance - b.balance), extra);
      const avalanche = simulate([...debts].sort((a, b) => b.rate - a.rate), extra);
      const minimum = simulate(debts, 0);
      const plan = (strategy: string, value: { months: number; interest: number }) => ({
        strategy,
        months: value.months,
        interest_minor: value.interest,
        paid_minor: value.interest,
        order: debts.map((debt) => debt.name),
        closed: true,
      });
      return {
        snowball: plan("snowball", snowball),
        avalanche: plan("avalanche", avalanche),
        minimum_only: plan("minimum", minimum),
        best: avalanche.interest <= snowball.interest ? "avalanche" : "snowball",
        interest_saved_minor: Math.max(0, minimum.interest - Math.min(snowball.interest, avalanche.interest)),
        months_saved: Math.max(0, minimum.months - Math.min(snowball.months, avalanche.months)),
        total_balance_minor: debts.reduce((sum, debt) => sum + debt.balance, 0),
        rule: "Anteprima: confronto fra palla di neve e valanga.",
        missing: ["Anteprima: valori indicativi, non il motore Rust."],
      } as T;
    }

    case "analytics_coverage": {
      const i = (arg<Record<string, unknown>>(args, "input") ?? {}) as Record<string, unknown>;
      const essential = Number(i.essential_annual_minor ?? 0);
      const debtsAmount = Number(i.debts_minor ?? 0);
      const policies = (i.policies ?? []) as Record<string, unknown>[];
      const needs = [
        { kind: "disability", need: essential * 15 },
        { kind: "life", need: debtsAmount + essential * 5 },
        { kind: "liability", need: 1_000_000_00 },
      ];
      const rows = needs.map((need) => {
        const coverage = policies
          .filter((policy) => String(policy.kind) === need.kind)
          .reduce((sum, policy) => sum + Number(policy.capital_minor ?? 0), 0);
        const gap = Math.max(0, need.need - coverage);
        return {
          kind: need.kind,
          need_minor: need.need,
          coverage_minor: coverage,
          gap_minor: gap,
          status: gap === 0 ? "coperto" : coverage > 0 ? "parziale" : "scoperto",
          premium_minor: policies
            .filter((policy) => String(policy.kind) === need.kind)
            .reduce((sum, policy) => sum + Number(policy.premium_minor ?? 0), 0),
        };
      });
      return {
        rows,
        total_premium_minor: rows.reduce((sum, row) => sum + row.premium_minor, 0),
        gaps: rows.filter((row) => row.gap_minor > 0).length,
        rule: "Anteprima: bisogni per invalidità, vita e responsabilità civile.",
      } as T;
    }

    case "analytics_mifid": {
      const i = (arg<Record<string, unknown>>(args, "input") ?? {}) as Record<string, unknown>;
      const risk = Math.max(1, Math.min(7, Number(i.risk_tolerance ?? 4)));
      const instrument = Math.max(1, Math.min(7, Number(i.instrument_risk ?? 4)));
      return {
        client_score: risk,
        client_category: risk <= 2 ? "Prudente" : risk <= 4 ? "Equilibrato" : "Dinamico",
        portfolio_class: instrument,
        adequacy: instrument <= risk ? "adequate" : "not_adequate",
        adequacy_label: instrument <= risk ? "Adeguato" : "Non adeguato",
        classified_weight: 1,
        max_loss_minor: Math.round(Number(i.instrument_value_minor ?? 0) * 0.2),
        max_loss_ratio: 0.2,
        liquidity_months: Number(i.expenses_minor ?? 0) > 0 ? (Number(i.liquidity_minor) / (Number(i.expenses_minor) / 12)) : null,
        reasons: ["Anteprima: confronto fra tolleranza e rischio dello strumento."],
      } as T;
    }

    case "analytics_backtest": {
      const i = (arg<Record<string, unknown>>(args, "input") ?? {}) as Record<string, unknown>;
      const share = Math.min(10000, Number(i.equity_share_bp ?? 6000)) / 10000;
      const rows = [];
      let index = 100;
      let peak = 100;
      let worst = 0;
      for (let year = 1990; year <= 2024; year += 1) {
        const portfolio = share * 0.10 + (1 - share) * 0.04 + Math.sin(year) * 0.05;
        index *= 1 + portfolio;
        peak = Math.max(peak, index);
        worst = Math.min(worst, index / peak - 1);
        rows.push({ year, portfolio, sp500: 0.1, msci_world: 0.08, drawdown: index / peak - 1 });
      }
      return {
        first_year: 1990,
        last_year: 2024,
        portfolio_cagr: Math.pow(index / 100, 1 / 35) - 1,
        sp500_cagr: 0.09,
        msci_cagr: 0.07,
        max_drawdown: worst,
        max_drawdown_year: 2008,
        median_window_cagr: 0.06,
        best_year: [1995, 0.3],
        worst_year: [2008, -0.3],
        rows,
        quote: "Anteprima",
        missing: ["Anteprima: serie indicativa, non i dati del motore."],
      } as T;
    }

    case "analytics_currency": {
      const i = (arg<Record<string, unknown>>(args, "input") ?? {}) as Record<string, unknown>;
      const rows = (i.rows ?? []) as Record<string, unknown>[];
      const rates: Record<string, number> = { EUR: 1, USD: 0.92, GBP: 1.17, CHF: 1.04, JPY: 0.006 };
      const converted = rows.map((row) => {
        const currency = String(row.currency ?? "EUR").toUpperCase();
        const rate = rates[currency] ?? null;
        const native = Number(row.native_value_minor ?? 0);
        return {
          name: String(row.name ?? ""),
          currency,
          base_value_minor: rate ? Math.round(native * rate) : null,
          weight: 0,
          rate,
          local_return: Number(row.native_cost_minor ?? 0) > 0 ? native / Number(row.native_cost_minor) - 1 : null,
        };
      });
      const total = converted.reduce((sum, row) => sum + (row.base_value_minor ?? 0), 0);
      for (const row of converted) row.weight = total > 0 ? (row.base_value_minor ?? 0) / total : 0;
      const foreign = converted.filter((row) => row.currency !== "EUR").reduce((sum, row) => sum + (row.base_value_minor ?? 0), 0);
      return {
        total_value_minor: total,
        foreign_value_minor: foreign,
        foreign_share: total > 0 ? foreign / total : 0,
        covered_share: 1,
        weighted_fx_effect: 0,
        rows: converted,
        rule: "Anteprima: cambio indicativo, non la tabella del motore.",
        missing: ["Anteprima: valori indicativi, non il motore Rust."],
      } as T;
    }

    case "analytics_debt": {
      const i = (arg<Record<string, unknown>>(args, "input") ?? {}) as Record<string, unknown>;
      const principal = Number(i.principal_minor ?? 0) / 100;
      const rate = Number(i.annual_rate ?? 0.035) / 12;
      const months = Number(i.months ?? 240);
      const payment = rate > 0 ? principal * rate / (1 - Math.pow(1 + rate, -months)) : principal / months;
      const paid = Math.min(months, Math.max(0, Number(String(i.as_of ?? "").slice(0, 4)) - Number(String(i.start ?? "").slice(0, 4))) * 12);
      let balance = principal;
      for (let index = 0; index < paid; index += 1) {
        const interest = balance * rate;
        balance = Math.max(0, balance - (payment - interest));
      }
      const early = Number(i.extra_minor ?? 0) / 100;
      const newRate = Number(i.new_rate ?? 0.045) / 12;
      const newPayment = balance > 0 && newRate > 0 ? balance * newRate / (1 - Math.pow(1 + newRate, -(months - paid))) : payment;
      return {
        payment_minor: Math.round(payment * 100),
        paid,
        remaining: months - paid,
        outstanding_minor: Math.round(balance * 100),
        interest_remaining_minor: Math.round(balance * rate * (months - paid) * 0.6 * 100),
        next_due: null,
        next_payment_minor: Math.round(payment * 100),
        early_residual_minor: Math.round(Math.max(0, balance - early) * 100),
        early_interest_saved_minor: Math.round(Math.max(0, early * rate * 12) * 100),
        early_new_months: Math.max(1, months - paid - Math.round(early / payment)),
        rate_interest_delta_minor: Math.round((newPayment - payment) * (months - paid) * 100),
        rate_new_payment_minor: Math.round(newPayment * 100),
      } as T;
    }

    case "transfer_export": {
      const password = String(arg(args, "password") ?? "");
      if (password.length < 8) throw new Error("password troppo corta");
      const fake = `CIFRABAK anteprima demo ${new Date().toISOString()} ${password.length} password`;
      const bytes = new TextEncoder().encode(fake);
      let latin = "";
      for (const byte of bytes) latin += String.fromCharCode(byte);
      return {
        file_name: "cifra-archivio.cifrabak",
        sha256: "4f".repeat(32),
        size_bytes: bytes.length,
        data_base64: btoa(latin),
      } as T;
    }

    case "transfer_prepare": {
      if (!arg(args, "dataBase64")) throw new Error("file mancante");
      if (String(arg(args, "password") ?? "").length < 8) throw new Error("password troppo corta");
      return {
        token: "demo-import-token",
        sha256: "4f".repeat(32),
        size_bytes: 512,
        db_bytes: 400,
        keys_bytes: 112,
        replaces_existing: true,
      } as T;
    }

    case "transfer_confirm": {
      if (String(arg(args, "token") ?? "") !== "demo-import-token") {
        throw new Error("conferma non valida: ricomincia l'importazione");
      }
      return {
        sha256: "4f".repeat(32),
        size_bytes: 512,
        accounts: 1,
        documents: 1,
        restored: true,
      } as T;
    }

    case "transfer_cancel":
      return undefined as T;

    case "sync_start":
      syncPolls = 0;
      return {
        code: "482913",
        key: "0123456789abcdef0123456789abcdef",
        host: "192.168.1.24",
        port: 51820,
        ttl_seconds: 180,
      } as T;

    case "sync_status":
      syncPolls += 1;
      return {
        delivered: syncPolls > 1,
        closed: syncPolls > 1,
        error: null,
      } as T;

    case "sync_cancel":
      return undefined as T;

    case "sync_prepare": {
      if (!arg(args, "host") || !arg(args, "port")) throw new Error("indirizzo mancante");
      if (String(arg(args, "password") ?? "").length < 8) throw new Error("password troppo corta");
      return {
        token: "demo-import-token",
        sha256: "4f".repeat(32),
        size_bytes: 512,
        db_bytes: 400,
        keys_bytes: 112,
        replaces_existing: true,
      } as T;
    }

    case "vault_documents":
      return [
        {
          id: "doc-demo",
          title: "gestione denaro 2026",
          kind: "other",
          kind_label: "Altro",
          note: "Anteprima",
          file_name: "gestione denaro 2026.xlsx",
          mime: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
          size_bytes: 42,
          sha256: "ab".repeat(32),
          created_at: "2026-12-15",
        },
      ] as T;

    case "vault_document_download": {
      if (String(arg(args, "id") ?? "") !== "doc-demo") throw new Error("documento non trovato");
      const bytes = new TextEncoder().encode("foglio demo di sola lettura");
      let latin = "";
      for (const byte of bytes) latin += String.fromCharCode(byte);
      return {
        id: "doc-demo",
        file_name: "gestione denaro 2026.xlsx",
        mime: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        size_bytes: bytes.length,
        sha256: "ab".repeat(32),
        data_base64: btoa(latin),
      } as T;
    }

    case "investments_accounts":
      return [
        { id: "acc-titoli", name: "Titoli", kind: "security_holding" },
        ...state.accounts.map((account) => ({ id: account.id, name: account.name, kind: "asset" })),
      ] as T;

    case "investments_overview": {
      const lines = demoLines();
      return {
        as_of: String(arg(args, "asOf") ?? iso(now)),
        base: "EUR",
        lines,
        accounts: [{ id: "acc-titoli", label: "Titoli" }],
        kinds: [{ id: "etf", label: "ETF" }],
        currencies: [{ id: "EUR", label: "EUR" }],
        total_value: money(26_500_00),
        total_cost: money(24_000_00),
        unrealized_gain: money(2_500_00),
        realized_gain: money(120_00),
        matching: lines.length,
        limit: 200,
        truncated: false,
        empty: null,
        rule: "Anteprima: valori dimostrativi, motore Rust non disponibile.",
      } as T;
    }

    case "investments_operations": {
      const rows = [
        { id: "op-1", on: daysAgo(9), kind: "buy", kind_label: "Acquisto", security_id: "sec-csspx", security_name: "iShares Core S&P 500", security_currency: "EUR", account: "Titoli", quantity: "10", unit_price: "295.00", ratio: null, amount: money(2_950_00), fees: money(9_50), memo: "PAC", entry_id: "e1" },
        { id: "op-2", on: daysAgo(21), kind: "sell", kind_label: "Vendita", security_id: "sec-spxs", security_name: "Invesco S&P 500", security_currency: "EUR", account: "Titoli", quantity: "5", unit_price: "264.00", ratio: null, amount: money(1_320_00), fees: money(5_00), memo: "", entry_id: "e2" },
        { id: "op-3", on: daysAgo(33), kind: "dividend", kind_label: "Dividendo", security_id: "sec-csspx", security_name: "iShares Core S&P 500", security_currency: "EUR", account: "Titoli", quantity: null, unit_price: null, ratio: null, amount: money(86_40), fees: null, memo: "Stacco", entry_id: "e3" },
      ];
      return {
        from: `${new Date().getFullYear()}-01-01`,
        to: iso(now),
        base: "EUR",
        rows,
        kinds: [{ id: "buy", label: "Acquisto" }],
        accounts: [{ id: "acc-titoli", label: "Titoli" }],
        securities: demoLines().map((line) => ({ id: line.security_id, label: line.name })),
        range: "year",
        ranges: [],
        matching: rows.length,
        limit: 200,
        truncated: false,
        purchase_total: money(2_950_00),
        sale_total: money(1_320_00),
        income_total: money(86_40),
        fees_total: money(14_50),
        empty: null,
        rule: "Anteprima: valori dimostrativi.",
        missing: [],
      } as T;
    }

    case "investments_lots": {
      const rows = demoLines().map((line, index) => ({
        id: `lot-${index}`,
        security_id: line.security_id,
        security_name: line.name,
        account: "Titoli",
        acquired_on: daysAgo(120 + index * 30),
        quantity_open: line.quantity,
        quantity_disposed: "0",
        unit_cost: line.average_cost,
        cost_currency: "EUR",
        cost: line.cost,
        market_value: line.market_value,
        unrealized_gain: line.unrealized_gain,
        realized_gain: money(0),
        method: "fifo",
        method_label: "FIFO",
        status: "open",
        priced: true,
      }));
      return {
        as_of: iso(now),
        base: "EUR",
        rows,
        accounts: [],
        securities: [],
        matching: rows.length,
        limit: 200,
        truncated: false,
        open_count: rows.length,
        closed_count: 0,
        open_cost: money(24_000_00),
        open_value: money(26_500_00),
        unrealized_gain: money(2_500_00),
        realized_gain: money(120_00),
        empty: null,
        rule: "Anteprima: valori dimostrativi.",
        missing: [],
      } as T;
    }

    case "investments_allocation":
      return {
        as_of: iso(now),
        base: "EUR",
        total_value: money(26_500_00),
        dimensions: [
          {
            dimension: "asset_class",
            label: "Classe di attività",
            method: "diretto",
            slices: [
              { label: "Azioni", value: money(18_500_00), weight: "0.6981" },
              { label: "Obbligazioni", value: money(8_000_00), weight: "0.3019" },
            ],
          },
          {
            dimension: "region",
            label: "Area",
            method: "diretto",
            slices: [{ label: "Stati Uniti", value: money(26_500_00), weight: "1" }],
          },
        ],
        concentration: { hhi: "0,39", effective_positions: "2,6", positions: 3 },
        missing: [],
        empty: false,
        rule: "Anteprima: valori dimostrativi.",
        issuer_note: "L'emittente è dichiarato solo quando conosciuto.",
      } as T;

    case "investments_rebalance":
    case "investments_targets_set":
      return {
        as_of: iso(now),
        base: "EUR",
        total_value: money(26_500_00),
        total_after: money(27_500_00),
        contribution: money(1_000_00),
        lines: [
          { label: "Azioni", current: money(18_500_00), current_weight: "0.6981", target_weight: "0.7", target_now: money(18_550_00), drift: money(-50_00), drift_points: "-0.0019", flagged: false, add: money(500_00), weight_after: "0.6909", buy_full: money(550_00), sell_full: money(0) },
          { label: "Obbligazioni", current: money(8_000_00), current_weight: "0.3019", target_weight: "0.3", target_now: money(7_950_00), drift: money(50_00), drift_points: "0.0019", flagged: false, add: money(500_00), weight_after: "0.3091", buy_full: money(0), sell_full: money(50_00) },
        ],
        targets: [{ label: "Azioni", weight: "0,7" }, { label: "Obbligazioni", weight: "0,3" }],
        available_classes: ["Azioni", "Obbligazioni"],
        empty: false,
        targets_missing: false,
        rule: "Anteprima: valori dimostrativi.",
        missing: [],
      } as T;

    case "investments_performance":
      return {
        from: daysAgo(365),
        to: iso(now),
        base: "EUR",
        start_value: money(22_400_00),
        end_value: money(26_500_00),
        net_flows: money(2_400_00),
        income: money(186_40),
        fees: money(34_00),
        twr: "8,42%",
        twr_annualized: "8,42%",
        mwr: "8,10%",
        mwr_period: "1 anno",
        net_return: "8,10%",
        net_return_period: "1 anno",
        inflation: "2,00%",
        real_return: "6,30%",
        cost_impact: "0,13%",
        attribution: {
          starting_value: money(22_400_00),
          ending_value: money(26_500_00),
          net_flows: money(2_400_00),
          price_effect: money(1_700_00),
          income: money(186_40),
          fx_effect: money(0),
          costs: money(-34_00),
          taxes: money(-31_00),
          residual: money(0),
        },
        benchmark: null,
        periods: [
          { start: daysAgo(365), end: daysAgo(270), twr: "2,10%", benchmark_return: null, difference: null },
          { start: daysAgo(270), end: daysAgo(180), twr: "1,80%", benchmark_return: null, difference: null },
          { start: daysAgo(180), end: daysAgo(90), twr: "2,90%", benchmark_return: null, difference: null },
          { start: daysAgo(90), end: iso(now), twr: "1,40%", benchmark_return: null, difference: null },
        ],
        rule: "Anteprima: valori dimostrativi.",
        missing: [],
      } as T;

    case "investments_realized":
      return {
        year: new Date().getFullYear(),
        as_of: iso(now),
        base: "EUR",
        realizations: [
          { date: daysAgo(21), name: "Invesco S&P 500", quantity: "5", proceeds: money(1_320_00), cost: money(1_200_00), gain: money(120_00) },
        ],
        realized_gains: money(120_00),
        realized_losses: money(0),
        net_realized: money(120_00),
        latent_gains: money(2_500_00),
        latent_losses: money(0),
        net_latent: money(2_500_00),
        prior_losses: [],
        remaining_losses: [],
        compensable_loss: null,
        taxable_gain: money(120_00),
        tax_debit: money(31_20),
        tax_credit: null,
        carry_years: 4,
        rule_info: { year: new Date().getFullYear(), status: "verified", source: null, verified_on: null, verified_by: null, notes: null, capital_gains_rate: "0.26", stamp_duty_rate: null, ivafe_rate: null },
        rule: "Anteprima: valori dimostrativi.",
        missing: [],
        empty: false,
      } as T;

    case "investments_annual_tax":
      return {
        year: new Date().getFullYear(),
        as_of: iso(now),
        base: "EUR",
        realized_gains: money(120_00),
        realized_losses: money(0),
        net_realized: money(120_00),
        income: money(186_40),
        financial_assets: money(26_500_00),
        foreign_financial_assets: money(0),
        capital_gains_tax: money(31_20),
        stamp_duty: money(53_00),
        ivafe: money(0),
        total_tax: money(84_20),
        rule_info: { year: new Date().getFullYear(), status: "verified", source: null, verified_on: null, verified_by: null, notes: null, capital_gains_rate: "0.26", stamp_duty_rate: "0.002", ivafe_rate: null },
        rule: "Anteprima: valori dimostrativi.",
        missing: [],
        empty: false,
      } as T;

    case "investments_sell_today":
      return {
        year: new Date().getFullYear(),
        as_of: iso(now),
        base: "EUR",
        lines: demoLines().map((line) => ({
          name: line.name,
          account: "Titoli",
          acquired_on: daysAgo(180),
          quantity: line.quantity,
          market_value: line.market_value,
          cost: line.cost,
          gain: line.unrealized_gain,
          priced: true,
        })),
        lots: 3,
        total_value: money(26_500_00),
        total_cost: money(24_000_00),
        net_latent: money(2_500_00),
        latent_gains: money(2_500_00),
        latent_losses: money(0),
        prior_losses: [],
        compensable_loss: null,
        taxable_gain: money(2_500_00),
        tax_due: money(650_00),
        net_after_tax: money(25_850_00),
        rate: "0,26",
        rule_info: { year: new Date().getFullYear(), status: "verified", source: null, verified_on: null, verified_by: null, notes: null, capital_gains_rate: "0.26", stamp_duty_rate: null, ivafe_rate: null },
        rule: "Anteprima: valori dimostrativi.",
        empty: false,
        missing: [],
      } as T;

    case "investments_security_add":
      return `sec-${Date.now()}` as T;

    case "investments_price_add":
    case "investments_operation_add":
      return undefined as T;

    case "investments_security_account_add":
      return "acc-titoli" as T;

    case "widget_accounts":
      return [
        { id: "acc-1", name: "Conto corrente", balance_minor: 412_500, balance_text: "4.125,00 €" },
        { id: "acc-2", name: "Conto deposito", balance_minor: 900_000, balance_text: "9.000,00 €" },
        { id: "acc-3", name: "Carta", balance_minor: 86_300, balance_text: "863,00 €" },
      ] as T;

    case "widget_selection":
      return ["acc-2", "acc-1"] as T;

    case "widget_selection_set": {
      const ids = ((args as { ids?: string[] })?.ids ?? []) as string[];
      return ids.slice(0, 4) as T;
    }

    case "widget_snapshot":
      return {
        version: 1,
        generated_at: new Date().toISOString(),
        as_of: iso(now),
        currency: "EUR",
        liquidity_total_minor: 1_398_800,
        liquidity_total_text: "13.988,00 €",
        accounts: [
          { id: "acc-2", name: "Conto deposito", balance_minor: 900_000, balance_text: "9.000,00 €" },
          { id: "acc-1", name: "Conto corrente", balance_minor: 412_500, balance_text: "4.125,00 €" },
        ],
        selected: ["acc-2", "acc-1"],
        portfolio: {
          value_minor: 26_500_00,
          value_text: "26.500,00 €",
          cost_minor: 24_000_00,
          gain_minor: 2_500_00,
          gain_text: "2.500,00 €",
          gain_pct: "+10,4%",
          holdings: demoLines().slice(0, 5).map((line) => ({
            name: line.name,
            kind: line.kind_label,
            value_minor: line.market_value.minor,
            weight: line.weight,
          })),
          series: Array.from({ length: 6 }, (_, index) => ({
            date: daysAgo((5 - index) * 7),
            value_minor: 24_000_00 + index * 500_00,
          })),
          empty: false,
        },
      } as T;

    case "scriptable_status":
    case "scriptable_set_level": {
      if (command === "scriptable_set_level") {
        demoScriptableLevel = String((args as { level?: string })?.level ?? "off");
      }
      const enabled = demoScriptableLevel !== "off";
      return {
        enabled,
        running: enabled,
        level: demoScriptableLevel,
        port: enabled ? 47811 : 0,
        url: enabled ? "http://127.0.0.1:47811/scriptable/v1/snapshot" : "",
        token: enabled ? "00".repeat(32) : "",
        requests: 0,
        last_request: null,
      } as T;
    }

    case "scriptable_rotate_token":
      return {
        enabled: demoScriptableLevel !== "off",
        running: demoScriptableLevel !== "off",
        level: demoScriptableLevel,
        port: demoScriptableLevel !== "off" ? 47811 : 0,
        url: demoScriptableLevel !== "off" ? "http://127.0.0.1:47811/scriptable/v1/snapshot" : "",
        token: "11".repeat(32),
        requests: 0,
        last_request: null,
      } as T;

    case "quotes_consent":
      return false as T;

    case "quotes_consent_set":
      return Boolean((args as { allowed?: boolean })?.allowed) as T;

    case "quotes_refresh":
      return {
        allowed: false,
        updated: 0,
        failed: 0,
        skipped: 0,
        messages: ["Anteprima: la rete resta spenta, prezzi demo invariati."],
        fetched_at: new Date().toISOString(),
      } as T;

    default:
      throw new Error(`Comando non disponibile in anteprima: ${command}`);
  }
}
