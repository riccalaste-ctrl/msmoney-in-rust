// Cifra Mobile: finanze personali sul telefono.
// Nessuna logica di dominio qui: ogni scrittura passa da `api.ts` (comandi
// Tauri, oppure mock in memoria nell'anteprima browser).
import * as api from "./api";

const app = document.getElementById("app")!;

if (api.demoMode) {
  document.body.classList.add("demo-mode");
  const bar = document.createElement("p");
  bar.className = "demo";
  bar.textContent = "Anteprima browser: dati finti, nessun file reale";
  document.body.prepend(bar);
}

type Screen =
  | "home"
  | "register"
  | "form"
  | "accounts"
  | "categories"
  | "reports"
  | "more"
  | "queue"
  | "import";

type FormKind = "expense" | "income" | "transfer" | "opening";

interface Draft {
  mode: "add" | "edit";
  id: string | null;
  queueId: string | null;
  kind: FormKind;
  amount: string;
  accountId: string;
  categoryId: string;
  date: string;
  merchant: string;
  memo: string;
  transferId: string;
}

interface ImportRow {
  date: string;
  amount_minor: number;
  description: string;
}

let status: api.VaultStatus | null = null;
let recovery: string | null = null;
let screen: Screen = "home";
let message: { kind: "ok" | "err"; text: string } | null = null;

let month = currentMonth();
let search = "";
let accounts: api.Account[] = [];
let categories: api.Category[] = [];
let txs: api.Tx[] = [];
let summary: api.Summary = { income_minor: 0, expense_minor: 0, net_minor: 0, categories: [] };
let trend: api.TrendPoint[] = [];
let budgets: api.Budget[] = [];
let queue: api.QueueView = { events: [], issues: [] };

let draft: Draft | null = null;
let formReturn: Screen = "home";
let formError = "";
let catKind: "expense" | "income" = "expense";
let renameId: string | null = null;
let importText = "";
let importRows: ImportRow[] = [];

/* ---------- formattazione ---------- */

function esc(text: string): string {
  return text.replace(/[&<>"']/g, (char) => `&#${char.charCodeAt(0)};`);
}

function fmt(minor: number): string {
  return `${(Math.abs(minor) / 100).toLocaleString("it-IT", {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  })} €`;
}

function signedFmt(minor: number): string {
  return `${minor < 0 ? "−" : ""}${fmt(minor)}`;
}

function parseAmount(raw: string): number {
  let text = raw.trim().replace(/\s/g, "").replace("€", "");
  if (text.includes(",") && text.includes(".")) text = text.replace(/\./g, "");
  return Number(text.replace(",", "."));
}

function currentMonth(): string {
  const date = new Date();
  return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, "0")}`;
}

function todayIso(): string {
  const date = new Date();
  return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, "0")}-${String(
    date.getDate(),
  ).padStart(2, "0")}`;
}

function monthBounds(value: string): { from: string; to: string } {
  const [year, monthNumber] = value.split("-").map(Number);
  const start = new Date(year, monthNumber - 1, 1);
  const end = new Date(year, monthNumber, 0);
  const iso = (date: Date): string =>
    `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, "0")}-${String(
      date.getDate(),
    ).padStart(2, "0")}`;
  return { from: iso(start), to: iso(end) };
}

