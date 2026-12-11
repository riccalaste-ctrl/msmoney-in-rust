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
let searchResults: api.Tx[] = [];
let accountFilter = "";
let visible = 80;
let busy = false;
let loading = false;
let scrollTopNext = false;
let searchTimer: number | undefined;

let draft: Draft | null = null;
let formReturn: Screen = "home";
let formError = "";
let catKind: "expense" | "income" = "expense";
let renameId: string | null = null;
let importText = "";
let importRows: ImportRow[] = [];
const scrollMemory = new Map<Screen, number>();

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
  if (date.getFullYear() !== new Date().getFullYear()) {
    return date.toLocaleDateString("it-IT", { day: "2-digit", month: "short", year: "numeric" });
  }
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

function applyMonth(view: api.MonthView): void {
  txs = view.transactions;
  summary = view.summary;
  categories = view.categories;
  budgets = view.budgets;
}

/// Un solo giro di chiamate per il mese: conti, registro, riepilogo, categorie,
/// budget e trend arrivano insieme. La ricerca parte in parallelo, se attiva.
async function loadMonth(): Promise<void> {
  if (!status?.unlocked) {
    accounts = [];
    categories = [];
    txs = [];
    budgets = [];
    searchResults = [];
    return;
  }
  if (accountFilter && accounts.length > 0 && !accounts.some((entry) => entry.id === accountFilter)) {
    accountFilter = "";
  }
  const { from, to } = monthBounds(month);
  const query = search.trim();
  const [nextAccounts, view, nextTrend, nextQueue, found] = await Promise.all([
    api.accounts(),
    api.month(from, to, undefined, accountFilter || undefined),
    api.trend(6),
    api.pendingEvents(),
    query ? api.searchTransactions(query, accountFilter || undefined) : Promise.resolve([]),
  ]);
  accounts = nextAccounts;
  applyMonth(view);
  trend = nextTrend;
  queue = nextQueue;
  searchResults = found;
}

function currentTxs(): api.Tx[] {
  return search.trim() ? searchResults : txs;
}

