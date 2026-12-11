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

    default:
      throw new Error(`Comando non disponibile in anteprima: ${command}`);
  }
}