function shiftMonth(value: string, delta: number): string {
  const [year, monthNumber] = value.split("-").map(Number);
  const date = new Date(year, monthNumber - 1 + delta, 1);
  return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, "0")}`;
}

function monthLabel(value: string): string {
  const [year, monthNumber] = value.split("-").map(Number);
  return new Date(year, monthNumber - 1, 1).toLocaleDateString("it-IT", {
    month: "long",
    year: "numeric",
  });
}

function dayLabel(value: string): string {
  const today = todayIso();
  if (value === today) return "Oggi";
  const yesterday = new Date();
  yesterday.setDate(yesterday.getDate() - 1);
  const iso = `${yesterday.getFullYear()}-${String(yesterday.getMonth() + 1).padStart(2, "0")}-${String(
    yesterday.getDate(),
  ).padStart(2, "0")}`;
  if (value === iso) return "Ieri";
  const date = new Date(`${value}T12:00:00`);
  if (Number.isNaN(date.getTime())) return value;
  return date.toLocaleDateString("it-IT", { weekday: "short", day: "2-digit", month: "short" });
}

function totalBalance(): number {
  return accounts.reduce(
    (sum, account) => sum + (account.kind === "liability" ? -account.balance_minor : account.balance_minor),
    0,
  );
}

function messageHtml(): string {
  if (!message) return "";
  return `<p class="notice ${message.kind}" role="status">${esc(message.text)}</p>`;
}

/* ---------- dati ---------- */

async function refreshAll(): Promise<void> {
  if (!status?.unlocked) {
    accounts = [];
    categories = [];
    txs = [];
    budgets = [];
    return;
  }
  const { from, to } = monthBounds(month);
  const [nextAccounts, nextCategories, nextTxs, nextSummary, nextTrend, nextBudgets, nextQueue] =
    await Promise.all([
      api.accounts(),
      api.categories(from, to),
      api.transactions(from, to, search),
      api.summary(from, to),
      api.trend(6),
      api.budgets(month),
      api.pendingEvents(),
    ]);
  accounts = nextAccounts;
  categories = nextCategories;
  txs = nextTxs;
  summary = nextSummary;
  trend = nextTrend;
  budgets = nextBudgets;
  queue = nextQueue;
}

async function refreshTransactions(): Promise<void> {
  if (!status?.unlocked) return;
  const { from, to } = monthBounds(month);
  txs = await api.transactions(from, to, search);
}

async function run(task: () => Promise<void>): Promise<void> {
  try {
    await task();
    render();
  } catch (cause) {
    message = { kind: "err", text: cause instanceof Error ? cause.message : String(cause) };
    render();
  }
}

function succeed(text: string): void {
  message = { kind: "ok", text };
}

/* ---------- elementi comuni ---------- */

function header(): string {
  const back: Partial<Record<Screen, Screen>> = {
    categories: "more",
    reports: "more",
    queue: "more",
    import: "more",
    form: formReturn,
  };
  const target = back[screen];
  return `
    <header class="top">
      ${
        target
          ? `<button class="icon" data-act="back" data-screen="${target}" aria-label="Indietro">‹</button>
             <span class="brand small">Cifra</span>`
          : `<span class="brand">Cifra</span>`
      }
      ${status?.unlocked ? `<button class="ghost" data-act="lock">Blocca</button>` : ""}
    </header>`;
}

function navBar(): string {
  if (!status?.unlocked || screen === "form") return "";
  const items: { screen: Screen; label: string; mark: string }[] = [
    { screen: "home", label: "Panoramica", mark: "◈" },
    { screen: "register", label: "Movimenti", mark: "≡" },
    { screen: "accounts", label: "Conti", mark: "▦" },
    { screen: "more", label: "Altro", mark: "⋯" },
  ];
  return `<nav class="tabs">
    ${items
      .map(
        (item) => `
      <button class="tab ${screen === item.screen ? "on" : ""}" data-act="nav" data-screen="${item.screen}">
        <span class="tab-mark" aria-hidden="true">${item.mark}</span>
        <span class="tab-label">${item.label}</span>
      </button>`,
      )
      .join("")}
    <button class="tab add" data-act="new" aria-label="Nuovo movimento">
      <span class="tab-mark" aria-hidden="true">＋</span>
      <span class="tab-label">Aggiungi</span>
    </button>
  </nav>`;
}

/* ---------- accesso ---------- */

function gateScreen(): string {
  const exists = status?.exists === true;
  return `
    <section class="gate">
      <span class="brand big">Cifra</span>
      <h1>${exists ? "Sblocca l'archivio" : "Crea l'archivio"}</h1>
      <p class="muted">${
        exists
          ? "Le chiavi restano sul telefono. Nessun server, nessun cloud."
          : "Password locale con Argon2id. Ricevi una chiave di recupero: senza di essa i dati non si recuperano se cambi firma dell'app."
      }</p>
      ${messageHtml()}
      <form data-form="${exists ? "unlock" : "create"}" class="card">
        <label>Password
          <input type="password" name="password" required minlength="8" autocomplete="${
            exists ? "current-password" : "new-password"
          }" />
        </label>
        ${
          exists
            ? ""
            : `<label>Ripeti la password
                 <input type="password" name="confirm" required minlength="8" autocomplete="new-password" />
               </label>`
        }
        <button type="submit">${exists ? "Sblocca" : "Crea archivio"}</button>
      </form>
      ${api.demoMode ? `<p class="hint">Anteprima: la password resta nella memoria della pagina.</p>` : ""}
    </section>`;
}

function recoveryScreen(): string {
  return `
    <section class="gate">
      <span class="brand big">Cifra</span>
      <h1>Chiave di recupero</h1>
      <p class="muted">Copiala ora e conservala fuori dal telefono. Non viene mostrata di nuovo.</p>
      <pre class="key">${esc(recovery ?? "")}</pre>
      <label class="check">
        <input type="checkbox" data-recovery-ack />
        <span>L'ho salvata: senza non posso recuperare l'archivio.</span>
      </label>
      <button data-act="recovery-done" disabled>Continua</button>
    </section>`;
}

/* ---------- panoramica ---------- */

function budgetCard(): string {
  if (budgets.length === 0) return "";
  return `
    <section class="card">
      <div class="title-row"><h2>Budget del mese</h2><button class="link" data-act="nav" data-screen="categories">Gestisci</button></div>
      ${budgets
        .map((budget) => {
          const pct = Math.min(100, Math.round((budget.spent_minor / budget.amount_minor) * 100));
          const over = budget.spent_minor > budget.amount_minor;
          return `
        <div class="budget">
          <div class="budget-head">
            <span>${esc(budget.category_name)}</span>
            <span class="meta">${fmt(budget.spent_minor)} / ${fmt(budget.amount_minor)}</span>
          </div>
          <div class="bar"><i class="${over ? "over" : ""}" style="width:${pct}%"></i></div>
        </div>`;
        })
        .join("")}
    </section>`;
}

function homeScreen(): string {
  const hint =
    txs.length === 0
      ? `<section class="card intro">
           <h2>Inizia da qui</h2>
           <p class="muted">Aggiungi un movimento con il pulsante ＋. Il saldo dei conti si aggiorna da solo.</p>
           <button data-act="new">Aggiungi il primo movimento</button>
         </section>`
      : "";
  return `
    <section class="hero">
      <span class="hero-label">Saldo totale</span>
      <strong class="hero-value ${totalBalance() < 0 ? "neg" : ""}">${signedFmt(
        totalBalance(),
      )}</strong>
      <span class="hero-note">${accounts.length} ${accounts.length === 1 ? "conto" : "conti"} · ${esc(
        monthLabel(month),
      )}</span>
    </section>

    <div class="duo">
      <div class="stat">
        <span>Entrate</span>
        <strong class="pos">+${fmt(summary.income_minor)}</strong>
      </div>
      <div class="stat">
        <span>Uscite</span>
        <strong class="neg">−${fmt(summary.expense_minor)}</strong>
      </div>
    </div>

    <div class="quick">
      <button data-act="new">＋ Movimento</button>
      <button class="ghost" data-act="nav" data-screen="reports">Bilancio</button>
    </div>

    ${hint}
    ${budgetCard()}

    <section class="card">
      <div class="title-row">
        <h2>Ultimi movimenti</h2>
        <button class="link" data-act="nav" data-screen="register">Tutti</button>
      </div>
      ${txList(txs.slice(0, 6))}
    </section>`;
}

/* ---------- movimenti ---------- */

function txRow(tx: api.Tx): string {
  const mark =
    tx.kind === "transfer" ? "⇄" : tx.kind === "income" ? "↓" : tx.kind === "opening" ? "◆" : "↑";
  const label =
    tx.merchant || tx.memo || (tx.kind === "transfer" ? "Trasferimento" : "Movimento");
  const sub =
    tx.kind === "transfer"
      ? `${tx.account_name} → ${tx.transfer_account_name ?? "?"}`
      : [tx.category_name, tx.account_name].filter(Boolean).join(" · ");
  const amount =
    tx.kind === "expense"
      ? `−${fmt(tx.amount_minor)}`
      : tx.kind === "income"
        ? `+${fmt(tx.amount_minor)}`
        : tx.kind === "opening"
          ? `${tx.amount_minor < 0 ? "−" : "+"}${fmt(tx.amount_minor)}`
          : fmt(tx.amount_minor);
  return `<button class="tx" data-act="edit" data-id="${esc(tx.id)}">
    <span class="tx-icon ${tx.kind}" aria-hidden="true">${mark}</span>
    <span class="tx-main">
      <strong>${esc(label)}</strong>
      <span class="meta">${esc(sub || "Senza categoria")}</span>
    </span>
    <span class="tx-amount ${tx.kind}">${amount}</span>
  </button>`;
}

function txList(items: api.Tx[]): string {
  if (items.length === 0) return `<p class="empty">Nessun movimento in questo periodo.</p>`;
  return `<div class="tx-list">${items.map(txRow).join("")}</div>`;
}

function registerScreen(): string {
  const groups = new Map<string, api.Tx[]>();
  for (const tx of txs) {
    const bucket = groups.get(tx.date) ?? [];
    bucket.push(tx);
    groups.set(tx.date, bucket);
  }
  const body =
    groups.size === 0
      ? `<p class="empty">Nessun movimento in ${esc(monthLabel(month))}.</p>`
      : [...groups.entries()]
          .map(
            ([date, items]) => `
        <div class="day">
          <div class="day-head"><span>${esc(dayLabel(date))}</span><span class="meta">${items.length} ${
            items.length === 1 ? "voce" : "voci"
          }</span></div>
          <div class="tx-list">${items.map(txRow).join("")}</div>
        </div>`,
          )
          .join("");

  return `
    <section class="card">
      <div class="month-bar">
        <button class="icon" data-act="month" data-delta="-1" aria-label="Mese precedente">‹</button>
        <span>${esc(monthLabel(month))}</span>
        <button class="icon" data-act="month" data-delta="1" aria-label="Mese successivo">›</button>
      </div>
      <input class="search" type="search" placeholder="Cerca esercente o nota" value="${esc(
        search,
      )}" data-search />
      <div class="totals">
        <span class="pos">+${fmt(summary.income_minor)}</span>
        <span class="neg">−${fmt(summary.expense_minor)}</span>
      </div>
    </section>
    ${body}`;
}

/* ---------- form movimento ---------- */

function newDraft(kind: FormKind = "expense"): Draft {
  return {
    mode: "add",
    id: null,
    queueId: null,
    kind,
    amount: "",
    accountId: accounts[0]?.id ?? "",
    categoryId: "",
    date: todayIso(),
    merchant: "",
    memo: "",
    transferId: accounts[1]?.id ?? "",
  };
}

function draftFromTx(tx: api.Tx): Draft {
  return {
    mode: "edit",
    id: tx.id,
    queueId: null,
    kind: tx.kind === "opening" ? "opening" : tx.kind,
    amount: (Math.abs(tx.amount_minor) / 100).toFixed(2).replace(".", ","),
    accountId: tx.account_id,
    categoryId: tx.category_id ?? "",
    date: tx.date,
    merchant: tx.merchant ?? "",
    memo: tx.memo ?? "",
    transferId: tx.transfer_account_id ?? "",
  };
}

function amountValue(value: string): string {
  return value.replace(/"/g, "&quot;");
}

function formScreen(): string {
  const f = draft;
  if (!f) return `<p class="empty">Nessun movimento da modificare.</p>`;
  if (accounts.length === 0) {
    return `<section class="card"><h1>Serve un conto</h1><p class="muted">Aggiungi un conto prima di registrare un movimento.</p><button data-act="nav" data-screen="accounts">Vai ai conti</button></section>`;
  }
  const kindLabels: { kind: FormKind; label: string }[] = [
    { kind: "expense", label: "Uscita" },
    { kind: "income", label: "Entrata" },
    { kind: "transfer", label: "Giroconto" },
  ];
  const categoryOptions = categories.filter(
    (category) => category.kind === (f.kind === "income" ? "income" : "expense"),
  );
  return `
    <section class="card">
      <h1>${f.mode === "edit" ? "Modifica movimento" : "Nuovo movimento"}</h1>
      ${f.queueId ? `<p class="hint">Dalla coda rapida: controlla i dati e salva.</p>` : ""}
      ${formError ? `<p class="notice err">${esc(formError)}</p>` : ""}
      ${
        f.kind === "opening"
          ? `<p class="hint">Saldo iniziale del conto: non conta come entrata o uscita.</p>`
          : `<div class="segment">
               ${kindLabels
                 .map(
                   (item) =>
                     `<button type="button" data-act="kind" data-kind="${item.kind}" class="${
                       f.kind === item.kind ? "on" : ""
                     }">${item.label}</button>`,
                 )
                 .join("")}
             </div>`
      }
      <form data-form="tx" data-mode="${f.mode}" data-id="${esc(f.id ?? "")}" data-queue="${esc(
        f.queueId ?? "",
      )}" data-kind="${f.kind}">
        <label class="amount-field">Importo
          <input name="amount" inputmode="decimal" placeholder="0,00" value="${amountValue(
            f.amount,
          )}" required autofocus />
        </label>
        <div class="row stack">
          <label>Conto
            <select name="account">
              ${accounts
                .map(
                  (account) =>
                    `<option value="${esc(account.id)}" ${
                      account.id === f.accountId ? "selected" : ""
                    }>${esc(account.name)}</option>`,
                )
                .join("")}
            </select>
          </label>
          ${
            f.kind === "transfer"
              ? `<label>Verso
                   <select name="transfer">
                     ${accounts
                       .map(
                         (account) =>
                           `<option value="${esc(account.id)}" ${
                             account.id === f.transferId ? "selected" : ""
                           }>${esc(account.name)}</option>`,
                       )
                       .join("")}
                   </select>
                 </label>`
              : f.kind === "opening"
                ? ""
                : `<label>Categoria
                     <select name="category">
                       <option value="">Senza categoria</option>
                       ${categoryOptions
                         .map(
                           (category) =>
                             `<option value="${esc(category.id)}" ${
                               category.id === f.categoryId ? "selected" : ""
                             }>${esc(category.name)}</option>`,
                         )
                         .join("")}
                     </select>
                   </label>`
          }
        </div>
        <label>Data
          <input type="date" name="date" value="${esc(f.date)}" required />
        </label>
        ${
          f.kind === "opening"
            ? ""
            : `<label>Esercente
                 <input name="merchant" maxlength="120" placeholder="Bar Roma" value="${esc(
                   f.merchant,
                 )}" />
               </label>
               <label>Nota
                 <input name="memo" maxlength="200" placeholder="Facoltativa" value="${esc(f.memo)}" />
               </label>`
        }
        <button type="submit">${f.mode === "edit" ? "Salva modifiche" : "Registra movimento"}</button>
      </form>
      ${
        f.mode === "edit"
          ? `<button class="danger wide" data-act="delete-tx" data-id="${esc(f.id ?? "")}">Elimina movimento</button>`
          : ""
      }
    </section>`;
}