function textOf(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

async function run(task: () => Promise<void>, full = false): Promise<void> {
  if (busy) return;
  busy = true;
  try {
    await task();
    if (full || !status?.unlocked) {
      render();
      if (scrollTopNext) window.scrollTo(0, 0);
    } else {
      renderView();
    }
  } catch (cause) {
    message = { kind: "err", text: textOf(cause) };
    if (full || !status?.unlocked) render();
    else renderView();
  } finally {
    scrollTopNext = false;
    busy = false;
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

function accountFilterBar(): string {
  if (accounts.length < 2) return "";
  return `<label class="filter">Conto
    <select data-account-filter>
      <option value="">Tutti i conti</option>
      ${accounts
        .map(
          (account) =>
            `<option value="${esc(account.id)}" ${
              account.id === accountFilter ? "selected" : ""
            }>${esc(account.name)}</option>`,
        )
        .join("")}
    </select>
  </label>`;
}

function registerBody(): string {
  const items = currentTxs();
  const shown = search.trim() ? items : items.slice(0, visible);
  let body: string;
  if (shown.length === 0) {
    body = search.trim()
      ? `<p class="empty">Nessun risultato per “${esc(search)}”.</p>`
      : `<p class="empty">Nessun movimento in ${esc(monthLabel(month))}.</p>`;
  } else {
    const groups = new Map<string, api.Tx[]>();
    for (const tx of shown) {
      const bucket = groups.get(tx.date) ?? [];
      bucket.push(tx);
      groups.set(tx.date, bucket);
    }
    body = [...groups.entries()]
      .map(
        ([date, rows]) => `
        <div class="day">
          <div class="day-head"><span>${esc(dayLabel(date))}</span><span class="meta">${rows.length} ${
            rows.length === 1 ? "voce" : "voci"
          }</span></div>
          <div class="tx-list">${rows.map(txRow).join("")}</div>
        </div>`,
      )
      .join("");
  }
  const note = search.trim()
    ? `<p class="hint">Ricerca in tutto l'archivio: ${items.length} ${
        items.length === 1 ? "risultato" : "risultati"
      }.</p>`
    : "";
  const more =
    !search.trim() && items.length > shown.length
      ? `<button class="ghost wide" data-act="more-tx">Mostra altri ${Math.min(
          80,
          items.length - shown.length,
        )}</button>`
      : "";
  return `${note}${body}${more}`;
}

function registerScreen(): string {
  return `
    <section class="card">
      <div class="month-bar">
        <button class="icon" data-act="month" data-delta="-1" aria-label="Mese precedente">‹</button>
        <span>${esc(monthLabel(month))}</span>
        <button class="icon" data-act="month" data-delta="1" aria-label="Mese successivo">›</button>
      </div>
      <input class="search" type="search" placeholder="Cerca in tutti i mesi" value="${esc(
        search,
      )}" data-search />
      ${accountFilterBar()}
      <div class="totals">
        <span class="pos">+${fmt(summary.income_minor)}</span>
        <span class="neg">−${fmt(summary.expense_minor)}</span>
      </div>
    </section>
    <div id="register-body">${registerBody()}</div>`;
}

function refreshRegisterBody(): void {
  const body = document.getElementById("register-body");
  if (!body) {
    renderView();
    return;
  }
  body.innerHTML = registerBody();
}

/// La ricerca aggiorna solo l'elenco: il campo resta a fuoco e la pagina non salta.
async function refreshSearchView(): Promise<void> {
  if (!status?.unlocked) return;
  try {
    searchResults = search.trim()
      ? await api.searchTransactions(search.trim(), accountFilter || undefined)
      : [];
    message = null;
  } catch (cause) {
    message = { kind: "err", text: textOf(cause) };
  }
  refreshRegisterBody();
  updateFlash();
}

/* ---------- form movimento ---------- */

function defaultAccountId(): string {
  const saved = localStorage.getItem("cifra.account");
  if (saved && accounts.some((account) => account.id === saved)) return saved;
  return accounts[0]?.id ?? "";
}

function newDraft(kind: FormKind = "expense"): Draft {
  return {
    mode: "add",
    id: null,
    queueId: null,
    kind,
    amount: "",
    accountId: defaultAccountId(),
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

/// Copia nel draft i valori già digitati prima di ridisegnare il modulo.
/// Senza questo, cambiare tipo di movimento cancella importo e nota.
function syncDraftFromForm(): void {
  if (!draft) return;
  const form = app.querySelector<HTMLFormElement>('[data-form="tx"]');
  if (!form) return;
  const data = new FormData(form);
  const text = (name: string): string | null => {
    const value = data.get(name);
    return typeof value === "string" ? value : null;
  };
  draft.amount = text("amount") ?? draft.amount;
  draft.accountId = text("account") ?? draft.accountId;
  draft.categoryId = text("category") ?? draft.categoryId;
  draft.date = text("date") ?? draft.date;
  draft.merchant = text("merchant") ?? draft.merchant;
  draft.memo = text("memo") ?? draft.memo;
  draft.transferId = text("transfer") ?? draft.transferId;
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

function importPreviewHtml(): string {
  if (importRows.length === 0) return "";
  const rows = importRows
    .slice(0, 8)
    .map(
      (row) => `<li>
        <span class="grow"><strong>${esc(row.description || "Senza descrizione")}</strong>
        <span class="meta">${esc(row.date)}</span></span>
        <span>${signedFmt(row.amount_minor)}</span>
      </li>`,
    )
    .join("");
  const rest =
    importRows.length > 8 ? `<li class="meta">… e altre ${importRows.length - 8} righe</li>` : "";
  return `<ul class="preview">${rows}${rest}</ul>`;
}

/// Aggiorna solo l'anteprima: l'area di testo non perde il cursore.
function updateImportPreview(): void {
  const preview = document.getElementById("import-preview");
  if (preview) preview.innerHTML = importPreviewHtml();
  const button = document.getElementById("import-button") as HTMLButtonElement | null;
  if (button) {
    button.textContent = importRows.length
      ? `Importa ${importRows.length} movimenti`
      : "Importa";
    button.disabled = importRows.length === 0 || accounts.length === 0 || busy;
  }
}

function importScreen(): string {
  const account = accounts.find((entry) => entry.id === defaultAccountId()) ?? accounts[0];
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
      <div id="import-preview">${importPreviewHtml()}</div>
      <button id="import-button" data-act="import-commit" ${
        importRows.length === 0 || accounts.length === 0 ? "disabled" : ""
      }>${importRows.length ? `Importa ${importRows.length} movimenti` : "Importa"}</button>
      ${
        accounts.length === 0
          ? `<p class="hint">Aggiungi prima un conto: le righe vanno su quello principale.</p>`
          : `<p class="hint">Le righe finiscono nel conto "${esc(account?.name ?? "")}". Le spese prendono la categoria "Altro" se esiste.</p>`
      }
    </section>`;
}

/* ---------- rendering ---------- */

function skeletonScreen(): string {
  const rows = Array.from({ length: 5 }, () => `<div class="sk row"></div>`).join("");
  return `
    <section class="card skeleton" aria-hidden="true">
      <div class="sk w40"></div>
      <div class="sk hero"></div>
      <div class="sk w70"></div>
    </section>
    <section class="card skeleton" aria-hidden="true">${rows}</section>`;
}

function screenBody(): string {
  if (loading) return skeletonScreen();
  switch (screen) {
    case "form":
      return formScreen();
    case "register":
      return registerScreen();
    case "accounts":
      return accountsScreen();
    case "categories":
      return categoriesScreen();
    case "reports":
      return reportsScreen();
    case "more":
      return moreScreen();
    case "queue":
      return queueScreen();
    case "import":
      return importScreen();
    default:
      return homeScreen();
  }
}

function updateFlash(): void {
  const flash = document.getElementById("flash");
  if (flash) flash.innerHTML = messageHtml();
}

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
  app.innerHTML = `
    <div class="shell">
      <main class="page">
        ${header()}
        <div id="flash">${messageHtml()}</div>
        <div id="view">${screenBody()}</div>
      </main>
      ${navBar()}
    </div>`;
}

/// Ridisegna solo il contenuto della schermata: testata, navigazione e
/// posizione di scorrimento restano dove sono.
function renderView(): void {
  if (recovery || !status?.unlocked) {
    render();
    return;
  }
  const view = document.getElementById("view");
  if (!view) {
    render();
    return;
  }
  const y = window.scrollY;
  view.innerHTML = screenBody();
  updateFlash();
  requestAnimationFrame(() => window.scrollTo(0, y));
}

function go(next: Screen): void {
  scrollMemory.set(screen, window.scrollY);
  screen = next;
  message = null;
  render();
  const y = scrollMemory.get(next) ?? 0;
  requestAnimationFrame(() => window.scrollTo(0, y));
}

function openNew(kind: FormKind = "expense"): void {
  scrollMemory.set(screen, window.scrollY);
  formReturn = screen;
  draft = newDraft(kind);
  formError = "";
  screen = "form";
  message = null;
  render();
  window.scrollTo(0, 0);
}

/* ---------- azioni ---------- */

app.addEventListener("click", (event) => {
  const target = (event.target as HTMLElement).closest<HTMLElement>("[data-act]");
  if (!target) return;
  const act = target.dataset.act;
  if (busy) return;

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
      accounts = [];
      categories = [];
      txs = [];
      search = "";
      accountFilter = "";
      searchResults = [];
      budgets = [];
      queue = { events: [], issues: [] };
      loading = false;
      message = null;
      window.scrollTo(0, 0);
    }, true);
    return;
  }

  if (act === "recovery-done") {
    recovery = null;
    screen = "home";
    loading = true;
    render();
    void run(async () => {
      await loadMonth();
      loading = false;
      succeed("Archivio pronto.");
    }, true);
    return;
  }

  if (act === "month") {
    const delta = Number(target.dataset.delta ?? 0);
    month = shiftMonth(month, delta);
    visible = 80;
    void run(async () => {
      await loadMonth();
      message = null;
    });
    return;
  }

  if (act === "more-tx") {
    visible += 80;
    refreshRegisterBody();
    return;
  }

  if (act === "edit") {
    const id = target.dataset.id ?? "";
    const tx = currentTxs().find((entry) => entry.id === id);
    if (!tx) return;
    scrollMemory.set(screen, window.scrollY);
    formReturn = screen;
    draft = draftFromTx(tx);
    formError = "";
    screen = "form";
    message = null;
    render();
    window.scrollTo(0, 0);
    return;
  }

  if (act === "kind" && draft) {
    const kind = target.dataset.kind as FormKind | undefined;
    if (!kind) return;
    syncDraftFromForm();
    const current = draft;
    current.kind = kind;
    current.categoryId = "";
    if (kind === "transfer" && current.transferId === current.accountId) {
      current.transferId =
        accounts.find((account) => account.id !== current.accountId)?.id ?? "";
    }
    renderView();
    return;
  }

  if (act === "delete-tx" && draft?.id) {
    if (!window.confirm("Eliminare questo movimento? L'operazione non si annulla.")) return;
    const id = draft.id;
    void run(async () => {
      await api.transactionDelete(id);
      draft = null;
      screen = formReturn;
      scrollTopNext = true;
      await loadMonth();
      succeed("Movimento eliminato.");
    }, true);
    return;
  }

  if (act === "account-rename") {
    renameId = target.dataset.id ?? null;
    renderView();
    return;
  }

  if (act === "rename-cancel") {
    renameId = null;
    renderView();
    return;
  }

  if (act === "account-delete") {
    const id = target.dataset.id ?? "";
    if (!window.confirm("Eliminare il conto? Deve essere senza movimenti.")) return;
    void run(async () => {
      await api.accountDelete(id);
      renameId = null;
      await loadMonth();
      succeed("Conto eliminato.");
    });
    return;
  }

  if (act === "cat-kind") {
    const kind = target.dataset.kind as "expense" | "income" | undefined;
    if (kind) {
      catKind = kind;
      renderView();
    }
    return;
  }

  if (act === "category-delete") {
    const id = target.dataset.id ?? "";
    if (!window.confirm("Eliminare la categoria? I movimenti restano senza categoria.")) return;
    void run(async () => {
      await api.categoryDelete(id);
      await loadMonth();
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
      accountId: defaultAccountId(),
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
      await loadMonth();
      succeed("Evento scartato.");
    });
    return;
  }

  if (act === "import-commit") {
    const textarea = app.querySelector<HTMLTextAreaElement>("[data-import-text]");
    if (textarea) {
      importText = textarea.value;
      importRows = parseImport(importText);
    }
    if (!importRows.length || !accounts.length) {
      updateImportPreview();
      return;
    }
    const rows = [...importRows];
    const account = accounts.find((entry) => entry.id === defaultAccountId()) ?? accounts[0];
    const fallback = categories.find(
      (category) => category.kind === "expense" && category.name === "Altro",
    );
    const inputs: api.TxInput[] = rows.map((row) => {
      const kind = row.amount_minor > 0 ? "income" : "expense";
      const match = categories.find(
        (category) =>
          category.kind === kind &&
          category.name.toLowerCase() === row.description.toLowerCase(),
      );
      return {
        date: row.date,
        amount_minor: Math.abs(row.amount_minor),
        account_id: account.id,
        category_id: match?.id ?? (kind === "expense" ? fallback?.id ?? null : null),
        merchant: row.description || null,
        memo: row.description || null,
        kind,
        transfer_account_id: null,
      };
    });
    const button = document.getElementById("import-button") as HTMLButtonElement | null;
    if (button) {
      button.disabled = true;
      button.textContent = "Importazione…";
    }
    void run(async () => {
      const count = await api.transactionImport(inputs);
      importRows = [];
      importText = "";
      search = "";
      searchResults = [];
      accountFilter = "";
      month = rows[0]?.date.slice(0, 7) || month;
      visible = 80;
      await loadMonth();
      screen = "register";
      scrollTopNext = true;
      succeed(`${count} movimenti importati.`);
    }, true);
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
    const submit = form.querySelector<HTMLButtonElement>('button[type="submit"]');
    if (submit) {
      submit.disabled = true;
      submit.textContent = kind === "create" ? "Creazione…" : "Sblocco…";
    }
    void run(async () => {
      // Un attimo per mostrare "Creazione…"/"Sblocco…": setTimeout funziona
      // anche quando il webview non disegna (scheda in secondo piano).
      await new Promise((resolve) => setTimeout(resolve, 16));
      if (kind === "create") {
        recovery = await api.createVault(password);
        status = await api.vaultStatus();
        message = null;
        return;
      }
      await api.unlockVault(password);
      status = await api.vaultStatus();
      month = currentMonth();
      screen = "home";
      message = null;
      search = "";
      accountFilter = "";
      searchResults = [];
      visible = 80;
      loading = true;
      render();
      await loadMonth();
      loading = false;
    }, true);
    return;
  }

  if (kind === "account") {
    const name = String(data.get("name") ?? "").trim();
    const opening = parseAmount(String(data.get("opening") ?? ""));
    void run(async () => {
      await api.accountAdd(name, Number.isFinite(opening) ? Math.round(opening * 100) : 0);
      await loadMonth();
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
      await loadMonth();
      succeed("Conto rinominato.");
    });
    return;
  }

  if (kind === "category") {
    const name = String(data.get("name") ?? "").trim();
    void run(async () => {
      await api.categoryAdd(name, catKind);
      await loadMonth();
      succeed("Categoria aggiunta.");
    });
    return;
  }

  if (kind === "tx" && draft) {
    const amount = parseAmount(String(data.get("amount") ?? ""));
    if (!Number.isFinite(amount) || amount <= 0) {
      formError = "Importo non valido: usa per esempio 12,34.";
      renderView();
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
    const submit = form.querySelector<HTMLButtonElement>('button[type="submit"]');
    if (submit) {
      submit.disabled = true;
      submit.textContent = "Salvataggio…";
    }
    void run(async () => {
      if (mode === "edit" && id) await api.transactionUpdate(id, input);
      else await api.transactionAdd(input);
      localStorage.setItem("cifra.account", input.account_id);
      if (queueId) await api.ackEvent(queueId);
      draft = null;
      formError = "";
      screen = formReturn === "queue" ? "register" : formReturn;
      const nextMonth = input.date.slice(0, 7);
      if (nextMonth && nextMonth !== month) {
        month = nextMonth;
        visible = 80;
      }
      await loadMonth();
      scrollTopNext = true;
      succeed(queueId ? "Evento registrato." : mode === "edit" ? "Movimento aggiornato." : "Movimento registrato.");
    }, true);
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

  if (target.matches("[data-account-filter]")) {
    accountFilter = target.value;
    visible = 80;
    void run(async () => {
      await loadMonth();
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
      await loadMonth();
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

});

let importTimer: number | undefined;

app.addEventListener("input", (event) => {
  const target = event.target as HTMLInputElement;

  if (target.matches("[data-search]")) {
    search = target.value;
    visible = 80;
    window.clearTimeout(searchTimer);
    searchTimer = window.setTimeout(() => {
      void refreshSearchView();
    }, 180);
    return;
  }

  if (target.matches("[data-import-text]")) {
    importText = target.value;
    const button = document.getElementById("import-button") as HTMLButtonElement | null;
    if (button) button.disabled = !importText.trim() || accounts.length === 0;
    window.clearTimeout(importTimer);
    importTimer = window.setTimeout(() => {
      importRows = parseImport(importText);
      updateImportPreview();
    }, 120);
  }
});

void (async () => {
  try {
    status = await api.vaultStatus();
    if (status.unlocked) {
      loading = true;
      render();
      await loadMonth();
      loading = false;
    }
    render();
  } catch (cause) {
    message = { kind: "err", text: textOf(cause) };
    render();
  }
})();