/* ---------- conti ---------- */

function accountsScreen(): string {
  const rows = accounts
    .map(
      (account) => `
    <div class="account-row">
      <span class="grow">
        <strong>${esc(account.name)}</strong>
        <span class="meta">${account.kind === "liability" ? "Debito" : "Disponibilità"}</span>
      </span>
      <span class="account-amount ${account.balance_minor < 0 ? "neg" : ""}">${signedFmt(
        account.balance_minor,
      )}</span>
    </div>
    <div class="row-actions">
      <button class="link" data-act="account-rename" data-id="${esc(account.id)}">Rinomina</button>
      <button class="link danger-text" data-act="account-delete" data-id="${esc(
        account.id,
      )}">Elimina</button>
    </div>`,
    )
    .join("");

  const rename = accounts.find((account) => account.id === renameId);
  return `
    <section class="card">
      <div class="title-row"><h1>Conti</h1><span class="badge">${signedFmt(
        totalBalance(),
      )}</span></div>
      ${rows || `<p class="empty">Nessun conto.</p>`}
      ${
        rename
          ? `<form class="inline-form" data-form="rename" data-id="${esc(rename.id)}">
               <label>Nuovo nome<input name="name" value="${esc(rename.name)}" maxlength="60" required /></label>
               <div class="row">
                 <button type="submit">Salva</button>
                 <button type="button" class="ghost" data-act="rename-cancel">Annulla</button>
               </div>
             </form>`
          : ""
      }
    </section>

    <section class="card">
      <h2>Aggiungi conto</h2>
      <p class="muted">Contanti, banca, carta. Il saldo iniziale serve a partire dal valore reale di oggi.</p>
      <form data-form="account">
        <label>Nome<input name="name" placeholder="Conto corrente" maxlength="60" required /></label>
        <label>Saldo di oggi (facoltativo)
          <input name="opening" inputmode="decimal" placeholder="0,00" />
        </label>
        <button type="submit">Aggiungi conto</button>
      </form>
    </section>`;
}

/* ---------- categorie ---------- */

function categoriesScreen(): string {
  const visible = categories.filter((category) => category.kind === catKind);
  const rows = visible
    .map((category) => {
      const budget = budgets.find((entry) => entry.category_id === category.id);
      return `
      <div class="category-row">
        <span class="grow">
          <strong>${esc(category.name)}</strong>
          <span class="meta">${fmt(category.total_minor)} questo mese</span>
        </span>
        ${
          catKind === "expense"
            ? `<label class="budget-field">Budget
                 <input data-budget="${esc(category.id)}" inputmode="decimal" placeholder="—" value="${
                   budget ? (budget.amount_minor / 100).toFixed(2).replace(".", ",") : ""
                 }" />
               </label>`
            : ""
        }
        <button class="icon" data-act="category-delete" data-id="${esc(
          category.id,
        )}" aria-label="Elimina categoria">✕</button>
      </div>`;
    })
    .join("");

  return `
    <section class="card">
      <div class="title-row"><h1>Categorie</h1><span class="meta">${esc(monthLabel(month))}</span></div>
      <div class="segment small">
        <button data-act="cat-kind" data-kind="expense" class="${catKind === "expense" ? "on" : ""}">Spese</button>
        <button data-act="cat-kind" data-kind="income" class="${catKind === "income" ? "on" : ""}">Entrate</button>
      </div>
      ${
        rows ||
        `<p class="empty">Nessuna categoria: aggiungine una qui sotto.</p>`
      }
      <p class="hint">Il budget è mensile. Zero o vuoto lo toglie.</p>
    </section>

    <section class="card">
      <h2>Nuova categoria</h2>
      <form data-form="category">
        <label>Nome<input name="name" placeholder="Palestra" maxlength="50" required /></label>
        <button type="submit">Aggiungi categoria</button>
      </form>
    </section>`;
}

/* ---------- bilancio ---------- */

function reportsScreen(): string {
  const max = Math.max(1, ...trend.flatMap((point) => [point.income_minor, point.expense_minor]));
  const chart = trend
    .map((point) => {
      const income = Math.max(2, Math.round((point.income_minor / max) * 100));
      const expense = Math.max(2, Math.round((point.expense_minor / max) * 100));
      const label = new Date(`${point.month}-01T12:00:00`).toLocaleDateString("it-IT", {
        month: "short",
      });
      return `<div class="col">
        <div class="col-bars">
          <i class="bar-income" style="height:${income}%"></i>
          <i class="bar-expense" style="height:${expense}%"></i>
        </div>
        <span class="col-label">${label}</span>
      </div>`;
    })
    .join("");

  const totalExpense = Math.max(1, summary.expense_minor);
  const breakdown =
    summary.categories.length === 0
      ? `<p class="empty">Nessuna spesa in ${esc(monthLabel(month))}.</p>`
      : summary.categories
          .map((category) => {
            const pct = Math.round((category.total_minor / totalExpense) * 100);
            return `<div class="budget">
              <div class="budget-head"><span>${esc(category.name)}</span><span class="meta">${fmt(
                category.total_minor,
              )} · ${pct}%</span></div>
              <div class="bar"><i style="width:${pct}%"></i></div>
            </div>`;
          })
          .join("");

  return `
    <section class="card">
      <div class="title-row"><h1>Bilancio</h1><span class="meta">ultimi 6 mesi</span></div>
      <div class="chart">${chart}</div>
      <div class="legend"><span class="pos">Entrate</span><span class="neg">Uscite</span></div>
    </section>

    <section class="card">
      <div class="title-row"><h2>${esc(monthLabel(month))}</h2>
        <div class="month-bar compact">
          <button class="icon" data-act="month" data-delta="-1">‹</button>
          <button class="icon" data-act="month" data-delta="1">›</button>
        </div>
      </div>
      <div class="duo tight">
        <div class="stat"><span>Entrate</span><strong class="pos">+${fmt(summary.income_minor)}</strong></div>
        <div class="stat"><span>Uscite</span><strong class="neg">−${fmt(summary.expense_minor)}</strong></div>
      </div>
      <p class="net ${summary.net_minor < 0 ? "neg" : "pos"}">Risparmio: ${summary.net_minor < 0 ? "−" : "+"}${fmt(
        summary.net_minor,
      )}</p>
    </section>

    <section class="card">
      <h2>Spese per categoria</h2>
      ${breakdown}
    </section>`;
}

/* ---------- altro ---------- */

function moreScreen(): string {
  return `
    <section class="card">
      <h1>Altro</h1>
      <button class="menu-row" data-act="nav" data-screen="queue">
        <span class="grow"><strong>Coda rapida</strong><span class="meta">Eventi da widget e scorciatoie</span></span>
        ${queue.events.length > 0 ? `<span class="badge">${queue.events.length}</span>` : `<span class="chev">›</span>`}
      </button>
      <button class="menu-row" data-act="nav" data-screen="import">
        <span class="grow"><strong>Importa estratto conto</strong><span class="meta">CSV con data, importo e descrizione</span></span>
        <span class="chev">›</span>
      </button>
      <button class="menu-row" data-act="nav" data-screen="categories">
        <span class="grow"><strong>Categorie e budget</strong><span class="meta">Spese, entrate e limiti mensili</span></span>
        <span class="chev">›</span>
      </button>
      <button class="menu-row" data-act="nav" data-screen="reports">
        <span class="grow"><strong>Bilancio</strong><span class="meta">Andamento e ripartizione</span></span>
        <span class="chev">›</span>
      </button>
    </section>

    <section class="card">
      <h2>Archivio</h2>
      <p class="muted">File cifrato sul telefono. Nessun dato esce dal dispositivo.</p>
      <p class="fingerprint">${esc(status?.path ?? "")}</p>
      <button class="danger wide" data-act="lock">Blocca l'archivio</button>
    </section>`;
}

function queueScreen(): string {
  const events = queue.events;
  const rows = events
    .map((event) => {
      const date = new Date(event.occurred_at);
      const when = Number.isNaN(date.getTime())
        ? event.occurred_at
        : date.toLocaleString("it-IT", { day: "2-digit", month: "2-digit", hour: "2-digit", minute: "2-digit" });
      return `<article class="event">
        <div class="event-main">
          <strong class="${event.amount_minor > 0 ? "pos" : ""}">${
            event.amount_minor > 0 ? "+" : "−"
          }${fmt(event.amount_minor)}</strong>
          <span>${esc(event.merchant ?? "Senza esercente")}</span>
          <span class="meta">${esc(event.source)} · ${esc(when)}</span>
        </div>
        <div class="row">
          <button class="ghost" data-act="queue-add" data-id="${esc(event.id)}">Registra</button>
          <button class="link danger-text" data-act="queue-discard" data-id="${esc(
            event.id,
          )}">Scarta</button>
        </div>
      </article>`;
    })
    .join("");

  return `
    <section class="card">
      <div class="title-row"><h1>Coda rapida</h1><span class="badge">${events.length}</span></div>
      <p class="muted">Eventi scritti dal widget o dalle scorciatoie con l'archivio chiuso. Restano qui finché non li registri.</p>
      ${rows || `<p class="empty">Nessun evento in attesa.</p>`}
      ${
        queue.issues.length > 0
          ? `<h2 class="spaced">File illeggibili</h2>
             <p class="muted">Manomessi o con una chiave diversa: restano in coda, non vengono cancellati.</p>
             ${queue.issues
               .map((issue) => `<p class="notice err">${esc(issue.file)}: ${esc(issue.reason)}</p>`)
               .join("")}`
          : ""
      }
    </section>`;
}

function parseImport(text: string): ImportRow[] {
  const rows: ImportRow[] = [];
  for (const line of text.split(/\r?\n/)) {
    if (!line.trim()) continue;
    const parts = line.split(/[;\t]/);
    if (parts.length < 3) continue;
    const rawDate = parts[0].trim();
    const rawAmount = parts[1].trim();
    const description = parts.slice(2).join(" ").trim();
    let date = "";
    const isoMatch = rawDate.match(/^(\d{4})-(\d{2})-(\d{2})$/);
    const euMatch = rawDate.match(/^(\d{2})[/.](\d{2})[/.](\d{4})$/);
    if (isoMatch) date = `${isoMatch[1]}-${isoMatch[2]}-${isoMatch[3]}`;
    else if (euMatch) date = `${euMatch[3]}-${euMatch[2]}-${euMatch[1]}`;
    const amount = parseAmount(rawAmount);
    if (!date || !Number.isFinite(amount) || amount === 0) continue;
    // Il segno distingue entrata e uscita: lo conserva fino all'importazione.
    rows.push({ date, amount_minor: Math.round(amount * 100), description });
  }
  return rows;
}

function importScreen(): string {
  const preview = importRows
    .slice(0, 8)
    .map(
      (row) => `<li>
        <span class="grow"><strong>${esc(row.description || "Senza descrizione")}</strong>
        <span class="meta">${esc(row.date)}</span></span>
        <span>${signedFmt(row.amount_minor)}</span>
      </li>`,
    )
    .join("");
  return `
    <section class="card">
      <h1>Importa estratto conto</h1>
      <p class="muted">Una riga per movimento: data; importo; descrizione. Il separatore è il punto e virgola o la tabulazione. Data AAAA-MM-GG oppure GG/MM/AAAA.</p>
      <label class="file-btn">Scegli file CSV<input type="file" accept=".csv,.txt" hidden /></label>
      <label>Oppure incolla qui
        <textarea data-import-text rows="4" placeholder="2026-12-10;-12,40;Bar Roma">${esc(
          importText,
        )}</textarea>
      </label>
      ${importRows.length > 0 ? `<ul class="preview">${preview}</ul>` : ""}
      <button data-act="import-commit" ${
        importRows.length === 0 || accounts.length === 0 ? "disabled" : ""
      }>Importa ${importRows.length} movimenti</button>
      ${
        accounts.length === 0
          ? `<p class="hint">Aggiungi prima un conto: le righe vanno su quello principale.</p>`
          : `<p class="hint">Le righe finiscono nel conto "${esc(accounts[0].name)}". Le spese prendono la categoria "Altro" se esiste.</p>`
      }
    </section>`;
}

/* ---------- rendering ---------- */

function render(): void {
  if (recovery) {
    app.innerHTML = recoveryScreen();
    return;
  }
  if (!status) {
    app.innerHTML = `<p class="loading">Apertura dell'archivio…</p>`;
    return;
  }
  if (!status.unlocked) {
    app.innerHTML = gateScreen();
    return;
  }
  const body =
    screen === "form"
      ? formScreen()
      : screen === "register"
        ? registerScreen()
        : screen === "accounts"
          ? accountsScreen()
          : screen === "categories"
            ? categoriesScreen()
            : screen === "reports"
              ? reportsScreen()
              : screen === "more"
                ? moreScreen()
                : screen === "queue"
                  ? queueScreen()
                  : screen === "import"
                    ? importScreen()
                    : homeScreen();
  app.innerHTML = `
    <div class="shell">
      <main class="page">
        ${header()}
        ${messageHtml()}
        ${body}
      </main>
      ${navBar()}
    </div>`;
}

function go(next: Screen): void {
  screen = next;
  message = null;
  render();
}

function openNew(kind: FormKind = "expense"): void {
  formReturn = screen;
  draft = newDraft(kind);
  formError = "";
  screen = "form";
  message = null;
  render();
}

/* ---------- azioni ---------- */

app.addEventListener("click", (event) => {
  const target = (event.target as HTMLElement).closest<HTMLElement>("[data-act]");
  if (!target) return;
  const act = target.dataset.act;

  if (act === "nav") {
    const next = target.dataset.screen as Screen | undefined;
    if (next) {
      if (next === "more") message = null;
      go(next);
    }
    return;
  }

  if (act === "back") {
    const next = target.dataset.screen as Screen | undefined;
    if (next) {
      draft = null;
      formError = "";
      go(next);
    }
    return;
  }

  if (act === "new") {
    openNew();
    return;
  }

  if (act === "lock") {
    void run(async () => {
      await api.lockVault();
      status = await api.vaultStatus();
      recovery = null;
      draft = null;
      screen = "home";
      message = null;
    });
    return;
  }

  if (act === "recovery-done") {
    recovery = null;
    screen = "home";
    render();
    return;
  }

  if (act === "month") {
    const delta = Number(target.dataset.delta ?? 0);
    month = shiftMonth(month, delta);
    void run(async () => {
      await refreshAll();
      message = null;
    });
    return;
  }

  if (act === "edit") {
    const id = target.dataset.id ?? "";
    const tx = txs.find((entry) => entry.id === id);
    if (!tx) return;
    formReturn = screen;
    draft = draftFromTx(tx);
    formError = "";
    screen = "form";
    message = null;
    render();
    return;
  }

  if (act === "kind" && draft) {
    const kind = target.dataset.kind as FormKind | undefined;
    if (!kind) return;
    const current = draft;
    current.kind = kind;
    current.categoryId = "";
    if (kind === "transfer" && current.transferId === current.accountId) {
      current.transferId =
        accounts.find((account) => account.id !== current.accountId)?.id ?? "";
    }
    render();
    return;
  }

  if (act === "delete-tx" && draft?.id) {
    if (!window.confirm("Eliminare questo movimento? L'operazione non si annulla.")) return;
    const id = draft.id;
    void run(async () => {
      await api.transactionDelete(id);
      draft = null;
      screen = formReturn;
      await refreshAll();
      succeed("Movimento eliminato.");
    });
    return;
  }

  if (act === "account-rename") {
    renameId = target.dataset.id ?? null;
    render();
    return;
  }

  if (act === "rename-cancel") {
    renameId = null;
    render();
    return;
  }

  if (act === "account-delete") {
    const id = target.dataset.id ?? "";
    if (!window.confirm("Eliminare il conto? Deve essere senza movimenti.")) return;
    void run(async () => {
      await api.accountDelete(id);
      renameId = null;
      await refreshAll();
      succeed("Conto eliminato.");
    });
    return;
  }

  if (act === "cat-kind") {
    const kind = target.dataset.kind as "expense" | "income" | undefined;
    if (kind) {
      catKind = kind;
      render();
    }
    return;
  }

  if (act === "category-delete") {
    const id = target.dataset.id ?? "";
    if (!window.confirm("Eliminare la categoria? I movimenti restano senza categoria.")) return;
    void run(async () => {
      await api.categoryDelete(id);
      await refreshAll();
      succeed("Categoria eliminata.");
    });
    return;
  }

  if (act === "queue-add") {
    const id = target.dataset.id ?? "";
    const event = queue.events.find((entry) => entry.id === id);
    if (!event) return;
    formReturn = "queue";
    draft = {
      mode: "add",
      id: null,
      queueId: event.id,
      kind: event.amount_minor > 0 ? "income" : "expense",
      amount: (Math.abs(event.amount_minor) / 100).toFixed(2).replace(".", ","),
      accountId: accounts[0]?.id ?? "",
      categoryId: "",
      date: event.occurred_at.slice(0, 10) || todayIso(),
      merchant: event.merchant ?? "",
      memo: "",
      transferId: accounts[1]?.id ?? "",
    };
    formError = "";
    screen = "form";
    message = null;
    render();
    return;
  }

  if (act === "queue-discard") {
    const id = target.dataset.id ?? "";
    if (!window.confirm("Scartare l'evento? Non entra nel registro.")) return;
    void run(async () => {
      await api.ackEvent(id);
      await refreshAll();
      succeed("Evento scartato.");
    });
    return;
  }

  if (act === "import-commit") {
    if (!importRows.length || !accounts.length) return;
    const rows = [...importRows];
    const account = accounts[0];
    const fallback = categories.find((category) => category.name === "Altro");
    void run(async () => {
      for (const row of rows) {
        const kind = row.amount_minor > 0 ? "income" : "expense";
        const match = categories.find(
          (category) =>
            category.kind === kind &&
            category.name.toLowerCase() === row.description.toLowerCase(),
        );
        await api.transactionAdd({
          date: row.date,
          amount_minor: Math.abs(row.amount_minor),
          account_id: account.id,
          category_id: match?.id ?? (kind === "expense" ? fallback?.id ?? null : null),
          merchant: row.description || null,
          memo: row.description || null,
          kind,
          transfer_account_id: null,
        });
      }
      importRows = [];
      importText = "";
      await refreshAll();
      screen = "register";
      succeed(`${rows.length} movimenti importati.`);
    });
  }
});

app.addEventListener("submit", (event) => {
  const form = event.target as HTMLFormElement;
  if (!(form instanceof HTMLFormElement)) return;
  event.preventDefault();
  const data = new FormData(form);
  const kind = form.dataset.form;

  if (kind === "create" || kind === "unlock") {
    const password = String(data.get("password") ?? "");
    if (kind === "create" && password !== String(data.get("confirm") ?? "")) {
      message = { kind: "err", text: "Le password non coincidono." };
      render();
      return;
    }
    void run(async () => {
      if (kind === "create") {
        recovery = await api.createVault(password);
      } else {
        await api.unlockVault(password);
      }
      status = await api.vaultStatus();
      month = currentMonth();
      await refreshAll();
      screen = "home";
      message = null;
    });
    return;
  }

  if (kind === "account") {
    const name = String(data.get("name") ?? "").trim();
    const opening = parseAmount(String(data.get("opening") ?? ""));
    void run(async () => {
      await api.accountAdd(name, Number.isFinite(opening) ? Math.round(opening * 100) : 0);
      await refreshAll();
      succeed("Conto aggiunto.");
    });
    return;
  }

  if (kind === "rename") {
    const id = form.dataset.id ?? "";
    const name = String(data.get("name") ?? "").trim();
    void run(async () => {
      await api.accountRename(id, name);
      renameId = null;
      await refreshAll();
      succeed("Conto rinominato.");
    });
    return;
  }

  if (kind === "category") {
    const name = String(data.get("name") ?? "").trim();
    void run(async () => {
      await api.categoryAdd(name, catKind);
      await refreshAll();
      succeed("Categoria aggiunta.");
    });
    return;
  }

  if (kind === "tx" && draft) {
    const amount = parseAmount(String(data.get("amount") ?? ""));
    if (!Number.isFinite(amount) || amount <= 0) {
      formError = "Importo non valido: usa per esempio 12,34.";
      render();
      return;
    }
    const kindValue = (form.dataset.kind ?? draft.kind) as FormKind;
    const queueId = form.dataset.queue ?? "";
    const input: api.TxInput = {
      date: String(data.get("date") ?? "") || draft.date,
      amount_minor: Math.round(amount * 100),
      account_id: String(data.get("account") ?? draft.accountId),
      category_id:
        kindValue === "transfer" || kindValue === "opening"
          ? null
          : String(data.get("category") ?? "") || null,
      merchant:
        kindValue === "opening"
          ? null
          : String(data.get("merchant") ?? "").trim() || null,
      memo: kindValue === "opening" ? null : String(data.get("memo") ?? "").trim() || null,
      kind: kindValue,
      transfer_account_id: kindValue === "transfer" ? String(data.get("transfer") ?? "") : null,
    };
    const mode = form.dataset.mode;
    const id = form.dataset.id ?? "";
    void run(async () => {
      if (mode === "edit" && id) await api.transactionUpdate(id, input);
      else await api.transactionAdd(input);
      if (queueId) await api.ackEvent(queueId);
      draft = null;
      formError = "";
      screen = formReturn === "queue" ? "register" : formReturn;
      await refreshAll();
      succeed(queueId ? "Evento registrato." : mode === "edit" ? "Movimento aggiornato." : "Movimento registrato.");
    });
    return;
  }
});

app.addEventListener("change", (event) => {
  const target = event.target as HTMLInputElement;

  if (target.matches("[data-recovery-ack]")) {
    const button = app.querySelector<HTMLButtonElement>('[data-act="recovery-done"]');
    if (button) button.disabled = !target.checked;
    return;
  }

  if (target.matches("[data-search]")) {
    search = target.value;
    void run(async () => {
      await refreshTransactions();
      message = null;
    });
    return;
  }

  const budgetBox = target.closest<HTMLInputElement>("[data-budget]");
  if (budgetBox) {
    const id = budgetBox.dataset.budget ?? "";
    const value = parseAmount(budgetBox.value);
    void run(async () => {
      await api.budgetSet(id, month, Number.isFinite(value) ? Math.round(value * 100) : 0);
      await refreshAll();
      succeed("Budget salvato.");
    });
    return;
  }

  const file = target.closest<HTMLInputElement>('input[type="file"]');
  if (file && file.files && file.files[0]) {
    const chosen = file.files[0];
    void run(async () => {
      importText = await chosen.text();
      importRows = parseImport(importText);
      succeed(`${chosen.name}: ${importRows.length} righe lette.`);
    });
    return;
  }

  if (target.matches("[data-import-text]")) {
    importText = target.value;
    importRows = parseImport(importText);
    render();
  }
});

void (async () => {
  try {
    status = await api.vaultStatus();
    if (status.unlocked) await refreshAll();
    render();
  } catch (cause) {
    message = { kind: "err", text: cause instanceof Error ? cause.message : String(cause) };
    render();
  }
})();
