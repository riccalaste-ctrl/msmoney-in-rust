// Cifra Mobile: finanze personali sul telefono.
// Nessuna logica di dominio qui: ogni scrittura passa da `api.ts` (comandi
// Tauri, oppure mock in memoria nell'anteprima browser).
import { listen } from "@tauri-apps/api/event";
import jsQR from "jsqr";
import * as api from "./api";
import * as biometric from "./biometric";
import { pairingLink, parsePairingLink } from "./pairing";
import { qrSvg } from "./qr";
// Copioni per Scriptable: finiscono nella schermata con URL e token già
// inseriti, così si copiano sul telefono senza modificarli a mano.
import liquiditaScript from "../scriptable/Liquidita.js?raw";
import patrimonioScript from "../scriptable/Patrimonio.js?raw";
import portafoglioScript from "../scriptable/Portafoglio.js?raw";

const app = document.getElementById("app")!;

// WKWebView non espone i materiali nativi di iOS: la classe `.ios` attiva una
// versione CSS traslucida (blur, bordi chiari) vicina a Liquid Glass.
const isIOS =
  /iPad|iPhone|iPod/.test(navigator.userAgent) ||
  (navigator.platform === "MacIntel" && navigator.maxTouchPoints > 1);
if (isIOS) document.body.classList.add("ios");

if (api.demoMode) {
  document.body.classList.add("demo-mode");
  const bar = document.createElement("p");
  bar.className = "demo";
  bar.textContent = "Anteprima browser: dati finti, nessun file reale";
  document.body.prepend(bar);
}

type Screen =
  | "home"
  | "portfolio"
  | "invest"
  | "invest-new"
  | "invest-op"
  | "register"
  | "analytics"
  | "form"
  | "accounts"
  | "categories"
  | "reports"
  | "more"
  | "queue"
  | "import"
  | "transfer"
  | "documents"
  | "widgets"
  | "scriptable"
  | "quotes";

type InvestView =
  | "hub"
  | "ops"
  | "allocation"
  | "rebalance"
  | "performance"
  | "realized"
  | "tax"
  | "sell"
  | "lots";

type AnalysisTool =
  | "fire"
  | "montecarlo"
  | "bonds"
  | "mortgage"
  | "growth"
  | "pension"
  | "lifeline"
  | "scenario"
  | "decumulation"
  | "lots"
  | "taxes"
  | "property"
  | "vehicles"
  | "credits"
  | "portfolio"
  | "returns"
  | "salary"
  | "rentbuy"
  | "dti"
  | "payoff"
  | "coverage"
  | "mifid"
  | "backtest"
  | "currency"
  | "debt";

interface BondDraftRow {
  name: string;
  nominal: string;
  price: string;
  coupon: string;
  frequency: string;
  ytm: string;
  maturity: string;
}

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
let bio: biometric.BiometricState = { available: false, enabled: false };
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
let qrScanSession: { stop: () => void } | null = null;

let draft: Draft | null = null;
let formReturn: Screen = "home";
let formError = "";
let catKind: "expense" | "income" = "expense";
let renameId: string | null = null;
let importText = "";
let importRows: ImportRow[] = [];
const scrollMemory = new Map<Screen, number>();

let analysisTool: AnalysisTool | null = null;
let fireResult: api.FireResult | null = null;
let mcResult: api.MonteCarloResult | null = null;
let bondResult: api.BondLadderResult | null = null;
let mortgageResult: api.MortgageResult | null = null;
let growthResult: api.GrowthResult | null = null;
let pensionResult: api.PensionResult | null = null;
let lifelineResult: api.LifeLineResult | null = null;
let scenarioResult: api.ScenarioResult | null = null;
let decumulationResult: api.DecumulationResult | null = null;
let disposalResult: api.DisposalResult | null = null;
let taxResult: api.TaxResult | null = null;
let propertyResult: api.PropertyResult | null = null;
let vehicleResult: api.VehicleResult | null = null;
let creditsResult: api.CreditsResult | null = null;
let portfolioResult: api.PortfolioResult | null = null;
let returnsResult: api.ReturnsResult | null = null;
let salaryResult: api.SalaryResult | null = null;
let rentbuyResult: api.RentBuyResult | null = null;
let dtiResult: api.DtiResult | null = null;
let payoffResult: api.PayoffResultDto | null = null;
let coverageResult: api.CoverageResult | null = null;
let mifidResult: api.MifidResult | null = null;
let backtestResult: api.BacktestResult | null = null;
let currencyResult: api.CurrencyResult | null = null;
let debtResult: api.DebtResult | null = null;
let transferExportView: api.TransferExportView | null = null;
let transferImportView: api.TransferImportView | null = null;
let transferPending: api.TransferPreparedView | null = null;
let transferScrollTarget: string | null = null;
let documents: api.VaultDocument[] = [];
let qrLinkText = "";
let qrHost = "";
let qrPort = "";
let qrCode = "";
let qrKey = "";
let transferImportText = "";
let transferFileName = "";
let syncOfferView: api.SyncOfferView | null = null;
let syncStatusView: api.SyncStatusView | null = null;
let syncTimer: number | undefined;
let bondDraft: BondDraftRow[] = [];

/* ---------- investimenti ---------- */

let investView: InvestView = "hub";
let investAccounts: api.InvestAccount[] = [];
let portfolio: api.PortfolioRegisterDto | null = null;
let investOps: api.SecurityOperationsDto | null = null;
let investLots: api.LotsRegisterDto | null = null;
let investAllocation: api.AllocationReportDto | null = null;
let investPerformance: api.PerformanceReportDto | null = null;
let investRealized: api.RealizedDto | null = null;
let investTax: api.AnnualTaxDto | null = null;
let investSell: api.SellSimulatorDto | null = null;
let investRebalance: api.RebalanceDto | null = null;
let investedOn = todayIso();
let opDraft = {
  kind: "buy" as "buy" | "sell" | "dividend" | "coupon" | "fee",
  securityId: "",
  accountId: "",
  cashId: "",
  date: todayIso(),
  qty: "1",
  price: "",
  fees: "",
  memo: "",
};
let targetDraft: { label: string; weight: string }[] = [];

interface PensionDraftRow {
  kind: "tfr" | "pension";
  label: string;
  valued_on: string;
  value: string;
}

interface EventDraftRow {
  name: string;
  effect: "income" | "spending" | "capital";
  recurrence: "once" | "recurring";
  amount: string;
  starts_on: string;
  ends_on: string;
}

interface LotDraftRow {
  id: string;
  acquired_on: string;
  qty: string;
  unit_cost: string;
}

interface LossDraftRow {
  year: string;
  amount: string;
}

let pensionDraft: PensionDraftRow[] = [];
let eventDraft: EventDraftRow[] = [];
let lotDraft: LotDraftRow[] = [];
let lossDraft: LossDraftRow[] = [];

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
  const label = new Date(year, monthNumber - 1, 1).toLocaleDateString("it-IT", {
    month: "long",
    year: "numeric",
  });
  return label.charAt(0).toUpperCase() + label.slice(1);
}

function dateNumeric(value: string): string {
  const date = new Date(`${value}T12:00:00`);
  if (Number.isNaN(date.getTime())) return value;
  return date.toLocaleDateString("it-IT", { day: "2-digit", month: "2-digit", year: "numeric" });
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

/// Barra di avanzamento per i calcoli lunghi (Monte Carlo, FIRE, backtest,
/// performance). Il motore Rust è sincrono: la barra dice che sta lavorando.
function progressBar(label: string | null, percent?: number): void {
  let bar = document.getElementById("progress");
  if (!bar) {
    if (label === null) return;
    const created = document.createElement("div");
    created.id = "progress";
    created.className = "progress";
    created.setAttribute("role", "progressbar");
    created.setAttribute("aria-live", "polite");
    created.innerHTML = `<i></i><b></b><span></span>`;
    document.body.appendChild(created);
    bar = created;
  }
  const fill = bar.querySelector("i");
  const value = bar.querySelector("b");
  const text = bar.querySelector("span");
  if (label === null) {
    bar.classList.remove("on", "determinate");
    if (text) text.textContent = "";
    if (value) value.textContent = "";
    if (fill) fill.style.width = "";
    return;
  }
  bar.classList.add("on");
  if (typeof percent === "number") {
    const clamped = Math.max(0, Math.min(100, Math.round(percent)));
    bar.classList.add("determinate");
    bar.dataset.percent = String(clamped);
    bar.setAttribute("aria-valuemin", "0");
    bar.setAttribute("aria-valuemax", "100");
    bar.setAttribute("aria-valuenow", String(clamped));
    if (fill) fill.style.width = `${clamped}%`;
    if (value) value.textContent = `${clamped}%`;
  } else {
    bar.classList.remove("determinate");
    delete bar.dataset.percent;
    bar.removeAttribute("aria-valuenow");
    if (fill) fill.style.width = "";
    if (value) value.textContent = "";
  }
  if (text) text.textContent = label;
}

function nextPaint(): Promise<void> {
  return new Promise((resolve) => {
    requestAnimationFrame(() => window.setTimeout(resolve, 30));
  });
}

function scrollToFlash(): void {
  requestAnimationFrame(() => {
    const flash = document.getElementById("flash");
    if (flash) flash.scrollIntoView({ behavior: "smooth", block: "start" });
    else window.scrollTo(0, 0);
  });
}

function showErrorAtTop(text: string): void {
  message = { kind: "err", text };
  renderView();
  scrollToFlash();
}

async function run(task: () => Promise<void>, full = false, heavy?: string): Promise<void> {
  if (busy) return;
  busy = true;
  if (heavy) progressBar(heavy);
  try {
    await task();
    if (full || !status?.unlocked) {
      render();
      if (scrollTopNext) window.scrollTo(0, 0);
    } else {
      renderView();
    }
    if (transferScrollTarget) {
      const selector = transferScrollTarget;
      transferScrollTarget = null;
      requestAnimationFrame(() => {
        document.querySelector(selector)?.scrollIntoView({ behavior: "smooth", block: "start" });
      });
    }
  } catch (cause) {
    transferScrollTarget = null;
    message = { kind: "err", text: textOf(cause) };
    if (full || !status?.unlocked) render();
    else renderView();
    scrollToFlash();
  } finally {
    if (heavy) progressBar(null);
    scrollTopNext = false;
    busy = false;
  }
}

function succeed(text: string): void {
  message = { kind: "ok", text };
}

function setSubmitting(form: HTMLFormElement, label: string): void {
  const button = form.querySelector<HTMLButtonElement>('button[type="submit"]');
  if (button) {
    button.disabled = true;
    button.textContent = label;
  }
}

/* ---------- elementi comuni ---------- */

function header(): string {
  const back: Partial<Record<Screen, Screen>> = {
    categories: "more",
    reports: "more",
    queue: "more",
    import: "more",
    transfer: "more",
    documents: "more",
    form: formReturn,
    invest: "portfolio",
    "invest-new": "portfolio",
    "invest-op": "portfolio",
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

/// Barra in basso in vetro: si riduce mentre si scorre e torna grande quando
/// ci si ferma o si risale, come nelle app iOS.
function navBar(): string {
  if (!status?.unlocked || screen === "form") return "";
  const current =
    screen === "invest" || screen === "invest-new" || screen === "invest-op"
      ? "portfolio"
      : screen;
  const items: { screen: Screen; label: string; mark: string }[] = [
    { screen: "portfolio", label: "Portafoglio", mark: "◈" },
    { screen: "register", label: "Movimenti", mark: "≡" },
    { screen: "analytics", label: "Analisi", mark: "◔" },
    { screen: "accounts", label: "Conti", mark: "▦" },
    { screen: "more", label: "Altro", mark: "⋯" },
  ];
  return `<nav class="tabs" aria-label="Sezioni">
    ${items
      .map(
        (item) => `
      <button class="tab ${current === item.screen ? "on" : ""}" data-act="nav" data-screen="${item.screen}" aria-label="${item.label}">
        <span class="tab-mark" aria-hidden="true">${item.mark}</span>
        <span class="tab-label">${item.label}</span>
      </button>`,
      )
      .join("")}
  </nav>`;
}

/* ---------- accesso ---------- */

function biometricLabel(): string {
  return isIOS ? "Face ID o Touch ID" : "l'impronta o il volto";
}

async function refreshBiometric(): Promise<void> {
  bio = await biometric.status();
}

function biometricSection(): string {
  const label = biometricLabel();
  if (!bio.available) {
    return `<section class="card">
      <h2>Sblocco rapido</h2>
      <p class="muted">Face ID, Touch ID o l'impronta non sono disponibili su questo dispositivo. L'archivio si apre con la password.</p>
    </section>`;
  }
  if (bio.enabled) {
    return `<section class="card">
      <h2>Sblocco rapido</h2>
      <p class="muted">${label} è attivo: alla schermata di sblocco puoi aprire l'archivio senza digitare la password. La password resta sempre valida.</p>
      <button type="button" class="ghost wide" data-act="biometric-disable">Disattiva ${label}</button>
    </section>`;
  }
  return `<section class="card">
    <h2>Sblocco rapido</h2>
    <p class="muted">Apri l'archivio con ${label} invece della password. La password resta sempre valida. Conferma la password per attivarlo: il telefono la conserva protetta dal sistema e la usa solo dopo il controllo biometrico.</p>
    <form data-form="biometric-enable">
      <label>Password dell'archivio<input type="password" name="password" required minlength="8" autocomplete="current-password" /></label>
      <button type="submit">Attiva ${label}</button>
    </form>
  </section>`;
}

function gateScreen(): string {
  const exists = status?.exists === true;
  const biometricButton =
    exists && bio.available && bio.enabled
      ? `<button type="button" class="wide" data-act="biometric-unlock">Sblocca con ${biometricLabel()}</button>
      <p class="hint">Oppure inserisci la password dell'archivio.</p>`
      : "";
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
      ${biometricButton}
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
      <button class="wide" data-act="new">＋ Nuovo movimento</button>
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

function syncPensionDraft(): void {
  const rows = [...app.querySelectorAll<HTMLElement>("[data-pension-row]")];
  if (rows.length === 0) return;
  pensionDraft = rows.map((row) => {
    const get = (key: string): string =>
      row.querySelector<HTMLInputElement | HTMLSelectElement>(`[data-pension="${key}"]`)?.value ?? "";
    return {
      kind: get("kind") === "pension" ? "pension" : "tfr",
      label: get("label"),
      valued_on: get("valued_on"),
      value: get("value"),
    };
  });
}

function syncEventDraft(): void {
  const rows = [...app.querySelectorAll<HTMLElement>("[data-event-row]")];
  if (rows.length === 0) return;
  eventDraft = rows.map((row) => {
    const get = (key: string): string =>
      row.querySelector<HTMLInputElement | HTMLSelectElement>(`[data-event="${key}"]`)?.value ?? "";
    const effect = get("effect");
    return {
      name: get("name"),
      effect: effect === "spending" || effect === "capital" ? effect : "income",
      recurrence: get("recurrence") === "recurring" ? "recurring" : "once",
      amount: get("amount"),
      starts_on: get("starts_on"),
      ends_on: get("ends_on"),
    };
  });
}

function syncLotDraft(): void {
  const rows = [...app.querySelectorAll<HTMLElement>("[data-lot-row]")];
  if (rows.length === 0) return;
  lotDraft = rows.map((row) => {
    const get = (key: string): string =>
      row.querySelector<HTMLInputElement>(`[data-lot="${key}"]`)?.value ?? "";
    return {
      id: get("id"),
      acquired_on: get("acquired_on"),
      qty: get("qty"),
      unit_cost: get("unit_cost"),
    };
  });
}

function syncLossDraft(): void {
  const rows = [...app.querySelectorAll<HTMLElement>("[data-loss-row]")];
  if (rows.length === 0) return;
  lossDraft = rows.map((row) => {
    const get = (key: string): string =>
      row.querySelector<HTMLInputElement>(`[data-loss="${key}"]`)?.value ?? "";
    return { year: get("year"), amount: get("amount") };
  });
}

/// Copia nel draft dei titoli i valori digitati prima di aggiungere o togliere
/// una riga: senza questo, il ridisegno perderebbe i campi delle altre righe.
function syncBondDraft(): void {
  const rows = [...app.querySelectorAll<HTMLElement>("[data-bond-row]")];
  if (rows.length === 0) return;
  bondDraft = rows.map((row) => {
    const get = (key: string): string =>
      row.querySelector<HTMLInputElement | HTMLSelectElement>(`[data-bond="${key}"]`)?.value ?? "";
    return {
      name: get("name"),
      nominal: get("nominal"),
      price: get("price"),
      coupon: get("coupon"),
      frequency: get("frequency"),
      ytm: get("ytm"),
      maturity: get("maturity"),
    };
  });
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
      <button class="menu-row" data-act="nav" data-screen="transfer">
        <span class="grow"><strong>Trasferisci archivio</strong><span class="meta">Esporta, importa o sincronizza con il PC</span></span>
        <span class="chev">›</span>
      </button>
      <button class="menu-row" data-act="nav" data-screen="documents">
        <span class="grow"><strong>Documenti</strong><span class="meta">${documents.length > 0 ? `${documents.length} file in cassaforte` : "File della cassaforte, anche dal PC"}</span></span>
        <span class="chev">›</span>
      </button>
      ${
        isIOS || api.demoMode
          ? `<button class="menu-row" data-act="nav" data-screen="scriptable">
        <span class="grow"><strong>Dati per Scriptable</strong><span class="meta">${scriptableView?.enabled ? `Consenso: ${scriptableLevelLabel(scriptableView.level)}` : "Spento: nessun dato esposto"}</span></span>
        <span class="chev">›</span>
      </button>`
          : `<button class="menu-row" data-act="nav" data-screen="widgets">
        <span class="grow"><strong>Widget</strong><span class="meta">Conti mostrati e anteprima delle misure</span></span>
        <span class="chev">›</span>
      </button>`
      }
      <button class="menu-row" data-act="nav" data-screen="quotes">
        <span class="grow"><strong>Prezzi di mercato</strong><span class="meta">${quotesAllowed ? "Rete accesa per Yahoo Finance" : "Rete spenta: prezzi manuali"}</span></span>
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

    ${biometricSection()}

    <section class="card">
      <h2>Archivio</h2>
      <p class="muted">File cifrato sul telefono. Nessun dato esce dal dispositivo.</p>
      <p class="fingerprint">${esc(status?.path ?? "")}</p>
      <button class="danger wide" data-act="lock">Blocca l'archivio</button>
    </section>`;
}

/* ---------- trasferimento cifrato dell'archivio ---------- */

function sizeText(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${numText(bytes / 1024, 1)} kB`;
  return `${numText(bytes / (1024 * 1024), 2)} MB`;
}

function syncStateText(): string {
  if (!syncOfferView) return "";
  const status = syncStatusView;
  if (!status) return "In attesa che l'altro dispositivo si colleghi.";
  if (status.delivered) return "Riuscito: l'altro dispositivo ha ricevuto il bundle.";
  if (status.error) return `Errore: ${status.error}`;
  if (status.closed) return "Scaduto: nessun dispositivo si è collegato.";
  return "In attesa che l'altro dispositivo si colleghi.";
}

function transferScreen(): string {
  const demo = api.demoMode
    ? `<p class="hint">Anteprima browser: file e trasferimento sono demo, nessun archivio reale.</p>`
    : "";
  const exported = transferExportView
    ? `<section class="card"><h2>File pronto</h2>
        <div class="grid2">
          <div class="metric"><span>Dimensione</span><strong>${sizeText(transferExportView.size_bytes)}</strong></div>
          <div class="metric"><span>Impronta SHA-256</span><strong class="fingerprint">${esc(transferExportView.sha256.slice(0, 16))}…</strong></div>
        </div>
        <p class="hint">Il file è cifrato con la password dell'archivio: senza quella non si apre.</p>
        <button data-act="transfer-download">Scarica ${esc(transferExportView.file_name)}</button>
      </section>`
    : "";
  const pending = transferPending
    ? `<section class="card" id="transfer-confirm">
        <h2>Conferma importazione</h2>
        <p class="muted">Password corretta: il backup è stato scaricato, decifrato e verificato. Impronta SHA-256 <span class="fingerprint">${esc(transferPending.sha256.slice(0, 16))}…</span> · ${sizeText(transferPending.size_bytes)}</p>
        <p class="notice">${transferPending.replaces_existing
          ? "L'archivio attuale verrà sostituito solo dopo la conferma. Cifra conserva una copia dell'archivio precedente accanto al nuovo."
          : "Verrà creato un nuovo archivio dall'importazione."}</p>
        <p class="hint">Nessun dato viene modificato finché non tocchi «Conferma e sostituisci».</p>
        <div class="row">
          <button class="danger" data-act="transfer-confirm">Conferma e sostituisci</button>
          <button class="ghost" data-act="transfer-cancel">Annulla</button>
        </div>
      </section>`
    : "";
  const imported = transferImportView
    ? `<section class="card" id="transfer-imported" data-transfer-imported="1">
        <h2>Archivio ripristinato</h2>
        <div class="grid2">
          <div class="metric"><span>Conti presenti</span><strong>${transferImportView.accounts}</strong></div>
          <div class="metric"><span>Documenti in cassaforte</span><strong>${transferImportView.documents}</strong></div>
          <div class="metric"><span>Dimensione</span><strong>${sizeText(transferImportView.size_bytes)}</strong></div>
        </div>
        <p class="hint">Archivio sostituito. I movimenti sono nella scheda «Movimenti»; i fogli importati sono in «Altro › Documenti».</p>
        <button data-act="nav" data-screen="documents">Apri Documenti</button>
      </section>`
    : "";
  const offer = syncOfferView
    ? `<section class="card" id="sync-offer" data-sync-offer="1"><h2>Codice di pairing</h2>
        <p class="pair-code">${esc(syncOfferView.code)}</p>
        <div class="qr-wrap">${
          // Il QR contiene gli stessi dati del codice: si inquadra con la
          // fotocamera dell'altro telefono sulla stessa rete Wi-Fi.
          qrSvg(pairingLink(syncOfferView), 240)
        }</div>
        <p class="muted center">Inquadra questo codice con l'altro telefono, oppure digita indirizzo <strong>${esc(syncOfferView.host)}</strong> porta <strong>${syncOfferView.port}</strong> e il codice.</p>
        <p class="hint">${esc(syncStateText())}</p>
        <div class="row">
          <button class="ghost" data-act="sync-check">Controlla</button>
          <button class="link danger-text" data-act="sync-cancel">Chiudi pairing</button>
        </div>
        <p class="hint">Il codice scade dopo ${syncOfferView.ttl_seconds} secondi. Il bundle viaggia solo sulla rete locale.</p>
      </section>`
    : "";
  return `
    <section class="card">
      <h1>Trasferisci archivio</h1>
      <p class="muted">Porta tutto l'archivio e i documenti su un altro telefono o sul PC. Il file è cifrato con la password dell'archivio del dispositivo che invia: chi non la conosce non legge nulla.</p>
      ${demo}
    </section>
    ${pending}

    <section class="card">
      <h2>Esporta</h2>
      <p class="muted">Crea un file <code>.cifrabak</code> con archivio e portachiavi.</p>
      <form data-form="transfer-export">
        <label>Password dell'archivio<input type="password" name="password" required minlength="8" autocomplete="current-password" /></label>
        <button type="submit">Crea il file cifrato</button>
      </form>
    </section>
    ${exported}

    <section class="card">
      <h2>Importa</h2>
      <p class="muted">Scegli un file <code>.cifrabak</code> o incolla il testo Base64. Prima del controllo non viene modificato nulla; se password o file non sono validi l'archivio attuale resta com'è. Dopo il controllo dovrai confermare la sostituzione.</p>
      <form data-form="transfer-import">
        <label class="file-btn">Scegli file .cifrabak<input type="file" accept=".cifrabak,.bak,application/octet-stream" data-transfer-file hidden /></label>
        ${transferFileName ? `<p class="hint">Letto: ${esc(transferFileName)}</p>` : ""}
        <label>Oppure testo Base64<textarea name="bundle" rows="3" data-transfer-text>${esc(transferImportText)}</textarea></label>
        <label>Password del file<input type="password" name="password" required minlength="8" autocomplete="current-password" /></label>
        <button type="submit">Controlla file</button>
      </form>
    </section>
    ${imported}

    <section class="card">
      <h2>Invia con pairing</h2>
      <p class="muted">Apri un pairing per 3 minuti: l'altro dispositivo Cifra sulla stessa rete riceve il bundle. Inserisci la password di questo archivio: sull'altro dispositivo va inserita la stessa password.</p>
      <form data-form="sync-start" novalidate>
        <label>Password di questo archivio<input type="password" name="password" required minlength="8" autocomplete="current-password" /></label>
        <button type="submit">Avvia pairing</button>
      </form>
    </section>
    ${offer}

    <section class="card" id="sync-receive" data-sync-receive="1">
      <h2>Ricevi dal PC o da un altro dispositivo</h2>
      <p class="muted">Tocca «Inquadra il QR» e punta la fotocamera sul codice mostrato dal PC. Oppure inserisci indirizzo, porta e codice a mano. Il backup viene scaricato, verificato e applicato automaticamente. Se il file non è valido l'archivio attuale resta com'è.</p>
      <p class="hint"><strong>Quale password?</strong> Quella dell'archivio del PC che mostra il QR, la stessa che apri sul computer. Dopo l'importazione diventa la password dell'archivio del telefono.</p>
      <form data-form="sync-pull" novalidate>
        <button type="button" class="ghost wide" data-act="qr-scan">Inquadra il QR con la fotocamera</button>
        <label>Link dal QR
          <input name="link" data-qr-link value="${esc(qrLinkText)}" placeholder="cifra://pair?host=…&port=…&code=…" autocomplete="off" />
        </label>
        <p class="hint" data-qr-hint></p>
        <input type="hidden" name="key" value="${esc(qrKey)}" />
        <div class="row stack">
          <label>Indirizzo<input name="host" value="${esc(qrHost)}" placeholder="es. 192.168.1.24" required autocomplete="off" /></label>
          <label>Porta<input name="port" inputmode="numeric" value="${esc(qrPort)}" placeholder="es. 51820" required autocomplete="off" /></label>
        </div>
        <div class="row stack">
          <label>Codice a 6 cifre<input name="code" inputmode="numeric" minlength="6" maxlength="6" value="${esc(qrCode)}" placeholder="6 cifre" required autocomplete="off" /></label>
          <label>Password dell'archivio del PC<input type="password" name="password" required minlength="8" autocomplete="current-password" /></label>
        </div>
        <button type="submit">Scarica e controlla</button>
      </form>
    </section>`;
}

async function loadDocuments(): Promise<void> {
  documents = await api.vaultDocuments();
}

function documentsScreen(): string {
  const rows = documents
    .map(
      (doc) => `<article class="event">
        <div class="event-main">
          <strong>${esc(doc.file_name || doc.title)}</strong>
          <span class="meta">${esc(doc.kind_label)} · ${sizeText(doc.size_bytes)}${
            doc.created_at ? ` · ${esc(dateNumeric(doc.created_at.slice(0, 10)))}` : ""
          }</span>
          <span class="fingerprint">SHA-256 ${esc(doc.sha256)}</span>
        </div>
        <div class="row">
          <button class="ghost" data-act="document-download" data-id="${esc(doc.id)}">Scarica file</button>
        </div>
      </article>`,
    )
    .join("");
  return `<section class="card">
    <h1>Documenti</h1>
    <p class="muted">Allegati della cassaforte, compresi i fogli importati dal PC con il pairing QR. Restano in sola lettura e si aprono solo con l'archivio sbloccato.</p>
    ${rows || `<p class="empty">Nessun documento in cassaforte.</p>`}
  </section>`;
}

function closeQrScanner(): void {
  const session = qrScanSession;
  qrScanSession = null;
  session?.stop();
}

/// Legge il QR di pairing con la fotocamera: riempie il modulo di ricezione
/// con indirizzo, porta, codice e chiave di sessione. La password non è mai
/// nel QR: la inserisce l'utente e deve essere uguale a quella dell'altro
/// dispositivo. La fotocamera si chiude appena il codice è letto.
function openQrScanner(): void {
  closeQrScanner();
  const form = document.querySelector<HTMLFormElement>('form[data-form="sync-pull"]');
  const hint = form?.querySelector<HTMLElement>("[data-qr-hint]");
  const linkInput = form?.querySelector<HTMLInputElement>("[data-qr-link]");
  if (!form || !linkInput) return;
  const applyQr = (raw: string): boolean => {
    const link = raw.trim();
    if (!link.startsWith("cifra://pair?")) {
      if (hint) hint.textContent = "Questo non è un QR di Cifra: usa quello mostrato dal PC.";
      return false;
    }
    const parsed = parsePairingLink(link);
    if (!parsed) {
      if (hint) hint.textContent = "QR di Cifra non valido: riprova o inserisci i dati a mano.";
      return false;
    }
    linkInput.value = link;
    linkInput.dispatchEvent(new Event("input", { bubbles: true }));
    if (hint) {
      hint.textContent = `QR letto: PC ${parsed.host}:${parsed.port}, codice ${parsed.code}. Inserisci la password dell'archivio del PC e tocca «Scarica e controlla».`;
    }
    closeQrScanner();
    form.querySelector<HTMLInputElement>('input[name="password"]')?.focus();
    return true;
  };
  const overlay = document.createElement("div");
  overlay.className = "qr-scanner";
  overlay.innerHTML = `<div class="qr-scanner-box">
    <video playsinline muted autoplay></video>
    <canvas hidden></canvas>
    <p class="hint" data-qr-scan-hint>Inquadra il QR mostrato dal PC.</p>
    <div class="row">
      <button type="button" class="ghost" data-qr-photo-pick>Usa una foto del QR</button>
      <button type="button" class="ghost" data-qr-close>Chiudi</button>
    </div>
    <input type="file" accept="image/*" capture="environment" data-qr-photo hidden />
  </div>`;
  document.body.appendChild(overlay);
  const video = overlay.querySelector("video") as HTMLVideoElement;
  const canvas = overlay.querySelector("canvas") as HTMLCanvasElement;
  const photoInput = overlay.querySelector("input[data-qr-photo]") as HTMLInputElement;
  const scanHint = overlay.querySelector<HTMLElement>("[data-qr-scan-hint]");
  let stream: MediaStream | null = null;
  let timer: number | undefined;
  let stopped = false;
  let wrongShown = false;
  let photoBusy = false;
  const session = {
    stop: () => {
      if (stopped) return;
      stopped = true;
      if (timer !== undefined) window.clearInterval(timer);
      if (stream) for (const track of stream.getTracks()) track.stop();
      overlay.remove();
      if (qrScanSession === session) qrScanSession = null;
    },
  };
  qrScanSession = session;
  const readPhoto = (file: File): void => {
    if (photoBusy) return;
    photoBusy = true;
    if (scanHint) scanHint.textContent = "Leggo il QR dalla foto…";
    const url = URL.createObjectURL(file);
    const image = new Image();
    image.onload = () => {
      URL.revokeObjectURL(url);
      const scale = Math.min(1, 1400 / Math.max(image.naturalWidth, image.naturalHeight));
      const width = Math.max(1, Math.round(image.naturalWidth * scale));
      const height = Math.max(1, Math.round(image.naturalHeight * scale));
      canvas.width = width;
      canvas.height = height;
      const context = canvas.getContext("2d", { willReadFrequently: true });
      photoBusy = false;
      if (!context) {
        if (scanHint) scanHint.textContent = "Foto non leggibile: riprova o inserisci i dati a mano.";
        return;
      }
      context.drawImage(image, 0, 0, width, height);
      const frame = context.getImageData(0, 0, width, height);
      const decoded = jsQR(frame.data, width, height, { inversionAttempts: "attemptBoth" });
      if (!decoded) {
        if (scanHint) scanHint.textContent = "QR non riconosciuto nella foto: avvicinati al codice e riprova.";
        return;
      }
      if (!applyQr(decoded.data) && scanHint) {
        scanHint.textContent = "La foto non contiene il QR di Cifra del PC: inquadralo meglio.";
      }
    };
    image.onerror = () => {
      URL.revokeObjectURL(url);
      photoBusy = false;
      if (scanHint) scanHint.textContent = "Foto non leggibile: riprova o inserisci i dati a mano.";
    };
    image.src = url;
  };
  photoInput.addEventListener("change", () => {
    const file = photoInput.files?.[0];
    if (file) readPhoto(file);
  });
  overlay.addEventListener("click", (event) => {
    const target = event.target as HTMLElement;
    if (target.closest("[data-qr-photo-pick]")) {
      photoInput.click();
      return;
    }
    if (target.closest("[data-qr-close]") || target === overlay) session.stop();
  });
  if (!navigator.mediaDevices?.getUserMedia) {
    if (scanHint) {
      scanHint.textContent =
        "Fotocamera in diretta non disponibile: tocca «Usa una foto del QR» e fotografa il codice sul PC.";
    }
    return;
  }
  void navigator.mediaDevices
    .getUserMedia({ video: { facingMode: { ideal: "environment" } }, audio: false })
    .then((media) => {
      if (stopped) {
        for (const track of media.getTracks()) track.stop();
        return;
      }
      stream = media;
      video.srcObject = media;
      void video.play().catch(() => undefined);
      const context = canvas.getContext("2d", { willReadFrequently: true });
      timer = window.setInterval(() => {
        if (stopped || !context || video.readyState < 2 || video.videoWidth === 0) return;
        const scale = Math.min(1, 1024 / Math.max(video.videoWidth, video.videoHeight));
        const width = Math.max(1, Math.round(video.videoWidth * scale));
        const height = Math.max(1, Math.round(video.videoHeight * scale));
        if (canvas.width !== width || canvas.height !== height) {
          canvas.width = width;
          canvas.height = height;
        }
        context.drawImage(video, 0, 0, width, height);
        const frame = context.getImageData(0, 0, width, height);
        const decoded = jsQR(frame.data, width, height, { inversionAttempts: "attemptBoth" });
        if (!decoded) return;
        const link = decoded.data.trim();
        if (!link.startsWith("cifra://pair?")) {
          if (scanHint && !wrongShown) {
            scanHint.textContent = "Questo non è un QR di Cifra: usa quello mostrato dal PC.";
            wrongShown = true;
          }
          return;
        }
        const parsed = parsePairingLink(link);
        if (!parsed) {
          if (scanHint) scanHint.textContent = "QR di Cifra non valido: riprova o inserisci i dati a mano.";
          return;
        }
        applyQr(link);
      }, 150);
    })
    .catch(() => {
      if (scanHint) {
        scanHint.textContent =
          "Fotocamera in diretta non disponibile o permesso negato: tocca «Usa una foto del QR» e fotografa il codice sul PC.";
      }
    });
}

function downloadBase64(fileName: string, mime: string, dataBase64: string): void {
  const binary = atob(dataBase64);
  const bytes = new Uint8Array(binary.length);
  for (let index = 0; index < binary.length; index += 1) bytes[index] = binary.charCodeAt(index);
  const blob = new Blob([bytes], { type: mime || "application/octet-stream" });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = fileName;
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 1000);
}

function downloadTransfer(): void {
  if (!transferExportView) return;
  downloadBase64(
    transferExportView.file_name,
    "application/octet-stream",
    transferExportView.data_base64,
  );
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

/* ---------- analisi e pianificazione ---------- */

function inputMoney(minor: number): string {
  return (Math.max(0, minor) / 100).toFixed(2).replace(".", ",");
}

function numText(value: number, digits = 2): string {
  return value.toLocaleString("it-IT", {
    minimumFractionDigits: digits,
    maximumFractionDigits: digits,
  });
}

/// Testo decimale per il motore Rust: virgola o punto, migliaia tolte.
function decimalValue(raw: string): string {
  const text = raw.trim().replace(/\s|€/g, "");
  if (text.includes(",") && text.includes(".")) return text.replace(/\./g, "").replace(",", ".");
  return text.replace(",", ".");
}

function percentText(value: number, digits = 1): string {
  return `${(value * 100).toLocaleString("it-IT", {
    minimumFractionDigits: digits,
    maximumFractionDigits: digits,
  })}%`;
}

interface AnalysisItem {
  tool: AnalysisTool;
  label: string;
  detail: string;
}

const ANALYSIS_GROUPS: { title: string; items: AnalysisItem[] }[] = [
  {
    title: "Patrimonio e investimenti",
    items: [
      { tool: "lots", label: "Lotti e vendita", detail: "Costo fiscale FIFO, LIFO, medio o lotto scelto" },
      { tool: "taxes", label: "Plusvalenze e tasse", detail: "Imposta, compensazione e minusvalenze residue" },
      { tool: "bonds", label: "Scala obbligazionaria", detail: "Valore, cedole, duration e shock di tassi" },
      { tool: "portfolio", label: "Allocazione e ribilanciamento", detail: "Pesi, concentrazione e prossimi versamenti" },
      { tool: "returns", label: "Rendimenti e rischio", detail: "XIRR, volatilità, Sharpe e drawdown" },
      { tool: "property", label: "Immobili", detail: "Valore, rendita, LTV e proiezione" },
      { tool: "vehicles", label: "Veicoli", detail: "Deprezzamento fra acquisto e oggi" },
      { tool: "credits", label: "Crediti", detail: "Valore attuale e variazione dei crediti" },
    ],
  },
  {
    title: "Pianificazione e pensione",
    items: [
      { tool: "fire", label: "FIRE", detail: "Probabilità di indipendenza e numero FIRE" },
      { tool: "montecarlo", label: "Monte Carlo", detail: "Distribuzione del capitale fra N anni" },
      { tool: "growth", label: "Crescita del capitale", detail: "Interesse composto, inflazione e tempo di raddoppio" },
      { tool: "lifeline", label: "Linea della vita", detail: "Eventi, reddito, spesa e capitale anno per anno" },
      { tool: "scenario", label: "Scenari", detail: "Crollo, perdita di lavoro e inflazione alta" },
      { tool: "decumulation", label: "Decumulo", detail: "Prelievi, soglie di guardia e rendita" },
      { tool: "pension", label: "Previdenza e TFR", detail: "Crescita dalle valutazioni registrate" },
      { tool: "salary", label: "Stipendio", detail: "Netto da lordo, contributi e addizionali" },
      { tool: "rentbuy", label: "Affitto o acquisto", detail: "Confronto a lungo termine" },
      { tool: "mifid", label: "Adeguatezza MiFID", detail: "Profilo, rischio e strumento" },
      { tool: "backtest", label: "Backtest storico", detail: "Azioni e obbligazioni dal 1990" },
      { tool: "currency", label: "Cambi", detail: "Quota estera e conversione in euro" },
    ],
  },
  {
    title: "Debito e protezione",
    items: [
      { tool: "mortgage", label: "Mutuo", detail: "Rata, interessi e ammortamento" },
      { tool: "debt", label: "Debito ed estinzione", detail: "Residuo, estinzione anticipata e nuovo tasso" },
      { tool: "payoff", label: "Piano di estinzione", detail: "Palla di neve contro valanga" },
      { tool: "dti", label: "DTI", detail: "Rate sul reddito mensile" },
      { tool: "coverage", label: "Copertura assicurativa", detail: "Bisogni, polizze e vuoti" },
    ],
  },
];

function analysisTitle(tool: AnalysisTool): string {
  for (const group of ANALYSIS_GROUPS) {
    const found = group.items.find((item) => item.tool === tool);
    if (found) return found.label;
  }
  return "Analisi";
}

function analyticsHub(): string {
  return `
    <section class="card">
      <h1>Analisi</h1>
      <p class="muted">Gli stessi motori del desktop, calcolati sul telefono. Numeri, non consigli.</p>
    </section>
    ${ANALYSIS_GROUPS.map(
      (group) => `
      <section class="card">
        <h2>${group.title}</h2>
        ${group.items
          .map(
            (item) => `
          <button class="menu-row" data-act="analysis-tool" data-tool="${item.tool}">
            <span class="grow"><strong>${item.label}</strong><span class="meta">${item.detail}</span></span>
            <span class="chev">›</span>
          </button>`,
          )
          .join("")}
      </section>`,
    ).join("")}
    <section class="card">
      <h2>Altre analisi</h2>
      <button class="menu-row" data-act="nav" data-screen="reports">
        <span class="grow"><strong>Bilancio</strong><span class="meta">Entrate, uscite e ripartizione del mese</span></span><span class="chev">›</span>
      </button>
      <button class="menu-row" data-act="nav" data-screen="categories">
        <span class="grow"><strong>Budget</strong><span class="meta">Limiti mensili per categoria</span></span><span class="chev">›</span>
      </button>
    </section>`;
}

function fanChart(paths: api.FirePath[]): string {
  if (paths.length < 2) return "";
  const max = Math.max(1, ...paths.map((point) => Math.max(point.p90_minor, point.median_minor)));
  const width = 320;
  const height = 150;
  const pad = 8;
  const x = (index: number): number =>
    pad + (index * (width - pad * 2)) / Math.max(1, paths.length - 1);
  const y = (value: number): number =>
    height - pad - (Math.max(0, value) / max) * (height - pad * 2);
  const upper = paths
    .map((point, index) => `${index ? "L" : "M"}${x(index).toFixed(1)},${y(point.p90_minor).toFixed(1)}`)
    .join(" ");
  const lower = paths
    .map((point, index) => `L${x(paths.length - 1 - index).toFixed(1)},${y(point.p10_minor).toFixed(1)}`)
    .join(" ");
  const median = paths
    .map((point, index) => `${index ? "L" : "M"}${x(index).toFixed(1)},${y(point.median_minor).toFixed(1)}`)
    .join(" ");
  return `<svg class="fan" viewBox="0 0 ${width} ${height}" role="img" aria-label="Fascia p10-p90 del capitale nel tempo">
    <path class="fan-area" d="${upper} ${lower} Z" />
    <path class="fan-median" d="${median}" />
    <text x="${pad}" y="${height - 1}" class="fan-label">${paths[0].age} anni</text>
    <text x="${width - pad}" y="${height - 1}" class="fan-label" text-anchor="end">${
      paths[paths.length - 1].age
    } anni</text>
  </svg>`;
}

function firePanel(): string {
  const capital = Math.max(0, totalBalance());
  const annualExpenses = Math.max(1200000, summary.expense_minor * 12);
  const annualContribution = Math.max(0, (summary.income_minor - summary.expense_minor) * 12);
  return `
    <section class="card">
      <h2>FIRE e Monte Carlo</h2>
      <p class="muted">Quando il capitale può mantenere le spese? La probabilità è la quota di scenari che non esauriscono il capitale. Non è una previsione.</p>
      <form data-form="fire">
        <div class="row stack">
          <label>Età oggi<input name="age" type="number" min="18" max="90" value="40" required /></label>
          <label>Indipendenza<input name="independence" type="number" min="18" max="90" value="55" required /></label>
          <label>Età finale<input name="final" type="number" min="19" max="100" value="85" required /></label>
        </div>
        <label>Capitale di oggi<input name="capital" inputmode="decimal" value="${inputMoney(capital)}" required /></label>
        <div class="row stack">
          <label>Versamento annuo<input name="contribution" inputmode="decimal" value="${inputMoney(annualContribution)}" /></label>
          <label>Spesa annua<input name="expenses" inputmode="decimal" value="${inputMoney(annualExpenses)}" required /></label>
        </div>
        <div class="row stack">
          <label>Pensione mensile<input name="pension" inputmode="decimal" value="0,00" /></label>
          <label>Età pensione<input name="pension_age" type="number" min="0" max="100" value="67" /></label>
        </div>
        <details class="assumptions">
          <summary>Ipotesi di rendimento, inflazione e tasse</summary>
          <div class="row stack">
            <label>Quota azioni %<input name="equity" inputmode="decimal" value="60" /></label>
            <label>Rendimento azioni %<input name="equity_return" inputmode="decimal" value="7" /></label>
            <label>Volatilità azioni %<input name="equity_vol" inputmode="decimal" value="15" /></label>
          </div>
          <div class="row stack">
            <label>Rendimento obbligazioni %<input name="bond_return" inputmode="decimal" value="3" /></label>
            <label>Volatilità obbligazioni %<input name="bond_vol" inputmode="decimal" value="5" /></label>
            <label>Inflazione %<input name="inflation" inputmode="decimal" value="2" /></label>
          </div>
          <div class="row stack">
            <label>Tasso prelievo %<input name="swr" inputmode="decimal" value="4" /></label>
            <label>Buffer anni<input name="buffer" inputmode="decimal" value="2" /></label>
            <label>Scenari<input name="scenarios" type="number" min="100" max="20000" value="2000" /></label>
          </div>
          <div class="row stack">
            <label>Plusvalenza %<input name="cg_tax" inputmode="decimal" value="26" /></label>
            <label>Tassa patrimonio %<input name="wealth_tax" inputmode="decimal" value="0,2" /></label>
            <label>Commissione prelievo %<input name="fee" inputmode="decimal" value="0,2" /></label>
          </div>
          <div class="row stack">
            <label>Tassa pensione %<input name="pension_tax" inputmode="decimal" value="26" /></label>
            <label>Quota di carico %<input name="cost_basis" inputmode="decimal" value="70" /></label>
            <label>Seme<input name="seed" type="number" min="0" value="42" /></label>
          </div>
        </details>
        <button type="submit">Simula il piano</button>
      </form>
    </section>
    ${fireResult ? fireResultView(fireResult) : ""}`;
}

function fireResultView(result: api.FireResult): string {
  const last = result.paths[result.paths.length - 1];
  const gap = result.funding_gap_minor;
  return `
    <section class="card">
      <div class="title-row"><h2>Esito FIRE</h2><span class="badge">${result.scenarios} scenari</span></div>
      <div class="metric-hero ${result.success_probability < 0.7 ? "neg" : "pos"}">
        <strong>${Math.round(result.success_probability * 100)}%</strong>
        <span>probabilità di mantenere il capitale fino a ${last ? last.age : "fine piano"} anni</span>
      </div>
      <p class="hint">Intervallo di confidenza 95%: ${percentText(result.success_ci95_low)} – ${percentText(result.success_ci95_high)}.</p>
      ${fanChart(result.paths)}
      <div class="grid2">
        <div class="metric"><span>Capitale necessario (numero FIRE)</span><strong>${fmt(result.fire_number_minor)}</strong></div>
        <div class="metric"><span>Capitale mediano a fine piano (oggi)</span><strong>${fmt(result.p50_final_minor)}</strong></div>
        <div class="metric"><span>Prelievo mensile sostenibile</span><strong>${fmt(result.sustainable_monthly_withdrawal_minor)}</strong></div>
        <div class="metric"><span>${gap > 0 ? "Manca" : "Avanza"}</span><strong class="${gap > 0 ? "neg" : "pos"}">${fmt(gap)}</strong></div>
      </div>
      <details class="assumptions">
        <summary>Dettagli degli scenari</summary>
        <div class="grid2">
          <div class="metric"><span>Finale nominale p10 / p50 / p90</span><strong>${fmt(result.p10_final_nominal_minor)} · ${fmt(result.p50_final_nominal_minor)} · ${fmt(result.p90_final_nominal_minor)}</strong></div>
          <div class="metric"><span>All'indipendenza (oggi) p10 / p50 / p90</span><strong>${fmt(result.p10_at_independence_minor)} · ${fmt(result.p50_at_independence_minor)} · ${fmt(result.p90_at_independence_minor)}</strong></div>
          <div class="metric"><span>Capitale richiesto all'indipendenza</span><strong>${fmt(result.required_capital_at_independence_minor)}</strong></div>
          <div class="metric"><span>Età mediana FIRE</span><strong>${result.median_fire_age ?? "—"}${result.median_fire_age ? " anni" : ""}</strong></div>
          <div class="metric"><span>Anni mediani al numero FIRE</span><strong>${result.median_years_to_fire ?? "—"}</strong></div>
          <div class="metric"><span>Età mediana di esaurimento</span><strong>${result.median_depletion_age ?? "—"}</strong></div>
        </div>
      </details>
      <p class="hint">${esc(result.disclaimer)} · semi riproducibile ${result.seed}</p>
    </section>`;
}

function monteCarloPanel(): string {
  const capital = Math.max(0, totalBalance());
  return `
    <section class="card">
      <h2>Monte Carlo</h2>
      <p class="muted">Quanto può valere il capitale fra N anni con rendimento e volatilità scelti. La probabilità è la quota di scenari sopra l'obiettivo.</p>
      <form data-form="montecarlo">
        <div class="row stack">
          <label>Capitale iniziale<input name="initial" inputmode="decimal" value="${inputMoney(capital)}" required /></label>
          <label>Versamento mensile<input name="monthly" inputmode="decimal" value="300,00" /></label>
        </div>
        <div class="row stack">
          <label>Anni<input name="years" type="number" min="1" max="60" value="20" required /></label>
          <label>Obiettivo<input name="target" inputmode="decimal" value="${inputMoney(Math.max(50000000, capital * 2))}" required /></label>
        </div>
        <div class="row stack">
          <label>Rendimento annuo %<input name="return" inputmode="decimal" value="6" /></label>
          <label>Volatilità %<input name="vol" inputmode="decimal" value="15" /></label>
          <label>Inflazione %<input name="inflation" inputmode="decimal" value="2" /></label>
        </div>
        <div class="row stack">
          <label>Scenari<input name="scenarios" type="number" min="100" max="20000" value="2000" /></label>
          <label>Seme<input name="seed" type="number" min="0" value="42" /></label>
        </div>
        <button type="submit">Simula</button>
      </form>
    </section>
    ${mcResult ? mcResultView(mcResult) : ""}`;
}

function mcResultView(result: api.MonteCarloResult): string {
  return `
    <section class="card">
      <div class="title-row"><h2>Esito Monte Carlo</h2><span class="badge">${result.scenarios} scenari</span></div>
      <div class="metric-hero ${result.success_probability < 0.7 ? "neg" : "pos"}">
        <strong>${Math.round(result.success_probability * 100)}%</strong>
        <span>scenari sopra l'obiettivo</span>
      </div>
      <div class="grid2">
        <div class="metric"><span>Pessimo (p10)</span><strong>${fmt(result.p10_minor)}</strong></div>
        <div class="metric"><span>Mediano (p50)</span><strong>${fmt(result.p50_minor)}</strong></div>
        <div class="metric"><span>Buono (p90)</span><strong>${fmt(result.p90_minor)}</strong></div>
        <div class="metric"><span>Confidenza 95%</span><strong>${percentText(result.success_ci95_low)} – ${percentText(result.success_ci95_high)}</strong></div>
      </div>
      <p class="hint">${esc(result.disclaimer)} · seme ${result.seed}</p>
    </section>`;
}

function defaultBondRow(): BondDraftRow {
  const year = new Date().getFullYear() + 5;
  return {
    name: "BTP",
    nominal: "10.000,00",
    price: "98,00",
    coupon: "3,50",
    frequency: "2",
    ytm: "3,20",
    maturity: `${year}-12-31`,
  };
}

function ensureBondDraft(): void {
  if (bondDraft.length === 0) bondDraft = [defaultBondRow()];
}

function bondEditor(): string {
  ensureBondDraft();
  return bondDraft
    .map(
      (row, index) => `
      <div class="bond-row" data-bond-row>
        <label>Nome<input data-bond="name" value="${esc(row.name)}" maxlength="60" required /></label>
        <div class="row stack">
          <label>Nominale €<input data-bond="nominal" inputmode="decimal" value="${esc(row.nominal)}" required /></label>
          <label>Prezzo /100<input data-bond="price" inputmode="decimal" value="${esc(row.price)}" required /></label>
        </div>
        <div class="row stack">
          <label>Cedola %<input data-bond="coupon" inputmode="decimal" value="${esc(row.coupon)}" /></label>
          <label>Rendimento %<input data-bond="ytm" inputmode="decimal" value="${esc(row.ytm)}" /></label>
        </div>
        <div class="row stack">
          <label>Scadenza<input data-bond="maturity" type="date" value="${esc(row.maturity)}" required /></label>
          <label>Cedole/anno
            <select data-bond="frequency">
              ${[0, 1, 2, 4, 12]
                .map((value) => `<option value="${value}" ${row.frequency === String(value) ? "selected" : ""}>${value === 0 ? "Zero" : value}</option>`)
                .join("")}
            </select>
          </label>
        </div>
        ${bondDraft.length > 1 ? `<button type="button" class="link danger-text" data-act="bond-remove" data-index="${index}">Rimuovi titolo</button>` : ""}
      </div>`,
    )
    .join("");
}

function bondsPanel(): string {
  return `
    <section class="card">
      <h2>Scala obbligazionaria</h2>
      <p class="muted">Inserisci i titoli che possiedi: scadenza, nominale, prezzo di carico, cedola e rendimento. L'analisi mostra valore, durata, cedole e scalini mancanti. Valori al lordo delle imposte.</p>
      <form data-form="bonds">
        <div class="row stack">
          <label>Data di oggi<input type="date" name="settlement" value="${todayIso()}" required /></label>
          <label>Shock tassi (punti base)<input name="shock" type="number" min="0" max="10000" value="100" /></label>
        </div>
        <div class="bond-editor">${bondEditor()}</div>
        <button type="button" class="ghost" data-act="bond-add">＋ Aggiungi titolo</button>
        <button type="submit">Analizza la scala</button>
      </form>
    </section>
    ${bondResult ? bondResultView(bondResult) : ""}`;
}

function bondResultView(result: api.BondLadderResult): string {
  const maxRung = Math.max(1, ...result.rungs.map((rung) => rung.nominal_minor));
  return `
    <section class="card">
      <div class="title-row"><h2>Esito scala</h2><span class="badge">${result.rows.length} titoli</span></div>
      <div class="grid2">
        <div class="metric"><span>Nominale</span><strong>${fmt(result.nominal_total_minor)}</strong></div>
        <div class="metric"><span>Valore di mercato</span><strong>${fmt(result.market_total_minor)}</strong></div>
        <div class="metric"><span>Cedole annue</span><strong>${fmt(result.forward_coupon_minor)}</strong></div>
        <div class="metric"><span>Duration modificata</span><strong>${result.weighted_modified_duration.toFixed(2)}</strong></div>
        <div class="metric"><span>DV01 (1 pb)</span><strong>${fmt(result.dv01_minor)}</strong></div>
        <div class="metric"><span>Dopo shock ${result.shock_bp} pb</span><strong>${fmt(result.rows.reduce((sum, row) => sum + row.market_value_after_shock_minor, 0))}</strong></div>
      </div>
      <h3>Scalini per anno</h3>
      ${result.rungs
        .map(
          (rung) => `<div class="rung">
            <span>${rung.year}</span>
            <div class="bar"><i style="width:${Math.round((rung.nominal_minor / maxRung) * 100)}%"></i></div>
            <span class="meta">${fmt(rung.nominal_minor)}</span>
          </div>`,
        )
        .join("")}
      ${result.missing_years.length ? `<p class="hint">Anni senza scadenza: ${result.missing_years.join(", ")}.</p>` : ""}
      ${result.warnings.map((warning) => `<p class="notice err">${esc(warning)}</p>`).join("")}
    </section>
    <section class="card">
      <h2>Titoli</h2>
      <div class="table-wrap">
        <table class="data">
          <thead><tr><th>Titolo</th><th>Scadenza</th><th>Nominale</th><th>Mercato</th><th>P&amp;L</th><th>Durata</th></tr></thead>
          <tbody>
            ${result.rows
              .map(
                (row) => `<tr>
                  <td>${esc(row.name)}</td>
                  <td>${esc(dateNumeric(row.maturity))}</td>
                  <td>${fmt(row.nominal_minor)}</td>
                  <td>${fmt(row.market_value_minor)}</td>
                  <td class="${row.pnl_minor < 0 ? "neg" : "pos"}">${row.pnl_minor < 0 ? "−" : "+"}${fmt(row.pnl_minor)}</td>
                  <td>${row.modified_duration.toFixed(2)}</td>
                </tr>`,
              )
              .join("")}
          </tbody>
        </table>
      </div>
      <p class="hint">${esc(result.disclaimer)}</p>
    </section>`;
}

function mortgagePanel(): string {
  return `
    <section class="card">
      <h2>Mutuo</h2>
      <p class="muted">Rata costante alla francese, interessi totali e piano di ammortamento.</p>
      <form data-form="mortgage">
        <label>Capitale finanziato<input name="principal" inputmode="decimal" value="150.000,00" required /></label>
        <div class="row stack">
          <label>Tasso annuo %<input name="rate" inputmode="decimal" value="3,5" required /></label>
          <label>Durata anni<input name="years" type="number" min="1" max="50" value="20" required /></label>
        </div>
        <label>Prima rata<input name="start" type="date" value="${todayIso()}" required /></label>
        <button type="submit">Calcola</button>
      </form>
    </section>
    ${mortgageResult ? mortgageResultView(mortgageResult) : ""}`;
}

function mortgageResultView(result: api.MortgageResult): string {
  const shown = result.rows.slice(0, 12);
  const last = result.rows[result.rows.length - 1];
  return `
    <section class="card">
      <div class="title-row"><h2>Rata e interessi</h2><span class="badge">${result.months} mesi</span></div>
      <div class="metric-hero"><strong>${fmt(result.payment_minor)}</strong><span>rata mensile</span></div>
      <div class="grid2">
        <div class="metric"><span>Interessi totali</span><strong class="neg">${fmt(result.total_interest_minor)}</strong></div>
        <div class="metric"><span>Totale pagato</span><strong>${fmt(result.total_paid_minor)}</strong></div>
      </div>
      <h3>Prime 12 rate</h3>
      <div class="table-wrap">
        <table class="data">
          <thead><tr><th>#</th><th>Data</th><th>Rata</th><th>Interessi</th><th>Residuo</th></tr></thead>
          <tbody>
            ${shown
              .map(
                (row) => `<tr><td>${row.index}</td><td>${esc(row.due_on)}</td><td>${fmt(row.payment_minor)}</td><td>${fmt(row.interest_minor)}</td><td>${fmt(row.balance_minor)}</td></tr>`,
              )
              .join("")}
            ${result.rows.length > 12 && last ? `<tr><td>${last.index}</td><td>${esc(last.due_on)}</td><td>${fmt(last.payment_minor)}</td><td>${fmt(last.interest_minor)}</td><td>${fmt(last.balance_minor)}</td></tr>` : ""}
          </tbody>
        </table>
      </div>
    </section>`;
}

/* ---------- crescita ---------- */

function growthPanel(): string {
  const capital = Math.max(0, totalBalance());
  return `
    <section class="card">
      <h2>${analysisTitle("growth")}</h2>
      <p class="muted">Interesse composto con versamenti a fine mese e inflazione. È uno scenario aritmetico, senza tasse e volatilità.</p>
      <form data-form="growth">
        <div class="row stack">
          <label>Capitale iniziale<input name="initial" inputmode="decimal" value="${inputMoney(capital)}" required /></label>
          <label>Versamento mensile<input name="monthly" inputmode="decimal" value="300,00" /></label>
        </div>
        <div class="row stack">
          <label>Rendimento annuo %<input name="rate" inputmode="decimal" value="6" /></label>
          <label>Inflazione %<input name="inflation" inputmode="decimal" value="2" /></label>
          <label>Anni<input name="years" type="number" min="1" max="60" value="20" /></label>
        </div>
        <button type="submit">Calcola</button>
      </form>
    </section>
    ${growthResult ? growthResultView(growthResult) : ""}`;
}

function growthResultView(result: api.GrowthResult): string {
  return `
    <section class="card">
      <h2>Esito crescita</h2>
      <div class="grid2">
        <div class="metric"><span>Finale nominale</span><strong>${fmt(result.final_minor)}</strong></div>
        <div class="metric"><span>Finale in euro di oggi</span><strong>${fmt(result.final_real_minor)}</strong></div>
        <div class="metric"><span>Versato in tutto</span><strong>${fmt(result.deposited_minor)}</strong></div>
        <div class="metric"><span>Interessi</span><strong class="pos">${fmt(result.interest_minor)}</strong></div>
        <div class="metric"><span>Tasso annuo effettivo</span><strong>${percentText(result.effective_annual_pct / 100, 2)}</strong></div>
        <div class="metric"><span>Tempo di raddoppio</span><strong>${result.doubling_years ? `${result.doubling_years.toFixed(1)} anni` : "—"}</strong></div>
      </div>
      <details class="assumptions">
        <summary>Anno per anno</summary>
        <div class="table-wrap"><table class="data">
          <thead><tr><th>Anno</th><th>Versato</th><th>Saldo</th><th>Reale</th><th>Interessi</th></tr></thead>
          <tbody>${result.rows
            .map(
              (row) => `<tr><td>${row.year}</td><td>${fmt(row.deposited_minor)}</td><td>${fmt(row.balance_minor)}</td><td>${fmt(row.real_balance_minor)}</td><td>${fmt(row.interest_minor)}</td></tr>`,
            )
            .join("")}</tbody>
        </table></div>
      </details>
      <p class="hint">${esc(result.rule)}</p>
    </section>`;
}

/* ---------- previdenza ---------- */

function pensionRow(row: PensionDraftRow, index: number): string {
  return `
    <div class="bond-row" data-pension-row>
      <div class="row stack">
        <label>Nome<input data-pension="label" value="${esc(row.label)}" maxlength="60" required /></label>
        <label>Tipo<select data-pension="kind">
          <option value="tfr" ${row.kind === "tfr" ? "selected" : ""}>TFR</option>
          <option value="pension" ${row.kind === "pension" ? "selected" : ""}>Fondo pensione</option>
        </select></label>
      </div>
      <div class="row stack">
        <label>Data<input data-pension="valued_on" type="date" value="${esc(row.valued_on)}" required /></label>
        <label>Valore €<input data-pension="value" inputmode="decimal" value="${esc(row.value)}" required /></label>
      </div>
      ${pensionDraft.length > 1 ? `<button type="button" class="link danger-text" data-act="pension-remove" data-index="${index}">Rimuovi</button>` : ""}
    </div>`;
}

function pensionPanel(): string {
  if (pensionDraft.length === 0) {
    pensionDraft = [
      { kind: "tfr", label: "TFR", valued_on: `${new Date().getFullYear() - 1}-12-31`, value: "1.000,00" },
      { kind: "tfr", label: "TFR", valued_on: `${new Date().getFullYear()}-12-31`, value: "1.200,00" },
    ];
  }
  return `
    <section class="card">
      <h2>${analysisTitle("pension")}</h2>
      <p class="muted">Il motore non stima nulla: unisce le valutazioni registrate e mostra la crescita fra la prima e l'ultima. La pensione pubblica è il valore che inserisci tu.</p>
      <form data-form="pension">
        <label>Data di riferimento<input name="as_of" type="date" value="${todayIso()}" required /></label>
        <div class="row stack">
          <label>Pensione pubblica mensile<input name="public_pension" inputmode="decimal" value="0,00" /></label>
          <label>Età pensione<input name="public_pension_age" type="number" min="0" max="100" value="67" /></label>
        </div>
        <div class="bond-editor">${pensionDraft.map(pensionRow).join("")}</div>
        <button type="button" class="ghost" data-act="pension-add">＋ Aggiungi valutazione</button>
        <button type="submit">Analizza</button>
      </form>
    </section>
    ${pensionResult ? pensionResultView(pensionResult) : ""}`;
}

function pensionHoldingView(item: api.PensionHolding): string {
  return `<div class="metric">
    <span>${esc(item.label)} · ${item.section === "tfr" ? "TFR" : "Fondo pensione"}</span>
    <strong>${fmt(item.current_minor)} <span class="meta">(${item.growth_minor >= 0 ? "+" : "−"}${fmt(item.growth_minor)})</span></strong>
    <span>${item.initial_on} → ${item.current_on}${item.growth_percent !== null ? ` · ${percentText(item.growth_percent)}` : ""}</span>
  </div>`;
}

function pensionResultView(result: api.PensionResult): string {
  return `
    <section class="card">
      <h2>Esito previdenza</h2>
      ${result.empty ? `<p class="empty">Nessuna valutazione di TFR o fondo pensione registrata.</p>` : `
      <div class="grid2">
        <div class="metric"><span>Valore attuale</span><strong>${fmt(result.totals.current_minor)}</strong></div>
        <div class="metric"><span>Crescita</span><strong class="${result.totals.growth_minor < 0 ? "neg" : "pos"}">${fmt(result.totals.growth_minor)}</strong></div>
      </div>
      ${[...result.tfr, ...result.pension_funds].map(pensionHoldingView).join("")}
      ${result.public_pension_monthly_minor ? `<p class="hint">Pensione pubblica stimata: ${fmt(result.public_pension_monthly_minor)} al mese da ${result.public_pension_age} anni.</p>` : `<p class="hint">Pensione pubblica non inserita.</p>`}`}
      ${result.missing.map((note) => `<p class="hint">${esc(note)}</p>`).join("")}
      <p class="hint">${esc(result.rule)}</p>
    </section>`;
}

/* ---------- linea della vita e scenari ---------- */

function eventRow(row: EventDraftRow, index: number): string {
  return `
    <div class="bond-row" data-event-row>
      <label>Nome<input data-event="name" value="${esc(row.name)}" maxlength="60" required /></label>
      <div class="row stack">
        <label>Effetto<select data-event="effect">
          <option value="income" ${row.effect === "income" ? "selected" : ""}>Reddito</option>
          <option value="spending" ${row.effect === "spending" ? "selected" : ""}>Spesa</option>
          <option value="capital" ${row.effect === "capital" ? "selected" : ""}>Capitale</option>
        </select></label>
        <label>Ricorrenza<select data-event="recurrence">
          <option value="once" ${row.recurrence === "once" ? "selected" : ""}>Una tantum</option>
          <option value="recurring" ${row.recurrence === "recurring" ? "selected" : ""}>Ricorrente</option>
        </select></label>
      </div>
      <div class="row stack">
        <label>Importo €<input data-event="amount" inputmode="decimal" value="${esc(row.amount)}" required /></label>
        <label>Inizio<input data-event="starts_on" type="date" value="${esc(row.starts_on)}" required /></label>
      </div>
      ${row.recurrence === "recurring" ? `<label>Fine (vuota = fine piano)<input data-event="ends_on" type="date" value="${esc(row.ends_on)}" /></label>` : ""}
      ${eventDraft.length > 1 ? `<button type="button" class="link danger-text" data-act="event-remove" data-index="${index}">Rimuovi</button>` : ""}
    </div>`;
}

function lifelineBaseFields(base: api.LifeLineInput): string {
  return `
    <div class="row stack">
      <label>Capitale iniziale<input name="initial" inputmode="decimal" value="${inputMoney(base.initial_minor)}" required /></label>
      <label>Reddito annuo<input name="income" inputmode="decimal" value="${inputMoney(base.income_minor)}" required /></label>
    </div>
    <div class="row stack">
      <label>Spesa annua<input name="spending" inputmode="decimal" value="${inputMoney(base.spending_minor)}" required /></label>
      <label>Rendimento netto %<input name="net_return" inputmode="decimal" value="4" /></label>
    </div>
    <div class="row stack">
      <label>Inflazione %<input name="inflation" inputmode="decimal" value="2" /></label>
      <label>Orizzonte anni<input name="horizon" type="number" min="1" max="50" value="20" /></label>
    </div>`;
}

function defaultEvent(): EventDraftRow {
  return {
    name: "Pensionamento",
    effect: "income",
    recurrence: "recurring",
    amount: "-800,00",
    starts_on: `${new Date().getFullYear() + 5}-01-01`,
    ends_on: "",
  };
}

function lifelinePanel(): string {
  if (eventDraft.length === 0) eventDraft = [defaultEvent()];
  const base: api.LifeLineInput = {
    as_of: todayIso(),
    initial_minor: Math.max(0, totalBalance()),
    income_minor: summary.income_minor * 12,
    spending_minor: summary.expense_minor * 12,
    net_return: 0.04,
    inflation: 0.02,
    horizon_years: 20,
    events: [],
  };
  return `
    <section class="card">
      <h2>${analysisTitle("lifeline")}</h2>
      <p class="muted">Proiezione deterministica con rendimento e inflazione costanti. Gli eventi sono quelli che inserisci: nessun valore è inventato.</p>
      <form data-form="lifeline">
        <label>Data di riferimento<input name="as_of" type="date" value="${todayIso()}" required /></label>
        ${lifelineBaseFields(base)}
        <div class="bond-editor">${eventDraft.map(eventRow).join("")}</div>
        <button type="button" class="ghost" data-act="event-add">＋ Aggiungi evento</button>
        <button type="submit">Proietta</button>
      </form>
    </section>
    ${lifelineResult ? lifelineResultView(lifelineResult) : ""}`;
}

function lifelineResultView(result: api.LifeLineResult): string {
  return `
    <section class="card">
      <div class="title-row"><h2>Esito linea della vita</h2>${result.empty ? `<span class="badge">Nessun evento</span>` : ""}</div>
      <div class="grid2">
        <div class="metric"><span>Capitale finale</span><strong>${fmt(result.final_capital_minor)}</strong></div>
        <div class="metric"><span>Senza eventi</span><strong>${fmt(result.baseline_final_minor)}</strong></div>
        <div class="metric"><span>Impatto eventi</span><strong class="${result.impact_minor < 0 ? "neg" : "pos"}">${fmt(result.impact_minor)}</strong></div>
        <div class="metric"><span>Scoperto totale</span><strong class="${result.shortfall_total_minor > 0 ? "neg" : ""}">${fmt(result.shortfall_total_minor)}</strong></div>
      </div>
      ${result.depletion_year ? `<p class="notice err">Il capitale si esaurisce nell'anno ${result.depletion_year}.</p>` : ""}
      <details class="assumptions">
        <summary>Anno per anno</summary>
        <div class="table-wrap"><table class="data">
          <thead><tr><th>Anno</th><th>Inizio</th><th>Entrate</th><th>Uscite</th><th>Fine</th></tr></thead>
          <tbody>${result.years
            .map(
              (year) => `<tr><td>${year.calendar_year}</td><td>${fmt(year.start_minor)}</td><td>${fmt(year.income_minor)}</td><td>${fmt(year.spending_minor)}</td><td>${fmt(year.end_minor)}</td></tr>`,
            )
            .join("")}</tbody>
        </table></div>
      </details>
      <p class="hint">${esc(result.rule)}</p>
    </section>`;
}

function scenarioPanel(): string {
  const base: api.LifeLineInput = {
    as_of: todayIso(),
    initial_minor: Math.max(0, totalBalance()),
    income_minor: summary.income_minor * 12,
    spending_minor: summary.expense_minor * 12,
    net_return: 0.04,
    inflation: 0.02,
    horizon_years: 20,
    events: [],
  };
  return `
    <section class="card">
      <h2>${analysisTitle("scenario")}</h2>
      <p class="muted">Confronto fra il piano e lo stesso piano con uno shock predefinito. Gli shock sono quelli del desktop.</p>
      <form data-form="scenario">
        <label>Modello<select name="preset">
          <option value="0">Perdita del lavoro</option>
          <option value="1">Crollo dei mercati</option>
          <option value="2">Inflazione alta</option>
        </select></label>
        <label>Data di riferimento<input name="as_of" type="date" value="${todayIso()}" required /></label>
        ${lifelineBaseFields(base)}
        <button type="submit">Confronta</button>
      </form>
    </section>
    ${scenarioResult ? scenarioResultView(scenarioResult) : ""}`;
}

function scenarioResultView(result: api.ScenarioResult): string {
  return `
    <section class="card">
      <div class="title-row"><h2>${esc(result.preset_name)}</h2><span class="badge">Scenario</span></div>
      <div class="grid2">
        <div class="metric"><span>Capitale finale</span><strong>${fmt(result.final_capital_minor)}</strong></div>
        <div class="metric"><span>Piano senza shock</span><strong>${fmt(result.plan_final_minor)}</strong></div>
        <div class="metric"><span>Impatto</span><strong class="${result.impact_minor < 0 ? "neg" : "pos"}">${fmt(result.impact_minor)}</strong></div>
        <div class="metric"><span>Scoperto totale</span><strong>${fmt(result.shortfall_total_minor)}</strong></div>
      </div>
      ${result.depletion_year ? `<p class="notice err">Capitale esaurito nell'anno ${result.depletion_year}.</p>` : ""}
      ${result.decomposition.map((item) => `<div class="rung"><span>${esc(item.label)}</span><div class="bar"><i style="width:100%"></i></div><span class="meta">${fmt(item.impact_minor)}</span></div>`).join("")}
      <p class="hint">${esc(result.rule)}</p>
    </section>`;
}

/* ---------- decumulo ---------- */

function decumulationPanel(): string {
  const capital = Math.max(0, totalBalance());
  const expenses = Math.max(1200000, summary.expense_minor * 12);
  return `
    <section class="card">
      <h2>${analysisTitle("decumulation")}</h2>
      <p class="muted">Quanto puoi prelevare ogni anno e per quanti anni. Le soglie di guardia tagliano o aumentano la spesa.</p>
      <form data-form="decumulation">
        <div class="row stack">
          <label>Liquidità<input name="liquid" inputmode="decimal" value="0,00" /></label>
          <label>Investimenti<input name="invested" inputmode="decimal" value="${inputMoney(capital)}" /></label>
        </div>
        <div class="row stack">
          <label>Previdenza<input name="pension_capital" inputmode="decimal" value="0,00" /></label>
          <label>Spesa annua<input name="expenses" inputmode="decimal" value="${inputMoney(expenses)}" required /></label>
        </div>
        <div class="row stack">
          <label>Pensione mensile<input name="pension" inputmode="decimal" value="0,00" /></label>
          <label>Pensione dall'anno<input name="pension_start" type="number" min="1" max="100" value="10" /></label>
        </div>
        <div class="row stack">
          <label>Rendimento netto %<input name="return" inputmode="decimal" value="4" /></label>
          <label>Inflazione %<input name="inflation" inputmode="decimal" value="2" /></label>
          <label>Anni<input name="horizon" type="number" min="1" max="100" value="30" /></label>
        </div>
        <div class="row stack">
          <label>Soglia alta %<input name="guard_high" inputmode="decimal" value="6" /></label>
          <label>Soglia bassa %<input name="guard_low" inputmode="decimal" value="3" /></label>
          <label>Taglio %<input name="cut" inputmode="decimal" value="10" /></label>
        </div>
        <div class="row stack">
          <label>Aumento %<input name="boost" inputmode="decimal" value="10" /></label>
          <label>Tasso rendita %<input name="annuity" inputmode="decimal" value="" placeholder="opzionale" /></label>
          <label>Età oggi<input name="age" type="number" min="0" max="100" value="" placeholder="opzionale" /></label>
        </div>
        <button type="submit">Pianifica</button>
      </form>
    </section>
    ${decumulationResult ? decumulationResultView(decumulationResult) : ""}`;
}

function decumulationResultView(result: api.DecumulationResult): string {
  return `
    <section class="card">
      <h2>Esito decumulo</h2>
      <div class="grid2">
        <div class="metric"><span>Capitale finale</span><strong>${fmt(result.final_capital_minor)}</strong></div>
        <div class="metric"><span>Prelievo medio</span><strong>${fmt(result.average_withdrawal_minor)}</strong></div>
        <div class="metric"><span>Spesa media effettiva</span><strong>${fmt(result.average_effective_spending_minor)}</strong></div>
        <div class="metric"><span>Soglie scattate</span><strong>${result.guard_high_years} alte · ${result.guard_low_years} basse</strong></div>
      </div>
      ${result.annuity_annual_minor ? `<p class="hint">Rendita annua al tasso inserito: ${fmt(result.annuity_annual_minor)}.</p>` : ""}
      <details class="assumptions">
        <summary>Anno per anno</summary>
        <div class="table-wrap"><table class="data">
          <thead><tr><th>Anno</th><th>Età</th><th>Prelievo</th><th>Spesa</th><th>Fine</th></tr></thead>
          <tbody>${result.years
            .map(
              (year) => `<tr><td>${year.year}</td><td>${year.age ?? "—"}</td><td>${fmt(year.withdrawal_minor)}</td><td>${fmt(year.effective_spending_minor)}</td><td>${fmt(year.end_minor)}</td></tr>`,
            )
            .join("")}</tbody>
        </table></div>
      </details>
      <p class="hint">${esc(result.rule)}</p>
    </section>`;
}

/* ---------- lotti e tasse ---------- */

function lotRow(row: LotDraftRow, index: number): string {
  return `
    <div class="bond-row" data-lot-row>
      <label>Nome<input data-lot="id" value="${esc(row.id)}" maxlength="40" required /></label>
      <div class="row stack">
        <label>Acquisto<input data-lot="acquired_on" type="date" value="${esc(row.acquired_on)}" required /></label>
        <label>Quantità<input data-lot="qty" inputmode="decimal" value="${esc(row.qty)}" required /></label>
        <label>Costo unitario €<input data-lot="unit_cost" inputmode="decimal" value="${esc(row.unit_cost)}" required /></label>
      </div>
      ${lotDraft.length > 1 ? `<button type="button" class="link danger-text" data-act="lot-remove" data-index="${index}">Rimuovi</button>` : ""}
    </div>`;
}

function lotsPanel(): string {
  if (lotDraft.length === 0) {
    lotDraft = [
      { id: "Lotto A", acquired_on: "2024-01-15", qty: "10", unit_cost: "10,00" },
      { id: "Lotto B", acquired_on: "2025-03-10", qty: "10", unit_cost: "20,00" },
    ];
  }
  return `
    <section class="card">
      <h2>${analysisTitle("lots")}</h2>
      <p class="muted">Scegli i lotti e il metodo di scarico: il motore calcola il costo fiscale e la plusvalenza, come il registro del desktop.</p>
      <form data-form="lots">
        <div class="bond-editor">${lotDraft.map(lotRow).join("")}</div>
        <button type="button" class="ghost" data-act="lot-add">＋ Aggiungi lotto</button>
        <div class="row stack">
          <label>Metodo<select name="method">
            <option value="fifo">FIFO</option>
            <option value="lifo">LIFO</option>
            <option value="average">Costo medio</option>
            <option value="specific">Lotto specifico</option>
          </select></label>
          <label>Lotto<input name="specific_lot" value="" placeholder="solo per specifico" /></label>
        </div>
        <div class="row stack">
          <label>Quantità venduta<input name="sale_qty" inputmode="decimal" value="15" required /></label>
          <label>Ricavo netto €<input name="proceeds" inputmode="decimal" value="300,00" required /></label>
        </div>
        <button type="submit">Calcola vendita</button>
      </form>
    </section>
    ${disposalResult ? disposalResultView(disposalResult) : ""}`;
}

function disposalResultView(result: api.DisposalResult): string {
  return `
    <section class="card">
      <div class="title-row"><h2>Esito vendita</h2><span class="badge">${result.method}</span></div>
      <div class="grid2">
        <div class="metric"><span>Costo fiscale</span><strong>${fmt(result.cost_minor)}</strong></div>
        <div class="metric"><span>Ricavo</span><strong>${fmt(result.proceeds_minor)}</strong></div>
        <div class="metric"><span>Plusvalenza</span><strong class="${result.gain_minor < 0 ? "neg" : "pos"}">${fmt(result.gain_minor)}</strong></div>
        <div class="metric"><span>Quantità residua</span><strong>${result.remaining_qty.toLocaleString("it-IT")}</strong></div>
      </div>
      <div class="table-wrap"><table class="data">
        <thead><tr><th>Lotto</th><th>Quantità</th><th>Costo unitario</th></tr></thead>
        <tbody>${result.slices.map((slice) => `<tr><td>${esc(slice.lot_id)}</td><td>${slice.qty.toLocaleString("it-IT")}</td><td>${slice.unit_cost.toLocaleString("it-IT", { minimumFractionDigits: 2 })} €</td></tr>`).join("")}</tbody>
      </table></div>
      <p class="hint">${esc(result.disclaimer)}</p>
    </section>`;
}

function lossRow(row: LossDraftRow, index: number): string {
  return `
    <div class="bond-row" data-loss-row>
      <div class="row stack">
        <label>Anno<input data-loss="year" type="number" min="1990" max="2100" value="${esc(row.year)}" required /></label>
        <label>Minusvalenza €<input data-loss="amount" inputmode="decimal" value="${esc(row.amount)}" required /></label>
      </div>
      ${lossDraft.length > 1 ? `<button type="button" class="link danger-text" data-act="loss-remove" data-index="${index}">Rimuovi</button>` : ""}
    </div>`;
}

function taxesPanel(): string {
  if (lossDraft.length === 0) lossDraft = [{ year: String(new Date().getFullYear() - 1), amount: "400,00" }];
  return `
    <section class="card">
      <h2>${analysisTitle("taxes")}</h2>
      <p class="muted">Imposta sulla plusvalenza con compensazione delle minusvalenze, dalla più vecchia. Aliquota inserita da te: non è una dichiarazione.</p>
      <form data-form="taxes">
        <div class="row stack">
          <label>Valore venduto €<input name="sold" inputmode="decimal" value="6.000,00" required /></label>
          <label>Costo €<input name="cost" inputmode="decimal" value="5.000,00" required /></label>
        </div>
        <div class="row stack">
          <label>Aliquota %<input name="rate" inputmode="decimal" value="26" /></label>
          <label>Anno d'imposta<input name="tax_year" type="number" min="1990" max="2100" value="${new Date().getFullYear()}" /></label>
          <label>Anni di riporto<input name="carry" type="number" min="0" max="10" value="4" /></label>
        </div>
        <div class="bond-editor">${lossDraft.map(lossRow).join("")}</div>
        <button type="button" class="ghost" data-act="loss-add">＋ Aggiungi minusvalenza</button>
        <button type="submit">Calcola imposta</button>
      </form>
    </section>
    ${taxResult ? taxResultView(taxResult) : ""}`;
}

function taxResultView(result: api.TaxResult): string {
  return `
    <section class="card">
      <h2>Esito imposta</h2>
      <div class="grid2">
        <div class="metric"><span>Plusvalenza lorda</span><strong>${fmt(result.gross_gain_minor)}</strong></div>
        <div class="metric"><span>Minusvalenze usate</span><strong>${fmt(result.compensable_loss_minor)}</strong></div>
        <div class="metric"><span>Imponibile</span><strong>${fmt(result.taxable_gain_minor)}</strong></div>
        <div class="metric"><span>Imposta</span><strong class="neg">${fmt(result.tax_minor)}</strong></div>
        <div class="metric"><span>Netto dopo imposta</span><strong>${fmt(result.net_gain_minor)}</strong></div>
        <div class="metric"><span>Aliquota effettiva</span><strong>${percentText(result.effective_rate)}</strong></div>
      </div>
      ${result.remaining_losses.length ? `<h3>Minusvalenze residue</h3>${result.remaining_losses.map((loss) => `<p class="hint">${loss.year}: ${fmt(loss.amount_minor)}</p>`).join("")}` : ""}
      <p class="hint">${esc(result.disclaimer)}</p>
    </section>`;
}

/* ---------- patrimonio, debiti, protezione, mercati ---------- */

function analysisCard(tool: AnalysisTool, intro: string, fields: string, submit: string): string {
  return `
    <section class="card">
      <h2>${analysisTitle(tool)}</h2>
      <p class="muted">${intro}</p>
      <form data-form="${tool}">
        ${fields}
        <button type="submit">${submit}</button>
      </form>
    </section>`;
}

function propertyPanel(): string {
  const capital = Math.max(0, totalBalance());
  return `${analysisCard(
    "property",
    "Valore, rendita, LTV e proiezione. Il motore non stima il valore di mercato: usa i numeri che inserisci.",
    `<div class="row stack">
      <label>Nome<input name="label" value="Casa" required /></label>
      <label>Valore oggi €<input name="current" inputmode="decimal" value="300.000,00" required /></label>
    </div>
    <div class="row stack">
      <label>Prezzo di acquisto €<input name="purchase" inputmode="decimal" value="200.000,00" required /></label>
      <label>Data acquisto<input name="purchase_on" type="date" value="2016-01-01" required /></label>
    </div>
    <div class="row stack">
      <label>Canone annuo €<input name="rent" inputmode="decimal" value="12.000,00" /></label>
      <label>Spese annue €<input name="expenses" inputmode="decimal" value="2.000,00" /></label>
    </div>
    <div class="row stack">
      <label>Mutuo residuo €<input name="mortgage" inputmode="decimal" value="100.000,00" /></label>
      <label>Patrimonio netto €<input name="net_worth" inputmode="decimal" value="${inputMoney(capital)}" /></label>
    </div>
    <div class="row stack">
      <label>Liquidità €<input name="liquid" inputmode="decimal" value="${inputMoney(capital)}" /></label>
      <label>Anni<input name="years" type="number" min="1" max="100" value="10" /></label>
    </div>
    <div class="row stack">
      <label>Rivalutazione %<input name="revaluation" inputmode="decimal" value="2" /></label>
      <label>Inflazione %<input name="inflation" inputmode="decimal" value="2" /></label>
    </div>`,
    "Analizza immobile",
  )}${propertyResult ? propertyResultView(propertyResult) : ""}`;
}

function propertyResultView(result: api.PropertyResult): string {
  return `<section class="card"><h2>Esito immobile</h2>
    <div class="grid2">
      <div class="metric"><span>Valore proiettato</span><strong>${result.projected_minor !== null ? fmt(result.projected_minor) : "—"}</strong></div>
      <div class="metric"><span>In euro di oggi</span><strong>${result.real_projected_minor !== null ? fmt(result.real_projected_minor) : "—"}</strong></div>
      <div class="metric"><span>Patrimonio (valore − mutuo)</span><strong>${result.equity_minor !== null ? fmt(result.equity_minor) : "—"}</strong></div>
      <div class="metric"><span>Reddito netto annuo</span><strong>${result.noi_minor !== null ? fmt(result.noi_minor) : "—"}</strong></div>
      <div class="metric"><span>Rendimento netto</span><strong>${result.net_yield !== null ? percentText(result.net_yield) : "—"}</strong></div>
      <div class="metric"><span>LTV</span><strong>${result.ltv !== null ? percentText(result.ltv) : "—"}</strong></div>
    </div>
    ${result.missing.map((note) => `<p class="hint">${esc(note)}</p>`).join("")}
  </section>`;
}

function vehiclesPanel(): string {
  return `${analysisCard(
    "vehicles",
    "Deprezzamento fra il prezzo di acquisto e l'ultima valutazione registrata.",
    `<label>Nome<input name="label" value="Auto" required /></label>
    <div class="row stack">
      <label>Acquisto<input name="purchase_on" type="date" value="2020-01-01" required /></label>
      <label>Prezzo €<input name="purchase" inputmode="decimal" value="20.000,00" required /></label>
    </div>
    <div class="row stack">
      <label>Valutazione<input name="current_on" type="date" value="${todayIso()}" required /></label>
      <label>Valore €<input name="current" inputmode="decimal" value="12.000,00" required /></label>
    </div>`,
    "Calcola deprezzamento",
  )}${vehicleResult ? `<section class="card"><h2>Esito veicolo</h2>
    <div class="grid2">
      <div class="metric"><span>Acquisto</span><strong>${fmt(vehicleResult.purchase_minor)}</strong></div>
      <div class="metric"><span>Oggi</span><strong>${fmt(vehicleResult.current_minor)}</strong></div>
      <div class="metric"><span>Deprezzamento</span><strong class="neg">${fmt(vehicleResult.depreciation_minor)}</strong></div>
      <div class="metric"><span>Variazione</span><strong>${vehicleResult.depreciation_percent !== null ? percentText(vehicleResult.depreciation_percent) : "—"}</strong></div>
    </div></section>` : ""}`;
}

function lines(value: string): string[] {
  return value.split("\n").map((line) => line.trim()).filter(Boolean);
}

function creditsPanel(): string {
  return `${analysisCard(
    "credits",
    "Un credito per riga: nome; data; importo. Il motore unisce le valutazioni con lo stesso nome.",
    `<label>Data di riferimento<input name="as_of" type="date" value="${todayIso()}" required /></label>
    <label>Crediti<textarea name="rows" rows="4">Amico; 2025-01-01; 1.000,00
Amico; ${todayIso()}; 600,00</textarea></label>`,
    "Analizza crediti",
  )}${creditsResult ? `<section class="card"><h2>Esito crediti</h2>
    <div class="grid2">
      <div class="metric"><span>Valore attuale</span><strong>${fmt(creditsResult.current_minor)}</strong></div>
      <div class="metric"><span>Variazione</span><strong class="${creditsResult.change_minor < 0 ? "neg" : "pos"}">${fmt(creditsResult.change_minor)}</strong></div>
    </div></section>` : ""}`;
}

function portfolioPanel(): string {
  const current = portfolioResult;
  return `${analysisCard(
    "portfolio",
    "Posizioni per riga: nome; valore; peso target %. Il ribilanciamento usa solo i versamenti e lascia vuoti i target se non li indichi.",
    `<label>Posizioni<textarea name="holdings" rows="4">Azioni; 60.000,00; 50
Obbligazioni; 40.000,00; 50</textarea></label>
    <label>Prossimo versamento €<input name="contribution" inputmode="decimal" value="10.000,00" /></label>`,
    "Calcola allocazione",
  )}${current ? `<section class="card"><h2>Esito portafoglio</h2>
    <div class="grid2">
      <div class="metric"><span>Totale</span><strong>${fmt(current.total_minor)}</strong></div>
      <div class="metric"><span>HHI · posizioni effettive</span><strong>${numText(current.hhi, 3)} · ${numText(current.effective_positions, 2)}</strong></div>
    </div>
    <div class="table-wrap"><table class="data"><thead><tr><th>Classe</th><th>Valore</th><th>Peso</th>${current.rebalance.length ? "<th>Versare</th>" : ""}</tr></thead><tbody>
      ${current.rows.map((row, index) => `<tr><td>${esc(row.label)}</td><td>${fmt(row.value_minor)}</td><td>${percentText(row.weight)}</td>${current.rebalance.length ? `<td>${fmt(current.rebalance[index]?.add_minor ?? 0)}</td>` : ""}</tr>`).join("")}
    </tbody></table></div>
  </section>` : ""}`;
}

function returnsPanel(): string {
  return `${analysisCard(
    "returns",
    "Flussi per riga: data; importo (negativo = versamento). Rendimenti mensili in frazione, separati da virgola.",
    `<label>Flussi di cassa<textarea name="flows" rows="3">2024-01-01; -10.000,00
2026-01-01; 12.100,00</textarea></label>
    <label>Rendimenti mensili<input name="monthly" value="0,01; -0,02; 0,03; 0" /></label>
    <div class="row stack">
      <label>Tasso privo di rischio<input name="risk_free" inputmode="decimal" value="0" /></label>
      <label>Inflazione %<input name="inflation" inputmode="decimal" value="2" /></label>
      <label>Rendimento nominale %<input name="nominal" inputmode="decimal" value="5" /></label>
    </div>`,
    "Calcola rendimenti",
  )}${returnsResult ? `<section class="card"><h2>Esito rendimenti</h2>
    <div class="grid2">
      <div class="metric"><span>XIRR</span><strong>${returnsResult.xirr !== null ? percentText(returnsResult.xirr) : "—"}</strong></div>
      <div class="metric"><span>Volatilità annua</span><strong>${percentText(returnsResult.volatility)}</strong></div>
      <div class="metric"><span>Sharpe</span><strong>${returnsResult.sharpe !== null ? numText(returnsResult.sharpe, 2) : "—"}</strong></div>
      <div class="metric"><span>Max drawdown</span><strong class="neg">${percentText(returnsResult.max_drawdown)}</strong></div>
      <div class="metric"><span>Rendimento reale</span><strong>${percentText(returnsResult.real_return)}</strong></div>
    </div></section>` : ""}`;
}

function salaryPanel(): string {
  return `${analysisCard(
    "salary",
    "Netto annuo e mensile da lordo, con contributi, IRPEF e addizionali inserite da te.",
    `<div class="row stack">
      <label>Lordo annuo €<input name="gross" inputmode="decimal" value="30.000,00" required /></label>
      <label>Mensilità<input name="months" type="number" min="1" max="14" value="13" /></label>
    </div>
    <div class="row stack">
      <label>INPS %<input name="inps" inputmode="decimal" value="9,19" /></label>
      <label>Regionale %<input name="regional" inputmode="decimal" value="1,23" /></label>
      <label>Comunale %<input name="municipal" inputmode="decimal" value="0,8" /></label>
    </div>`,
    "Calcola netto",
  )}${salaryResult ? `<section class="card"><h2>Esito stipendio</h2>
    <div class="grid2">
      <div class="metric"><span>Netto annuo</span><strong>${fmt(salaryResult.net_minor)}</strong></div>
      <div class="metric"><span>Netto mensile</span><strong>${fmt(salaryResult.net_monthly_minor)}</strong></div>
      <div class="metric"><span>Contributi</span><strong>${fmt(salaryResult.contributions_minor)}</strong></div>
      <div class="metric"><span>IRPEF netta</span><strong>${fmt(salaryResult.irpef_minor)}</strong></div>
    </div></section>` : ""}`;
}

function rentbuyPanel(): string {
  return `${analysisCard(
    "rentbuy",
    "Confronto fra comprare casa con mutuo e affittare investendo l'anticipo, per gli anni scelti.",
    `<div class="row stack">
      <label>Prezzo €<input name="price" inputmode="decimal" value="250.000,00" required /></label>
      <label>Anticipo €<input name="down" inputmode="decimal" value="50.000,00" /></label>
    </div>
    <div class="row stack">
      <label>Tasso mutuo %<input name="rate" inputmode="decimal" value="3,5" /></label>
      <label>Anni mutuo<input name="years" type="number" min="1" max="50" value="25" /></label>
    </div>
    <div class="row stack">
      <label>Affitto mensile €<input name="rent" inputmode="decimal" value="800,00" /></label>
      <label>Orizzonte anni<input name="horizon" type="number" min="1" max="50" value="20" /></label>
    </div>
    <div class="row stack">
      <label>Costi acquisto %<input name="costs" inputmode="decimal" value="8" /></label>
      <label>Manutenzione %<input name="maintenance" inputmode="decimal" value="1" /></label>
    </div>
    <div class="row stack">
      <label>Crescita casa %<input name="growth" inputmode="decimal" value="2" /></label>
      <label>Crescita affitto %<input name="rent_growth" inputmode="decimal" value="2" /></label>
      <label>Rendimento invest. %<input name="invest" inputmode="decimal" value="5" /></label>
    </div>`,
    "Confronta",
  )}${rentbuyResult ? `<section class="card"><h2>Esito confronto</h2>
    <div class="grid2">
      <div class="metric"><span>Rata</span><strong>${fmt(rentbuyResult.payment_minor)}</strong></div>
      <div class="metric"><span>Vincitore</span><strong>${rentbuyResult.winner === "buy" ? "Comprare" : rentbuyResult.winner === "rent" ? "Affittare" : "Pari"}</strong></div>
      <div class="metric"><span>Capitale con acquisto</span><strong>${fmt(rentbuyResult.buyer_final_minor)}</strong></div>
      <div class="metric"><span>Capitale con affitto</span><strong>${fmt(rentbuyResult.renter_final_minor)}</strong></div>
    </div></section>` : ""}`;
}

function debtPanel(): string {
  return `${analysisCard(
    "debt",
    "Stato del prestito alla data, estinzione parziale e reset del tasso sul residuo.",
    `<div class="row stack">
      <label>Capitale €<input name="principal" inputmode="decimal" value="150.000,00" required /></label>
      <label>Tasso %<input name="rate" inputmode="decimal" value="3,5" required /></label>
      <label>Mesi<input name="months" type="number" min="1" max="600" value="240" /></label>
    </div>
    <div class="row stack">
      <label>Prima rata<input name="start" type="date" value="2026-01-01" required /></label>
      <label>A oggi<input name="as_of" type="date" value="2031-01-01" required /></label>
    </div>
    <div class="row stack">
      <label>Estinzione €<input name="extra" inputmode="decimal" value="10.000,00" /></label>
      <label>Modo<select name="mode"><option value="duration">Durata più corta</option><option value="payment">Rata più bassa</option></select></label>
      <label>Nuovo tasso %<input name="new_rate" inputmode="decimal" value="4,5" /></label>
    </div>`,
    "Calcola debito",
  )}${debtResult ? `<section class="card"><h2>Esito debito</h2>
    <div class="grid2">
      <div class="metric"><span>Rata</span><strong>${fmt(debtResult.payment_minor)}</strong></div>
      <div class="metric"><span>Residuo oggi</span><strong>${fmt(debtResult.outstanding_minor)}</strong></div>
      <div class="metric"><span>Rate pagate / restanti</span><strong>${debtResult.paid} / ${debtResult.remaining}</strong></div>
      <div class="metric"><span>Interessi risparmiati</span><strong class="pos">${fmt(debtResult.early_interest_saved_minor)}</strong></div>
      <div class="metric"><span>Nuova rata col tasso</span><strong>${fmt(debtResult.rate_new_payment_minor)}</strong></div>
      <div class="metric"><span>Differenza interessi</span><strong class="${debtResult.rate_interest_delta_minor > 0 ? "neg" : "pos"}">${fmt(debtResult.rate_interest_delta_minor)}</strong></div>
    </div></section>` : ""}`;
}

function dtiPanel(): string {
  return `${analysisCard(
    "dti",
    "Rapporto fra la somma delle rate e il reddito mensile. Le rate si separano con un punto e virgola.",
    `<div class="row stack">
      <label>Reddito mensile €<input name="income" inputmode="decimal" value="3.000,00" required /></label>
      <label>Soglia %<input name="threshold" inputmode="decimal" value="35" /></label>
    </div>
    <label>Rate mensili €<input name="installments" inputmode="decimal" value="600,00; 300,00" /></label>`,
    "Calcola DTI",
  )}${dtiResult ? `<section class="card"><h2>Esito DTI</h2>
    <div class="grid2">
      <div class="metric"><span>Rapporto</span><strong class="${dtiResult.state === "high" ? "neg" : "pos"}">${numText(dtiResult.ratio_pct, 1)}%</strong></div>
      <div class="metric"><span>Stato</span><strong>${dtiResult.state === "ok" ? "Nella soglia" : dtiResult.state === "watch" ? "Da osservare" : "Oltre la soglia"}</strong></div>
      <div class="metric"><span>Rate</span><strong>${fmt(dtiResult.total_minor)}</strong></div>
      <div class="metric"><span>Margine</span><strong>${fmt(dtiResult.headroom_minor)}</strong></div>
    </div></section>` : ""}`;
}

function payoffPanel(): string {
  return `${analysisCard(
    "payoff",
    "Debiti per riga: nome; saldo; tasso %; rata minima. Confronta palla di neve e valanga con un extra mensile.",
    `<label>Debiti<textarea name="debts" rows="3">Carta; 2.000,00; 18; 80,00
Auto; 8.000,00; 5; 200,00</textarea></label>
    <label>Extra mensile €<input name="extra" inputmode="decimal" value="300,00" /></label>`,
    "Confronta strategie",
  )}${payoffResult ? `<section class="card"><h2>Esito estinzione</h2>
    <div class="grid2">
      <div class="metric"><span>Vincitore</span><strong>${payoffResult.best === "avalanche" ? "Valanga (tassi alti)" : payoffResult.best === "snowball" ? "Palla di neve (saldi piccoli)" : "Pari"}</strong></div>
      <div class="metric"><span>Interessi risparmiati</span><strong class="pos">${fmt(payoffResult.interest_saved_minor)}</strong></div>
      <div class="metric"><span>Mesi risparmiati</span><strong>${payoffResult.months_saved}</strong></div>
      <div class="metric"><span>Debito totale</span><strong>${fmt(payoffResult.total_balance_minor)}</strong></div>
    </div></section>` : ""}`;
}

function coveragePanel(): string {
  return `${analysisCard(
    "coverage",
    "Spesa essenziale annua, debiti e polizze per riga: tipo (life, disability, home, liability); capitale; premio.",
    `<div class="row stack">
      <label>Spesa essenziale annua €<input name="essential" inputmode="decimal" value="20.000,00" required /></label>
      <label>Debiti residui €<input name="debts" inputmode="decimal" value="50.000,00" /></label>
    </div>
    <label>Polizze<textarea name="policies" rows="3">life; 100.000,00; 400,00
home; 150.000,00; 200,00</textarea></label>`,
    "Calcola copertura",
  )}${coverageResult ? `<section class="card"><h2>Esito copertura</h2>
    <div class="table-wrap"><table class="data"><thead><tr><th>Tipo</th><th>Bisogno</th><th>Copertura</th><th>Vuoto</th></tr></thead><tbody>
      ${coverageResult.rows.map((row) => `<tr><td>${esc(row.kind)}</td><td>${fmt(row.need_minor)}</td><td>${fmt(row.coverage_minor)}</td><td class="${row.gap_minor > 0 ? "neg" : "pos"}">${fmt(row.gap_minor)}</td></tr>`).join("")}
    </tbody></table></div>
    <p class="hint">Vuoti: ${coverageResult.gaps} · Premi annui: ${fmt(coverageResult.total_premium_minor)}</p>
  </section>` : ""}`;
}

function mifidPanel(): string {
  return `${analysisCard(
    "mifid",
    "Profilo di rischio da 1 a 7 e strumento inserito. Il risultato dichiara solo l'adeguatezza, non un consiglio.",
    `<div class="row stack">
      <label>Patrimonio netto €<input name="net_worth" inputmode="decimal" value="100.000,00" /></label>
      <label>Reddito annuo €<input name="income" inputmode="decimal" value="40.000,00" /></label>
    </div>
    <div class="row stack">
      <label>Spese annue €<input name="expenses" inputmode="decimal" value="30.000,00" /></label>
      <label>Liquidità €<input name="liquidity" inputmode="decimal" value="10.000,00" /></label>
    </div>
    <div class="row stack">
      <label>Orizzonte anni<input name="horizon" type="number" min="1" max="50" value="10" /></label>
      <label>Tolleranza 1–7<input name="tolerance" type="number" min="1" max="7" value="4" /></label>
      <label>Perdita accettabile €<input name="loss" inputmode="decimal" value="10.000,00" /></label>
    </div>
    <div class="row stack">
      <label>Obiettivo<select name="objective"><option value="preservation">Preservazione</option><option value="income">Reddito</option><option value="growth">Crescita</option><option value="speculation">Speculazione</option></select></label>
      <label>Conoscenza 0–4<input name="knowledge" type="number" min="0" max="4" value="2" /></label>
    </div>
    <div class="row stack">
      <label>Strumento<input name="instrument" value="ETF azionario" /></label>
      <label>Valore €<input name="value" inputmode="decimal" value="20.000,00" /></label>
      <label>Rischio 1–7<input name="risk" type="number" min="1" max="7" value="4" /></label>
    </div>`,
    "Verifica adeguatezza",
  )}${mifidResult ? `<section class="card"><h2>Esito MiFID</h2>
    <div class="grid2">
      <div class="metric"><span>Profilo</span><strong>${mifidResult.client_score} · ${esc(mifidResult.client_category)}</strong></div>
      <div class="metric"><span>Esito</span><strong class="${mifidResult.adequacy === "adequate" ? "pos" : "neg"}">${esc(mifidResult.adequacy_label)}</strong></div>
      <div class="metric"><span>Perdita massima</span><strong>${mifidResult.max_loss_minor !== null ? fmt(mifidResult.max_loss_minor) : "—"}</strong></div>
      <div class="metric"><span>Mesi di liquidità</span><strong>${mifidResult.liquidity_months !== null ? numText(mifidResult.liquidity_months, 1) : "—"}</strong></div>
    </div>
    ${mifidResult.reasons.slice(0, 3).map((reason) => `<p class="hint">${esc(reason)}</p>`).join("")}
  </section>` : ""}`;
}

function backtestPanel(): string {
  return `${analysisCard(
    "backtest",
    "Serie storica S&P 500 e Treasury 10 anni con la quota azionaria scelta.",
    `<label>Quota azioni %<input name="equity" type="number" min="0" max="100" value="60" /></label>`,
    "Esegui backtest",
  )}${backtestResult ? `<section class="card"><h2>Esito backtest</h2>
    <div class="grid2">
      <div class="metric"><span>CAGR portafoglio</span><strong>${percentText(backtestResult.portfolio_cagr)}</strong></div>
      <div class="metric"><span>Max drawdown</span><strong class="neg">${percentText(backtestResult.max_drawdown)} (${backtestResult.max_drawdown_year})</strong></div>
      <div class="metric"><span>S&amp;P 500</span><strong>${percentText(backtestResult.sp500_cagr)}</strong></div>
      <div class="metric"><span>MSCI World</span><strong>${percentText(backtestResult.msci_cagr)}</strong></div>
    </div>
    <p class="hint">${esc(backtestResult.quote)} · ${backtestResult.first_year}–${backtestResult.last_year}</p>
  </section>` : ""}`;
}

function currencyPanel(): string {
  return `${analysisCard(
    "currency",
    "Posizioni per riga: nome; valuta; valore; costo (vuoto se non serve). La conversione usa la tabella dei cambi del motore.",
    `<div class="row stack">
      <label>Anno<input name="year" type="number" min="1990" max="2100" value="${new Date().getFullYear()}" /></label>
    </div>
    <label>Posizioni<textarea name="rows" rows="3">ETF USA; USD; 10.000,00; 8.000,00
Conto; EUR; 5.000,00</textarea></label>`,
    "Converti",
  )}${currencyResult ? `<section class="card"><h2>Esito cambi</h2>
    <div class="grid2">
      <div class="metric"><span>Totale in euro</span><strong>${fmt(currencyResult.total_value_minor)}</strong></div>
      <div class="metric"><span>Quota estera</span><strong>${percentText(currencyResult.foreign_share)}</strong></div>
      <div class="metric"><span>Valore estero</span><strong>${fmt(currencyResult.foreign_value_minor)}</strong></div>
      <div class="metric"><span>Copertura cambi</span><strong>${percentText(currencyResult.covered_share)}</strong></div>
    </div>
    <div class="table-wrap"><table class="data"><thead><tr><th>Posizione</th><th>Valuta</th><th>Euro</th><th>Peso</th></tr></thead><tbody>
      ${currencyResult.rows.map((row) => `<tr><td>${esc(row.name)}</td><td>${esc(row.currency)}</td><td>${row.base_value_minor !== null ? fmt(row.base_value_minor) : "—"}</td><td>${percentText(row.weight)}</td></tr>`).join("")}
    </tbody></table></div>
  </section>` : ""}`;
}

function analyticsScreen(): string {
  if (!analysisTool) return analyticsHub();
  const panel =
    analysisTool === "fire"
      ? firePanel()
      : analysisTool === "montecarlo"
        ? monteCarloPanel()
        : analysisTool === "bonds"
          ? bondsPanel()
          : analysisTool === "mortgage"
            ? mortgagePanel()
            : analysisTool === "growth"
              ? growthPanel()
              : analysisTool === "pension"
                ? pensionPanel()
                : analysisTool === "lifeline"
                  ? lifelinePanel()
                  : analysisTool === "scenario"
                    ? scenarioPanel()
                    : analysisTool === "decumulation"
                      ? decumulationPanel()
                      : analysisTool === "lots"
                        ? lotsPanel()
                        : analysisTool === "taxes"
                          ? taxesPanel()
                          : analysisTool === "property"
                            ? propertyPanel()
                            : analysisTool === "vehicles"
                              ? vehiclesPanel()
                              : analysisTool === "credits"
                                ? creditsPanel()
                                : analysisTool === "portfolio"
                                  ? portfolioPanel()
                                  : analysisTool === "returns"
                                    ? returnsPanel()
                                    : analysisTool === "salary"
                                      ? salaryPanel()
                                      : analysisTool === "rentbuy"
                                        ? rentbuyPanel()
                                        : analysisTool === "dti"
                                          ? dtiPanel()
                                          : analysisTool === "payoff"
                                            ? payoffPanel()
                                            : analysisTool === "coverage"
                                              ? coveragePanel()
                                              : analysisTool === "mifid"
                                                ? mifidPanel()
                                                : analysisTool === "backtest"
                                                  ? backtestPanel()
                                                  : analysisTool === "currency"
                                                    ? currencyPanel()
                                                    : debtPanel();
  return `<button class="link back-link" data-act="analysis-back">‹ Tutte le analisi</button>${panel}`;
}

/* ---------- portafoglio ---------- */

function weightOf(text: string): number {
  const value = Number(text);
  return Number.isFinite(value) ? value : 0;
}

function pct(fraction: number): string {
  return `${(fraction * 100).toLocaleString("it-IT", { maximumFractionDigits: 1 })}%`;
}

function moneyText(value: api.MoneyDto): string {
  return value.text;
}

function investedValue(): number {
  return portfolio?.total_value.minor ?? 0;
}

function liquidityValue(): number {
  return accounts
    .filter((account) => account.kind !== "liability")
    .reduce((sum, account) => sum + account.balance_minor, 0);
}

function netWorthValue(): number {
  return totalBalance() + investedValue();
}

async function loadPortfolio(): Promise<void> {
  const [list, register] = await Promise.all([
    api.investmentsAccounts(),
    api.investmentsOverview(investedOn),
  ]);
  // I widget leggono lo snapshot: ogni ingresso nel portafoglio lo riscrive.
  void api.widgetSnapshot(investedOn).catch(() => undefined);
  investAccounts = list;
  portfolio = register;
  if (targetDraft.length === 0 && register.lines.length > 0) {
    const byKind = new Map<string, number>();
    for (const line of register.lines) {
      byKind.set(line.kind_label, (byKind.get(line.kind_label) ?? 0) + weightOf(line.weight));
    }
    targetDraft = [...byKind.entries()].map(([label, weight]) => ({
      label,
      weight: weight.toFixed(2).replace(".", ","),
    }));
  }
}

function portfolioPositionRow(line: api.PortfolioLineDto): string {
  const gain = line.unrealized_gain.minor;
  return `<article class="holding">
    <div class="holding-head">
      <strong>${esc(line.name)}</strong>
      <span class="holding-value">${moneyText(line.market_value)}</span>
    </div>
    <div class="holding-meta">
      <span>${esc(line.kind_label)} · ${line.quantity} × ${line.price} ${esc(line.currency)}</span>
      <span class="${gain < 0 ? "neg" : "pos"}">${gain < 0 ? "−" : "+"}${moneyText(
        line.unrealized_gain,
      )}</span>
    </div>
    <div class="bar"><i style="width:${Math.round(weightOf(line.weight) * 100)}%"></i></div>
  </article>`;
}

function portfolioScreen(): string {
  const lines = portfolio?.lines ?? [];
  const empty = portfolio?.empty ?? (lines.length === 0 ? "Nessuno strumento in archivio." : null);
  const positions = empty
    ? `<div class="empty-state">
         <p class="muted">${esc(empty)}</p>
         <p class="hint">Aggiungi uno strumento, poi registra l'acquisto: valore, lotti e analisi si calcolano da soli.</p>
         <div class="row">
           <button data-act="nav" data-screen="invest-new">Nuovo strumento</button>
           <button class="ghost" data-act="nav" data-screen="invest-op">Registra operazione</button>
         </div>
       </div>`
    : `<div class="positions">${lines.map(portfolioPositionRow).join("")}</div>`;
  const tiles: { view: InvestView; screen?: Screen; label: string; note: string }[] = [
    { view: "ops", label: "Operazioni", note: "Acquisti, vendite, cedole" },
    { view: "allocation", label: "Allocazione", note: "Classi, aree, emittenti" },
    { view: "rebalance", label: "Ribilanciamento", note: "Scostamenti e versamento" },
    { view: "performance", label: "Performance", note: "TWR, MWR, costi" },
    { view: "realized", label: "Plusvalenze", note: "Realizzate nell'anno" },
    { view: "tax", label: "Report fiscale", note: "Imposte e bolli" },
    { view: "sell", label: "Se vendo oggi", note: "Netto dopo le tasse" },
    { view: "lots", label: "Lotti", note: "Costo fiscale e scarichi" },
  ];
  return `
    <section class="hero portfolio-hero">
      <span class="hero-label">Patrimonio</span>
      <strong class="hero-value ${netWorthValue() < 0 ? "neg" : ""}">${signedFmt(netWorthValue())}</strong>
      <div class="hero-split">
        <div><span>Liquidità</span><strong>${fmt(liquidityValue())}</strong></div>
        <div><span>Investimenti</span><strong>${fmt(investedValue())}</strong></div>
        <div><span>Guadagno latente</span><strong class="${(portfolio?.unrealized_gain.minor ?? 0) < 0 ? "neg" : "pos"}">${
          portfolio ? `${portfolio.unrealized_gain.minor < 0 ? "−" : "+"}${moneyText(portfolio.unrealized_gain)}` : "—"
        }</strong></div>
      </div>
      <button class="link hero-link" data-act="nav" data-screen="home">Panoramica del mese ›</button>
    </section>

    <section class="card">
      <div class="title-row"><h2>Posizioni</h2><span class="meta">${dateNumeric(investedOn)}</span></div>
      ${positions}
      ${
        empty
          ? ""
          : `<div class="row">
               <button class="ghost" data-act="nav" data-screen="invest-op">＋ Operazione</button>
               <button class="ghost" data-act="nav" data-screen="invest-new">＋ Strumento</button>
             </div>`
      }
    </section>

    <section class="grid-tiles">
      ${tiles
        .map(
          (tile) => `<button class="tile" data-act="invest-open" data-view="${tile.view}">
            <strong>${tile.label}</strong>
            <span>${tile.note}</span>
          </button>`,
        )
        .join("")}
    </section>

    <section class="card">
      <h2>Aggiorna prezzi</h2>
      <p class="muted">Il valore delle posizioni usa l'ultimo prezzo registrato. Inseriscilo a mano dopo una quotazione.</p>
      ${
        (portfolio?.lines.length ?? 0) === 0
          ? `<p class="hint">Prima aggiungi uno strumento.</p>`
          : `<form data-form="invest-price">
               <label>Strumento
                 <select name="security">
                   ${(portfolio?.lines ?? [])
                     .map((line) => `<option value="${esc(line.security_id)}">${esc(line.name)}</option>`)
                     .join("")}
                 </select>
               </label>
               <div class="row stack">
                 <label>Data<input type="date" name="on" value="${todayIso()}" required /></label>
                 <label>Prezzo<input name="value" inputmode="decimal" placeholder="0,00" required /></label>
               </div>
               <button type="submit">Salva prezzo</button>
             </form>`
      }
    </section>`;
}

/* ---------- investimenti: schermate ---------- */

function investHead(title: string, note: string): string {
  return `<button class="link back-link" data-act="nav" data-screen="portfolio">‹ Portafoglio</button>
    <section class="card">
      <h1>${esc(title)}</h1>
      <p class="muted">${esc(note)}</p>
    </section>`;
}

function opsPanel(): string {
  if (!investOps) return `<p class="loading">Calcolo del registro…</p>`;
  const rows = investOps.rows
    .map(
      (row) => `<button class="tx" data-act="noop">
        <span class="tx-icon ${row.kind === "sell" ? "expense" : row.kind === "buy" ? "income" : "transfer"}">${
          row.kind === "sell" ? "↑" : row.kind === "buy" ? "↓" : "•"
        }</span>
        <span class="tx-main">
          <strong>${esc(row.security_name)}</strong>
          <span class="meta">${esc(row.kind_label)} · ${esc(dateNumeric(row.on))}${row.quantity ? ` · ${row.quantity} × ${row.unit_price ?? "—"}` : ""}</span>
        </span>
        <span class="tx-amount">${moneyText(row.amount)}</span>
      </button>`,
    )
    .join("");
  return `<section class="card">
      <div class="title-row"><h2>Registro</h2><span class="meta">${dateNumeric(investOps.from)} → ${dateNumeric(investOps.to)}</span></div>
      <div class="grid2">
        <div class="metric"><span>Acquisti</span><strong>${moneyText(investOps.purchase_total)}</strong></div>
        <div class="metric"><span>Vendite</span><strong>${moneyText(investOps.sale_total)}</strong></div>
        <div class="metric"><span>Proventi</span><strong>${moneyText(investOps.income_total)}</strong></div>
        <div class="metric"><span>Commissioni</span><strong>${moneyText(investOps.fees_total)}</strong></div>
      </div>
      ${investOps.empty ? `<p class="empty">${esc(investOps.empty)}</p>` : `<div class="tx-list">${rows}</div>`}
      <button data-act="nav" data-screen="invest-op">＋ Nuova operazione</button>
    </section>`;
}

function allocationPanel(): string {
  if (!investAllocation) return `<p class="loading">Calcolo dell'allocazione…</p>`;
  const report = investAllocation;
  const blocks = report.dimensions
    .filter((dimension) => dimension.slices.length > 0)
    .map(
      (dimension) => `<h3>${esc(dimension.label)}</h3>
        ${dimension.slices
          .map(
            (slice) => `<div class="budget">
              <div class="budget-head"><span>${esc(slice.label)}</span><span class="meta">${moneyText(
                slice.value,
              )} · ${pct(weightOf(slice.weight))}</span></div>
              <div class="bar"><i style="width:${Math.round(weightOf(slice.weight) * 100)}%"></i></div>
            </div>`,
          )
          .join("")}`,
    )
    .join("");
  return `<section class="card">
      <div class="title-row"><h2>Composizione</h2><span class="meta">${moneyText(report.total_value)}</span></div>
      ${report.empty ? `<p class="empty">Nessuno strumento: la composizione compare dopo il primo acquisto.</p>` : blocks}
      <div class="grid2">
        <div class="metric"><span>Posizioni</span><strong>${report.concentration.positions}</strong></div>
        <div class="metric"><span>Posizioni effettive</span><strong>${report.concentration.effective_positions}</strong></div>
      </div>
      <p class="hint">${esc(report.issuer_note)}</p>
    </section>`;
}

function rebalancePanel(): string {
  const report = investRebalance;
  const classes = report?.available_classes ?? [];
  // Pesi iniziali: quelli salvati, altrimenti quelli attuali (nessun cambio).
  if (
    classes.length > 0 &&
    !classes.every((label) => targetDraft.some((row) => row.label === label))
  ) {
    targetDraft = classes.map((label) => {
      const saved = report?.targets.find((row) => row.label === label)?.weight;
      const current = report?.lines.find((line) => line.label === label)?.current_weight;
      return { label, weight: (saved ?? current ?? "0").replace(".", ",") };
    });
  }
  const rows = report
    ? report.lines
        .map(
          (line) => `<div class="budget">
            <div class="budget-head"><span>${esc(line.label)}</span><span class="meta">${moneyText(
              line.current,
            )} → ${pct(weightOf(line.target_weight))}</span></div>
            <div class="bar"><i class="${line.flagged ? "over" : ""}" style="width:${Math.min(
              100,
              Math.round(weightOf(line.current_weight) * 100),
            )}%"></i></div>
            <p class="hint">Scostamento ${moneyText(line.drift)} · Versamento ${moneyText(
              line.add,
            )} · Compra ${moneyText(line.buy_full)} · Vendi ${moneyText(line.sell_full)}</p>
          </div>`,
        )
        .join("")
    : `<p class="hint">Imposta i pesi target e calcola.</p>`;
  return `<section class="card">
      <form data-form="invest-rebalance">
        <label>Versamento €<input name="contribution" inputmode="decimal" placeholder="0,00" /></label>
        ${
          classes.length === 0
            ? `<p class="hint">Serve almeno uno strumento con una classe di attività.</p>`
            : classes
                .map(
                  (label, index) => `<label>${esc(label)} %
                    <input name="target-${index}" inputmode="decimal" value="${esc(
                      targetDraft.find((row) => row.label === label)?.weight ?? "0",
                    )}" />
                  </label>`,
                )
                .join("")
        }
        <button type="submit">Salva pesi e calcola</button>
      </form>
      ${report?.targets_missing ? `<p class="hint">Nessun target salvato: il calcolo usa pesi a zero.</p>` : ""}
      ${rows}
      <p class="hint">${esc(report?.rule ?? "Scostamenti in punti percentuali dal target scelto da te.")}</p>
    </section>`;
}

function performancePanel(): string {
  const report = investPerformance;
  if (!report) return `<p class="loading">Calcolo della performance…</p>`;
  const attribution = report.attribution;
  const months = report.periods
    .map(
      (period) => `<tr><td>${esc(monthLabel(period.end.slice(0, 7)))}</td><td>${
        period.twr ?? "—"
      }</td><td>${period.benchmark_return ?? "—"}</td></tr>`,
    )
    .join("");
  return `<section class="card">
      <div class="grid2">
        <div class="metric"><span>TWR</span><strong>${report.twr ?? "—"}</strong></div>
        <div class="metric"><span>TWR annualizzato</span><strong>${report.twr_annualized ?? "—"}</strong></div>
        <div class="metric"><span>MWR</span><strong>${report.mwr ?? "—"}</strong></div>
        <div class="metric"><span>Rendimento reale</span><strong>${report.real_return ?? "—"}</strong></div>
        <div class="metric"><span>Valore iniziale</span><strong>${moneyText(attribution.starting_value)}</strong></div>
        <div class="metric"><span>Valore finale</span><strong>${moneyText(attribution.ending_value)}</strong></div>
        <div class="metric"><span>Flussi netti</span><strong>${moneyText(attribution.net_flows)}</strong></div>
        <div class="metric"><span>Effetto prezzo</span><strong>${moneyText(attribution.price_effect)}</strong></div>
        <div class="metric"><span>Proventi</span><strong>${moneyText(attribution.income)}</strong></div>
        <div class="metric"><span>Costi</span><strong>${moneyText(attribution.costs)}</strong></div>
      </div>
      ${
        months
          ? `<h3>Mesi</h3><div class="table-wrap"><table class="data"><thead><tr><th>Mese</th><th>TWR</th><th>Indice</th></tr></thead><tbody>${months}</tbody></table></div>`
          : ""
      }
      ${report.missing.map((note) => `<p class="hint">${esc(note)}</p>`).join("")}
    </section>`;
}

function realizedPanel(): string {
  const report = investRealized;
  if (!report) return `<p class="loading">Calcolo delle plusvalenze…</p>`;
  const rows = report.realizations
    .map(
      (line) => `<tr><td>${esc(dateNumeric(line.date))}</td><td>${esc(line.name)}</td><td>${esc(
        line.quantity,
      )}</td><td>${moneyText(line.proceeds)}</td><td>${moneyText(line.gain)}</td></tr>`, 
    )
    .join("");
  return `<section class="card">
      <div class="title-row"><h2>Anno ${report.year}</h2><span class="meta">${esc(dateNumeric(report.as_of))}</span></div>
      <div class="grid2">
        <div class="metric"><span>Plusvalenze</span><strong>${moneyText(report.realized_gains)}</strong></div>
        <div class="metric"><span>Minusvalenze</span><strong>${moneyText(report.realized_losses)}</strong></div>
        <div class="metric"><span>Netto realizzato</span><strong>${moneyText(report.net_realized)}</strong></div>
        <div class="metric"><span>Netto latente</span><strong>${moneyText(report.net_latent)}</strong></div>
        <div class="metric"><span>Imponibile</span><strong>${report.taxable_gain ? moneyText(report.taxable_gain) : "—"}</strong></div>
        <div class="metric"><span>Imposta</span><strong>${report.tax_debit ? moneyText(report.tax_debit) : "—"}</strong></div>
      </div>
      ${
        rows
          ? `<div class="table-wrap"><table class="data"><thead><tr><th>Data</th><th>Strumento</th><th>Quantità</th><th>Ricavo</th><th>Guadagno</th></tr></thead><tbody>${rows}</tbody></table></div>`
          : `<p class="empty">Nessuna vendita registrata nell'anno.</p>`
      }
      ${
        report.remaining_losses.length > 0
          ? `<h3>Minusvalenze da riportare</h3>${report.remaining_losses
              .map((loss) => `<p class="hint">${loss.year}: ${moneyText(loss.amount)}${
                loss.expiry_year ? ` · scade ${loss.expiry_year}` : ""
              }</p>`)
              .join("")}`
          : ""
      }
      <p class="hint">${esc(report.rule)}</p>
    </section>`;
}

function taxPanel(): string {
  const report = investTax;
  if (!report) return `<p class="loading">Calcolo del report fiscale…</p>`;
  return `<section class="card">
      <div class="title-row"><h2>Anno ${report.year}</h2><span class="meta">${esc(dateNumeric(report.as_of))}</span></div>
      <div class="grid2">
        <div class="metric"><span>Plusvalenze</span><strong>${moneyText(report.realized_gains)}</strong></div>
        <div class="metric"><span>Minusvalenze</span><strong>${moneyText(report.realized_losses)}</strong></div>
        <div class="metric"><span>Netto</span><strong>${moneyText(report.net_realized)}</strong></div>
        <div class="metric"><span>Proventi</span><strong>${moneyText(report.income)}</strong></div>
        <div class="metric"><span>Attività finanziarie</span><strong>${moneyText(report.financial_assets)}</strong></div>
        <div class="metric"><span>Imposta plusvalenze</span><strong>${report.capital_gains_tax ? moneyText(report.capital_gains_tax) : "—"}</strong></div>
        <div class="metric"><span>Bollo</span><strong>${report.stamp_duty ? moneyText(report.stamp_duty) : "—"}</strong></div>
        <div class="metric"><span>IVAFE</span><strong>${report.ivafe ? moneyText(report.ivafe) : "—"}</strong></div>
        <div class="metric"><span>Totale imposte</span><strong>${report.total_tax ? moneyText(report.total_tax) : "—"}</strong></div>
        <div class="metric"><span>Regole ${report.rule_info.year}</span><strong>${esc(report.rule_info.status)}</strong></div>
      </div>
      ${report.missing.map((note) => `<p class="hint">${esc(note)}</p>`).join("")}
      <p class="hint">${esc(report.rule)}</p>
    </section>`;
}

function sellPanel(): string {
  const report = investSell;
  if (!report) return `<p class="loading">Calcolo del «se vendo oggi»…</p>`;
  const rows = report.lines
    .map(
      (line) => `<tr><td>${esc(line.name)}</td><td>${esc(line.quantity)}</td><td>${moneyText(
        line.market_value,
      )}</td><td>${moneyText(line.gain)}</td></tr>`,
    )
    .join("");
  return `<section class="card">
      <div class="grid2">
        <div class="metric"><span>Valore di mercato</span><strong>${moneyText(report.total_value)}</strong></div>
        <div class="metric"><span>Costo fiscale</span><strong>${moneyText(report.total_cost)}</strong></div>
        <div class="metric"><span>Plusvalenza netta</span><strong>${moneyText(report.net_latent)}</strong></div>
        <div class="metric"><span>Imponibile</span><strong>${report.taxable_gain ? moneyText(report.taxable_gain) : "—"}</strong></div>
        <div class="metric"><span>Imposta</span><strong>${report.tax_due ? moneyText(report.tax_due) : "—"}</strong></div>
        <div class="metric"><span>Netto in tasca</span><strong>${report.net_after_tax ? moneyText(report.net_after_tax) : "—"}</strong></div>
      </div>
      ${
        rows
          ? `<div class="table-wrap"><table class="data"><thead><tr><th>Strumento</th><th>Quantità</th><th>Valore</th><th>Guadagno</th></tr></thead><tbody>${rows}</tbody></table></div>`
          : `<p class="empty">Nessun lotto aperto da vendere.</p>`
      }
      <p class="hint">${esc(report.rule)}</p>
    </section>`;
}

function investLotsPanel(): string {
  const report = investLots;
  if (!report) return `<p class="loading">Calcolo dei lotti…</p>`;
  const rows = report.rows
    .map(
      (row) => `<tr><td>${esc(row.security_name)}</td><td>${esc(dateNumeric(row.acquired_on))}</td><td>${esc(
        row.quantity_open,
      )}</td><td>${moneyText(row.cost)}</td><td>${moneyText(row.unrealized_gain)}</td><td>${esc(
        row.status,
      )}</td></tr>`,
    )
    .join("");
  return `<section class="card">
      <div class="grid2">
        <div class="metric"><span>Lotti aperti</span><strong>${report.open_count}</strong></div>
        <div class="metric"><span>Lotti chiusi</span><strong>${report.closed_count}</strong></div>
        <div class="metric"><span>Costo aperto</span><strong>${moneyText(report.open_cost)}</strong></div>
        <div class="metric"><span>Valore aperto</span><strong>${moneyText(report.open_value)}</strong></div>
        <div class="metric"><span>Guadagno latente</span><strong>${moneyText(report.unrealized_gain)}</strong></div>
        <div class="metric"><span>Guadagno realizzato</span><strong>${moneyText(report.realized_gain)}</strong></div>
      </div>
      ${
        rows
          ? `<div class="table-wrap"><table class="data"><thead><tr><th>Strumento</th><th>Acquisto</th><th>Quantità</th><th>Costo</th><th>Guadagno</th><th>Stato</th></tr></thead><tbody>${rows}</tbody></table></div>`
          : `<p class="empty">Nessun lotto in archivio.</p>`
      }
    </section>`;
}

function investScreen(): string {
  const titles: Record<InvestView, [string, string]> = {
    hub: ["", ""],
    ops: ["Registro operazioni", "Ogni acquisto, vendita, cedola e commissione registrata nell'anno."],
    allocation: ["Allocazione", "Come è distribuito il portafoglio, per classe, area ed emittente."],
    rebalance: ["Ribilanciamento", "Distanza dai pesi scelti da te e come usare un versamento."],
    performance: ["Performance", "Rendimento del periodo al netto di costi e imposte."],
    realized: ["Plusvalenze realizzate", "Vendite dell'anno, minusvalenze pregresse e imposta."],
    tax: ["Report fiscale", "Quadro annuale: redditi, plusvalenze, bolli e IVAFE."],
    sell: ["Se vendo oggi", "Valore di mercato, imposta e netto che resterebbe."],
    lots: ["Lotti", "Costo fiscale di ogni acquisto e stato degli scarichi."],
  };
  const [title, note] = titles[investView];
  const panel =
    investView === "ops"
      ? opsPanel()
      : investView === "allocation"
        ? allocationPanel()
        : investView === "rebalance"
          ? rebalancePanel()
          : investView === "performance"
            ? performancePanel()
            : investView === "realized"
              ? realizedPanel()
              : investView === "tax"
                ? taxPanel()
                : investView === "sell"
                  ? sellPanel()
                  : investLotsPanel();
  return `${investHead(title, note)}${panel}`;
}

async function loadInvestView(view: InvestView): Promise<void> {
  const now = new Date();
  const from = `${now.getFullYear()}-01-01`;
  const yearAgo = new Date(now);
  yearAgo.setFullYear(yearAgo.getFullYear() - 1);
  const yearAgoIso = `${yearAgo.getFullYear()}-${String(yearAgo.getMonth() + 1).padStart(2, "0")}-${String(
    yearAgo.getDate(),
  ).padStart(2, "0")}`;
  if (view === "hub") {
    await loadPortfolio();
    return;
  }
  if (view === "ops") investOps = await api.investmentsOperations(from, todayIso());
  if (view === "allocation") investAllocation = await api.investmentsAllocation(investedOn);
  if (view === "rebalance") investRebalance = await api.investmentsRebalance(investedOn, 0);
  if (view === "performance") investPerformance = await api.investmentsPerformance(yearAgoIso, todayIso());
  if (view === "realized") investRealized = await api.investmentsRealized(investedOn);
  if (view === "tax") investTax = await api.investmentsAnnualTax(investedOn);
  if (view === "sell") investSell = await api.investmentsSellToday(investedOn);
  if (view === "lots") investLots = await api.investmentsLots(investedOn);
}

function investNewScreen(): string {
  return `<button class="link back-link" data-act="nav" data-screen="portfolio">‹ Portafoglio</button>
    <section class="card">
      <h1>Nuovo strumento</h1>
      <p class="muted">Azione, ETF, obbligazione o fondo. Dopo l'anagrafica registra l'acquisto: valori e analisi arrivano dal motore.</p>
      <form data-form="invest-new">
        <label>Nome<input name="name" placeholder="iShares Core S&P 500" maxlength="120" required /></label>
        <div class="row stack">
          <label>Classe
            <select name="kind">
              <option value="etf">ETF</option>
              <option value="stock">Azione</option>
              <option value="bond">Obbligazione</option>
              <option value="fund">Fondo</option>
              <option value="crypto">Cripto</option>
              <option value="other">Altro</option>
            </select>
          </label>
          <label>Valuta<input name="currency" value="EUR" maxlength="3" required /></label>
        </div>
        <div class="row stack">
          <label>Ticker<input name="ticker" placeholder="CSSPX" maxlength="20" /></label>
          <label>ISIN<input name="isin" placeholder="IE00B5BMR087" maxlength="12" /></label>
        </div>
        <label>Classe di attività<input name="asset_class" placeholder="Azioni" maxlength="40" /></label>
        <button type="submit">Crea strumento</button>
      </form>
    </section>`;
}

function investOpScreen(): string {
  const securities = portfolio?.lines ?? [];
  const holdings = investAccounts.filter((account) => account.kind === "security_holding");
  const cash = investAccounts.filter((account) => account.kind === "asset");
  const noSecurity = securities.length === 0;
  const noAccount = holdings.length === 0;
  return `<button class="link back-link" data-act="nav" data-screen="portfolio">‹ Portafoglio</button>
    <section class="card">
      <h1>Nuova operazione</h1>
      ${
        noSecurity
          ? `<p class="muted">Serve prima uno strumento in archivio.</p>
             <button data-act="nav" data-screen="invest-new">Aggiungi strumento</button>`
          : noAccount
          ? `<p class="muted">Serve prima il conto titoli: è il conto che tiene le posizioni.</p>
             <button data-act="security-account">Crea conto titoli</button>`
          : `<form data-form="invest-op">
               <div class="segment wrap">
                 ${[
                   ["buy", "Acquisto"],
                   ["sell", "Vendita"],
                   ["dividend", "Dividendo"],
                   ["coupon", "Cedola"],
                   ["fee", "Commissione"],
                 ]
                   .map(
                     ([value, label]) =>
                       `<button type="button" class="${
                         opDraft.kind === value ? "on" : ""
                       }" data-act="op-kind" data-kind="${value}">${label}</button>`,
                   )
                   .join("")}
               </div>
               <input type="hidden" name="kind" value="${opDraft.kind}" />
               <label>Strumento
                 <select name="security">
                   ${securities
                     .map(
                       (line) =>
                         `<option value="${esc(line.security_id)}" ${
                           line.security_id === opDraft.securityId ? "selected" : ""
                         }>${esc(line.name)}</option>`,
                     )
                     .join("")}
                 </select>
               </label>
               <label>Data<input type="date" name="date" value="${esc(opDraft.date)}" required /></label>
               <label>Conto titoli
                 <select name="account">
                   ${holdings
                     .map((account) => `<option value="${esc(account.id)}">${esc(account.name)}</option>`)
                     .join("")}
                 </select>
               </label>
               <label>Conto di liquidità
                 <select name="cash">
                   ${cash
                     .map((account) => `<option value="${esc(account.id)}">${esc(account.name)}</option>`)
                     .join("")}
                 </select>
               </label>
               <div class="row stack">
                 <label>Quantità<input name="quantity" inputmode="decimal" value="${esc(opDraft.qty)}" /></label>
                 <label>Prezzo unitario<input name="price" inputmode="decimal" placeholder="0,00" /></label>
               </div>
               <div class="row stack">
                 <label>Commissioni €<input name="fees" inputmode="decimal" placeholder="0,00" /></label>
                 <label>Importo € ${opDraft.kind === "dividend" || opDraft.kind === "coupon" ? "(provento)" : "(facoltativo)"}
                   <input name="amount" inputmode="decimal" placeholder="0,00" />
                 </label>
               </div>
               <label>Nota<input name="memo" maxlength="200" placeholder="Acquisto PAC" /></label>
               <button type="submit">Registra operazione</button>
             </form>`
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
    case "portfolio":
      return portfolioScreen();
    case "invest":
      return investScreen();
    case "invest-new":
      return investNewScreen();
    case "invest-op":
      return investOpScreen();
    case "form":
      return formScreen();
    case "register":
      return registerScreen();
    case "analytics":
      return analyticsScreen();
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
    case "transfer":
      return transferScreen();
    case "documents":
      return documentsScreen();
    case "widgets":
      return widgetsScreen();
    case "scriptable":
      return scriptableScreen();
    case "quotes":
      return quotesScreen();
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
      <div id="progress" class="progress" role="status" aria-live="polite"><i></i><b></b><span></span></div>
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
  closeQrScanner();
  scrollMemory.set(screen, window.scrollY);
  screen = next;
  message = null;
  if (next !== "invest") investView = "hub";
  render();
  const y = scrollMemory.get(next) ?? 0;
  requestAnimationFrame(() => window.scrollTo(0, y));
  if (next === "portfolio") {
    void run(async () => {
      await loadPortfolio();
      message = null;
    }, false, "Carico il portafoglio…");
  }
  if (next === "documents") {
    void run(async () => {
      await loadDocuments();
      message = null;
    }, false, "Carico i documenti…");
  }
  if (next === "widgets") {
    void run(async () => {
      await loadWidgets();
      message = null;
    }, false, "Preparo i widget…");
  }
  if (next === "scriptable") {
    void run(async () => {
      scriptableView = await api.scriptableStatus();
      if (scriptableView.enabled) {
        await loadWidgets();
      }
      message = null;
    }, false, "Preparo il collegamento con Scriptable…");
  }
  if (next === "quotes") {
    void run(async () => {
      await loadQuotes();
      message = null;
    });
  }
}

/// Apre una scheda del portafoglio e carica solo i suoi dati.
function openInvest(view: InvestView): void {
  investView = view;
  screen = "invest";
  message = null;
  render();
  window.scrollTo(0, 0);
  const label =
    view === "performance"
      ? "Calcolo performance…"
      : view === "tax"
        ? "Calcolo report fiscale…"
        : view === "sell"
          ? "Calcolo se vendo oggi…"
          : view === "rebalance"
            ? "Calcolo ribilanciamento…"
            : "Calcolo in corso…";
  void run(async () => {
    await loadInvestView(view);
    message = null;
  }, false, label);
}

/// La barra in vetro si riduce mentre si scorre e torna grande quando ci si
/// ferma o si risale: nessun ridisegno, solo una classe CSS.
let navLastScroll = 0;
window.addEventListener(
  "scroll",
  () => {
    const nav = document.querySelector<HTMLElement>(".tabs");
    if (!nav) return;
    const y = window.scrollY;
    if (y > navLastScroll + 6 && y > 90) nav.classList.add("compact");
    else if (y < navLastScroll - 6 || y < 30) nav.classList.remove("compact");
    navLastScroll = y;
  },
  { passive: true },
);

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

  if (act === "biometric-unlock") {
    if (!status?.exists) return;
    void run(async () => {
      const password = await biometric.retrievePassword();
      try {
        await finishUnlock(password);
      } catch {
        await biometric.disable();
        bio = await biometric.status();
        throw new Error(
          `La password salvata per ${biometricLabel()} non apre più l'archivio. Sblocca con la password e riattivalo.`,
        );
      }
    }, true);
    return;
  }

  if (act === "biometric-disable") {
    void run(async () => {
      await biometric.disable();
      bio = await biometric.status();
      succeed("Sblocco rapido disattivato. L'archivio si apre con la password.");
    });
    return;
  }

  if (act === "lock") {
    void run(async () => {
      await api.lockVault();
      status = await api.vaultStatus();
      await refreshBiometric();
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
      transferPending = null;
      transferImportView = null;
      transferExportView = null;
      transferScrollTarget = null;
      documents = [];
      qrLinkText = "";
      qrHost = "";
      qrPort = "";
      qrCode = "";
      qrKey = "";
      syncOfferView = null;
      syncStatusView = null;
      window.clearInterval(syncTimer);
      loading = false;
      message = null;
      window.scrollTo(0, 0);
    }, true);
    return;
  }

  if (act === "recovery-done") {
    recovery = null;
    screen = "portfolio";
    loading = true;
    render();
    void run(async () => {
      await loadMonth();
      await loadPortfolio();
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

  if (act === "transfer-download") {
    downloadTransfer();
    return;
  }

  if (act === "document-download") {
    const id = target.dataset.id ?? "";
    if (!id) return;
    void run(async () => {
      const file = await api.vaultDocumentDownload(id);
      downloadBase64(file.file_name, file.mime, file.data_base64);
      succeed(`File pronto: ${file.file_name}`);
    }, false, "Preparo il documento…");
    return;
  }

  if (act === "qr-scan") {
    openQrScanner();
    return;
  }

  if (act === "transfer-confirm") {
    const pendingImport = transferPending;
    if (!pendingImport) return;
    void run(async () => {
      progressBar("Sostituisco l'archivio sul telefono…", 88);
      await nextPaint();
      try {
        transferImportView = await api.transferConfirm(pendingImport.token);
      } catch (cause) {
        throw new Error(`Importazione non riuscita: ${textOf(cause)}`);
      }
      transferPending = null;
      transferExportView = null;
      documents = [];
      await loadMonth();
      transferScrollTarget = "#transfer-imported";
      succeed(
        `Archivio ripristinato: ${transferImportView.accounts} conti e ${transferImportView.documents} documenti in cassaforte.`,
      );
    }, false, "Importo l'archivio…");
    return;
  }

  if (act === "transfer-cancel") {
    const pendingImport = transferPending;
    if (!pendingImport) return;
    void run(async () => {
      await api.transferCancel(pendingImport.token).catch(() => undefined);
      transferPending = null;
      message = { kind: "ok", text: "Importazione annullata: archivio invariato." };
    }, false, "Annullo l'importazione…");
    return;
  }

  if (act === "sync-check") {
    void run(async () => {
      syncStatusView = await api.syncStatus();
      if (syncStatusView.delivered || syncStatusView.closed) window.clearInterval(syncTimer);
      if (syncStatusView.delivered) succeed("Consegna riuscita.");
    });
    return;
  }

  if (act === "sync-cancel") {
    window.clearInterval(syncTimer);
    void run(async () => {
      await api.syncCancel();
      syncOfferView = null;
      syncStatusView = null;
    });
    return;
  }

  if (act === "invest-open") {
    const view = target.dataset.view as InvestView | undefined;
    if (view) openInvest(view);
    return;
  }

  if (act === "op-kind") {
    const next = target.dataset.kind;
    if (next) {
      opDraft.kind = next as typeof opDraft.kind;
      renderView();
    }
    return;
  }

  if (act === "security-account") {
    void run(async () => {
      const id = await api.investmentsSecurityAccountAdd("Titoli");
      await loadPortfolio();
      const account = investAccounts.find((entry) => entry.id === id);
      opDraft.accountId = id;
      succeed(account ? `Conto "${account.name}" pronto.` : "Conto titoli pronto.");
    }, true);
    return;
  }

  if (act === "analysis-tool") {
    const tool = target.dataset.tool as AnalysisTool | undefined;
    if (tool) {
      analysisTool = tool;
      renderView();
    }
    return;
  }

  if (act === "analysis-back") {
    analysisTool = null;
    renderView();
    return;
  }

  if (act === "pension-add") {
    syncPensionDraft();
    if (pensionDraft.length < 12) {
      pensionDraft.push({ ...pensionDraft[pensionDraft.length - 1], value: "0,00" });
    }
    renderView();
    return;
  }

  if (act === "pension-remove") {
    syncPensionDraft();
    const index = Number(target.dataset.index ?? -1);
    if (index >= 0 && pensionDraft.length > 1) pensionDraft.splice(index, 1);
    renderView();
    return;
  }

  if (act === "event-add") {
    syncEventDraft();
    if (eventDraft.length < 12) eventDraft.push(defaultEvent());
    renderView();
    return;
  }

  if (act === "event-remove") {
    syncEventDraft();
    const index = Number(target.dataset.index ?? -1);
    if (index >= 0 && eventDraft.length > 1) eventDraft.splice(index, 1);
    renderView();
    return;
  }

  if (act === "lot-add") {
    syncLotDraft();
    if (lotDraft.length < 12) {
      lotDraft.push({ id: `Lotto ${lotDraft.length + 1}`, acquired_on: todayIso(), qty: "1", unit_cost: "0,00" });
    }
    renderView();
    return;
  }

  if (act === "lot-remove") {
    syncLotDraft();
    const index = Number(target.dataset.index ?? -1);
    if (index >= 0 && lotDraft.length > 1) lotDraft.splice(index, 1);
    renderView();
    return;
  }

  if (act === "loss-add") {
    syncLossDraft();
    if (lossDraft.length < 12) {
      lossDraft.push({ year: String(new Date().getFullYear() - 1), amount: "0,00" });
    }
    renderView();
    return;
  }

  if (act === "loss-remove") {
    syncLossDraft();
    const index = Number(target.dataset.index ?? -1);
    if (index >= 0 && lossDraft.length > 1) lossDraft.splice(index, 1);
    renderView();
    return;
  }

  if (act === "bond-add") {
    syncBondDraft();
    if (bondDraft.length < 10) bondDraft.push(defaultBondRow());
    renderView();
    return;
  }

  if (act === "bond-remove") {
    syncBondDraft();
    const index = Number(target.dataset.index ?? -1);
    if (index >= 0 && bondDraft.length > 1) bondDraft.splice(index, 1);
    renderView();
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

  if (kind === "biometric-enable") {
    const password = String(data.get("password") ?? "");
    void run(async () => {
      const valid = await api.verifyVaultPassword(password);
      if (!valid) throw new Error("Password errata.");
      await biometric.enable(password);
      bio = await biometric.status();
      succeed(`${biometricLabel()} attivo per sbloccare l'archivio.`);
    });
    return;
  }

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
      await finishUnlock(password);
    }, true);
    return;
  }

  if (kind === "invest-new") {
    const name = String(data.get("name") ?? "").trim();
    const securityKind = String(data.get("kind") ?? "etf");
    const currency = String(data.get("currency") ?? "EUR").trim().toUpperCase();
    const ticker = String(data.get("ticker") ?? "").trim();
    const isin = String(data.get("isin") ?? "").trim();
    const assetClass = String(data.get("asset_class") ?? "").trim();
    void run(async () => {
      await api.investmentsSecurityAdd(name, securityKind, currency, ticker, isin, assetClass);
      await loadPortfolio();
      screen = "invest-op";
      succeed("Strumento creato. Registra ora il primo acquisto.");
    }, true, "Creo lo strumento…");
    return;
  }

  if (kind === "invest-price") {
    const securityId = String(data.get("security") ?? "");
    const on = String(data.get("on") ?? todayIso());
    const value = String(data.get("value") ?? "").trim();
    void run(async () => {
      await api.investmentsPriceAdd(securityId, on, decimalValue(value));
      await loadPortfolio();
      succeed("Prezzo salvato.");
    }, false, "Salvo il prezzo…");
    return;
  }

  if (kind === "invest-rebalance") {
    const contribution = parseAmount(String(data.get("contribution") ?? ""));
    const classes = investRebalance?.available_classes ?? [];
    const targets = classes.map((label, index) => ({
      label,
      weight: decimalValue(String(data.get(`target-${index}`) ?? "0")),
    }));
    targetDraft = targets;
    void run(async () => {
      investRebalance = await api.investmentsTargetsSet(
        investedOn,
        Number.isFinite(contribution) ? Math.round(contribution * 100) : 0,
        targets,
      );
      succeed("Pesi salvati e ribilanciamento calcolato.");
    }, false, "Calcolo ribilanciamento…");
    return;
  }

  if (kind === "invest-op") {
    const operation = String(data.get("kind") ?? "buy") as api.SecurityOperationInput["kind"];
    const securityId = String(data.get("security") ?? "");
    const accountId = String(data.get("account") ?? "");
    const cashId = String(data.get("cash") ?? "");
    const quantity = String(data.get("quantity") ?? "").trim();
    const price = String(data.get("price") ?? "").trim();
    const fees = parseAmount(String(data.get("fees") ?? ""));
    const amount = parseAmount(String(data.get("amount") ?? ""));
    const memo = String(data.get("memo") ?? "").trim();
    const on = String(data.get("date") ?? todayIso());
    if (!cashId) {
      message = { kind: "err", text: "Serve un conto di liquidità." };
      renderView();
      return;
    }
    const input: api.SecurityOperationInput = {
      kind: operation,
      date: on,
      security_id: securityId,
      account_id: operation === "fee" ? cashId : accountId || cashId,
      cash_account_id: operation === "fee" ? null : cashId,
      quantity: quantity ? decimalValue(quantity) : null,
      unit_price: price ? decimalValue(price) : null,
      fees_minor: Number.isFinite(fees) && fees !== 0 ? Math.round(fees * 100) : null,
      amount_minor: Number.isFinite(amount) && amount !== 0 ? Math.round(amount * 100) : null,
      method: operation === "sell" ? "fifo" : null,
      memo,
    };
    setSubmitting(form, "Registro…");
    void run(async () => {
      await api.investmentsOperationAdd(input);
      await loadPortfolio();
      screen = "portfolio";
      investView = "hub";
      scrollTopNext = true;
      succeed("Operazione registrata.");
    }, true, "Registro l'operazione…");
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

  if (kind === "fire") {
    const value = (name: string): number => parseAmount(String(data.get(name) ?? ""));
    const input: api.FireInput = {
      current_age: Math.round(value("age")),
      independence_age: Math.round(value("independence")),
      final_age: Math.round(value("final")),
      initial_minor: Math.round(value("capital") * 100),
      annual_contribution_minor: Math.round(value("contribution") * 100),
      annual_expenses_minor: Math.round(value("expenses") * 100),
      pension_monthly_minor: Math.round(value("pension") * 100),
      pension_age: Math.round(value("pension_age")),
      buffer_years: value("buffer"),
      equity_share: value("equity") / 100,
      cost_basis_share: value("cost_basis") / 100,
      capital_gain_tax: value("cg_tax") / 100,
      annual_wealth_tax: value("wealth_tax") / 100,
      withdrawal_fee: value("fee") / 100,
      pension_tax: value("pension_tax") / 100,
      inflation: value("inflation") / 100,
      expected_equity_return: value("equity_return") / 100,
      equity_volatility: value("equity_vol") / 100,
      expected_bond_return: value("bond_return") / 100,
      bond_volatility: value("bond_vol") / 100,
      withdrawal_rate: value("swr") / 100,
      scenarios: Math.round(value("scenarios")),
      seed: Math.round(value("seed")),
    };
    setSubmitting(form, "Simulazione…");
    void run(async () => {
      fireResult = await api.analyticsFire(input);
      succeed("Simulazione FIRE calcolata.");
    }, false, "Simulazione FIRE in corso…");
    return;
  }

  if (kind === "montecarlo") {
    const value = (name: string): number => parseAmount(String(data.get(name) ?? ""));
    const input: api.MonteCarloInput = {
      initial_minor: Math.round(value("initial") * 100),
      monthly_contribution_minor: Math.round(value("monthly") * 100),
      years: Math.max(1, Math.round(value("years"))),
      expected_return: value("return") / 100,
      volatility: value("vol") / 100,
      inflation: value("inflation") / 100,
      target_minor: Math.round(value("target") * 100),
      scenarios: Math.round(value("scenarios")),
      seed: Math.round(value("seed")),
    };
    setSubmitting(form, "Simulazione…");
    void run(async () => {
      mcResult = await api.analyticsMonteCarlo(input);
      succeed("Monte Carlo calcolato.");
    }, false, "Monte Carlo in corso…");
    return;
  }

  if (kind === "bonds") {
    syncBondDraft();
    const positions: api.BondInput[] = bondDraft.map((row) => ({
      name: row.name.trim() || "Titolo",
      isin: null,
      nominal_minor: Math.round(parseAmount(row.nominal) * 100),
      purchase_price_per_100: parseAmount(row.price),
      coupon_rate: parseAmount(row.coupon) / 100,
      frequency: Number(row.frequency),
      ytm: parseAmount(row.ytm) / 100,
      maturity: row.maturity,
    }));
    const input: api.BondLadderInput = {
      settlement: String(data.get("settlement") ?? todayIso()),
      positions,
      shock_bp: Math.max(0, Math.round(parseAmount(String(data.get("shock") ?? "100")))),
    };
    setSubmitting(form, "Analisi…");
    void run(async () => {
      bondResult = await api.analyticsBondLadder(input);
      succeed("Scala obbligazionaria analizzata.");
    });
    return;
  }

  if (kind === "mortgage") {
    const input: api.MortgageInput = {
      principal_minor: Math.round(parseAmount(String(data.get("principal") ?? "")) * 100),
      annual_rate: parseAmount(String(data.get("rate") ?? "")) / 100,
      months: Math.max(1, Math.round(parseAmount(String(data.get("years") ?? "20")) * 12)),
      start: String(data.get("start") ?? todayIso()),
    };
    setSubmitting(form, "Calcolo…");
    void run(async () => {
      mortgageResult = await api.analyticsMortgage(input);
      succeed("Mutuo calcolato.");
    });
    return;
  }

  if (kind === "growth") {
    const value = (name: string): number => parseAmount(String(data.get(name) ?? ""));
    const input: api.GrowthInput = {
      initial_minor: Math.round(value("initial") * 100),
      monthly_minor: Math.round(value("monthly") * 100),
      annual_rate_pct: value("rate"),
      inflation_pct: value("inflation"),
      years: Math.max(1, Math.round(value("years"))),
    };
    setSubmitting(form, "Calcolo…");
    void run(async () => {
      growthResult = await api.analyticsGrowth(input);
      succeed("Crescita calcolata.");
    });
    return;
  }

  if (kind === "pension") {
    syncPensionDraft();
    const input: api.PensionInput = {
      as_of: String(data.get("as_of") ?? todayIso()),
      public_pension_minor: Math.round(parseAmount(String(data.get("public_pension") ?? "")) * 100),
      public_pension_age: Math.round(parseAmount(String(data.get("public_pension_age") ?? "67"))),
      valuations: pensionDraft.map((row) => ({
        kind: row.kind,
        label: row.label.trim() || "TFR",
        valued_on: row.valued_on,
        value_minor: Math.round(parseAmount(row.value) * 100),
      })),
    };
    setSubmitting(form, "Analisi…");
    void run(async () => {
      pensionResult = await api.analyticsPension(input);
      succeed("Previdenza analizzata.");
    });
    return;
  }

  if (kind === "lifeline" || kind === "scenario") {
    if (kind === "lifeline") syncEventDraft();
    const value = (name: string): number => parseAmount(String(data.get(name) ?? ""));
    const base: api.LifeLineInput = {
      as_of: String(data.get("as_of") ?? todayIso()),
      initial_minor: Math.round(value("initial") * 100),
      income_minor: Math.round(value("income") * 100),
      spending_minor: Math.round(value("spending") * 100),
      net_return: value("net_return") / 100,
      inflation: value("inflation") / 100,
      horizon_years: Math.max(1, Math.round(value("horizon"))),
      events:
        kind === "lifeline"
          ? eventDraft.map((row) => ({
              name: row.name.trim() || "Evento",
              effect: row.effect,
              recurrence: row.recurrence,
              amount_minor: Math.round(parseAmount(row.amount) * 100),
              starts_on: row.starts_on,
              ends_on: row.ends_on.trim() ? row.ends_on : null,
            }))
          : [],
    };
    setSubmitting(form, "Proiezione…");
    if (kind === "lifeline") {
      void run(async () => {
        lifelineResult = await api.analyticsLifeLine(base);
        succeed("Linea della vita calcolata.");
      });
    } else {
      const preset = Math.max(0, Math.round(parseAmount(String(data.get("preset") ?? "0"))));
      void run(async () => {
        scenarioResult = await api.analyticsScenario({ base, preset });
        succeed("Scenario calcolato.");
      });
    }
    return;
  }

  if (kind === "decumulation") {
    const value = (name: string): number => parseAmount(String(data.get(name) ?? ""));
    const pensionMonthly = value("pension");
    const annuity = String(data.get("annuity") ?? "").trim();
    const age = String(data.get("age") ?? "").trim();
    const input: api.DecumulationInput = {
      liquid_minor: Math.round(value("liquid") * 100),
      invested_minor: Math.round(value("invested") * 100),
      pension_minor: Math.round(value("pension_capital") * 100),
      annual_expenses_minor: Math.round(value("expenses") * 100),
      pension_monthly_minor: Math.round(pensionMonthly * 100),
      pension_start_year: pensionMonthly > 0 ? Math.max(1, Math.round(value("pension_start"))) : null,
      net_return: value("return") / 100,
      inflation: value("inflation") / 100,
      horizon_years: Math.max(1, Math.round(value("horizon"))),
      guard_high: value("guard_high") / 100,
      guard_low: value("guard_low") / 100,
      cut: value("cut") / 100,
      boost: value("boost") / 100,
      annuity_rate: annuity === "" ? null : parseAmount(annuity) / 100,
      current_age: age === "" ? null : Math.round(parseAmount(age)),
    };
    setSubmitting(form, "Pianificazione…");
    void run(async () => {
      decumulationResult = await api.analyticsDecumulation(input);
      succeed("Decumulo calcolato.");
    });
    return;
  }

  if (kind === "lots") {
    syncLotDraft();
    const method = String(data.get("method") ?? "fifo");
    const specific = String(data.get("specific_lot") ?? "").trim();
    const input: api.DisposalInput = {
      lots: lotDraft.map((row) => ({
        id: row.id.trim() || "Lotto",
        acquired_on: row.acquired_on,
        qty: parseAmount(row.qty),
        unit_cost: parseAmount(row.unit_cost),
      })),
      method: (method === "lifo" || method === "average" || method === "specific" ? method : "fifo") as api.DisposalInput["method"],
      specific_lot: specific === "" ? null : specific,
      sale_qty: parseAmount(String(data.get("sale_qty") ?? "")),
      proceeds_minor: Math.round(parseAmount(String(data.get("proceeds") ?? "")) * 100),
    };
    setSubmitting(form, "Calcolo…");
    void run(async () => {
      disposalResult = await api.analyticsDisposal(input);
      succeed("Vendita calcolata.");
    });
    return;
  }

  if (kind === "taxes") {
    syncLossDraft();
    const sold = parseAmount(String(data.get("sold") ?? ""));
    const cost = parseAmount(String(data.get("cost") ?? ""));
    const input: api.TaxInput = {
      gain_minor: Math.round((sold - cost) * 100),
      sold_value_minor: Math.round(sold * 100),
      cost_minor: Math.round(cost * 100),
      losses: lossDraft.map((row) => ({
        year: Math.round(parseAmount(row.year)),
        amount_minor: Math.round(parseAmount(row.amount) * 100),
      })),
      tax_year: Math.round(parseAmount(String(data.get("tax_year") ?? String(new Date().getFullYear())))),
      carry_years: Math.max(0, Math.round(parseAmount(String(data.get("carry") ?? "4")))),
      rate: parseAmount(String(data.get("rate") ?? "26")) / 100,
    };
    setSubmitting(form, "Calcolo…");
    void run(async () => {
      taxResult = await api.analyticsTaxes(input);
      succeed("Imposta calcolata.");
    });
    return;
  }

  const moneyField = (name: string): number =>
    Math.round(parseAmount(String(data.get(name) ?? "")) * 100);
  const numField = (name: string): number => parseAmount(String(data.get(name) ?? ""));
  const textField = (name: string): string => String(data.get(name) ?? "").trim();
  const grid = (name: string): string[][] =>
    lines(textField(name)).map((line) => line.split(";").map((cell) => cell.trim()));

  if (kind === "transfer-export") {
    const password = String(data.get("password") ?? "");
    setSubmitting(form, "Cifratura…");
    void run(async () => {
      transferExportView = await api.transferExport(password);
      succeed("File cifrato creato.");
    }, false, "Cifro l'archivio…");
    return;
  }

  if (kind === "transfer-import") {
    const password = String(data.get("password") ?? "");
    const pasted = String(data.get("bundle") ?? "").trim();
    const payload = pasted || transferImportText;
    if (!payload) {
      message = { kind: "err", text: "Scegli un file o incolla il testo Base64." };
      renderView();
      return;
    }
    setSubmitting(form, "Controllo…");
    void run(async () => {
      transferPending = await api.transferPrepare(payload, password);
      transferImportView = null;
      succeed("File verificato: conferma la sostituzione.");
    }, false, "Controllo il file cifrato…");
    return;
  }

  if (kind === "sync-start") {
    const password = String(data.get("password") ?? "");
    if (password.length < 8) {
      showErrorAtTop("Inserisci la password dell'archivio (almeno 8 caratteri).");
      return;
    }
    setSubmitting(form, "Apertura…");
    void run(async () => {
      progressBar("Verifico la password dell'archivio…", 15);
      await nextPaint();
      progressBar("Creo il backup cifrato e apro la porta Wi-Fi…", 45);
      await nextPaint();
      try {
        syncOfferView = await api.syncStart(password);
      } catch (cause) {
        throw new Error(`QR non creato: ${textOf(cause)}`);
      }
      syncStatusView = null;
      window.clearInterval(syncTimer);
      syncTimer = window.setInterval(() => {
        void api
          .syncStatus()
          .then((status) => {
            syncStatusView = status;
            if (status.delivered || status.closed) window.clearInterval(syncTimer);
            renderView();
          })
          .catch(() => window.clearInterval(syncTimer));
      }, 2000);
      transferScrollTarget = "#sync-offer";
      succeed("QR pronto: inquadralo dall'app Cifra sul telefono. In attesa del collegamento…");
    }, false, "Creo il QR di trasferimento…");
    return;
  }

  if (kind === "sync-pull") {
    closeQrScanner();
    const password = String(data.get("password") ?? "");
    const linkText = String(data.get("link") ?? "").trim();
    const parsed = linkText === "" ? null : parsePairingLink(linkText);
    if (linkText !== "" && !parsed) {
      showErrorAtTop("Link QR non valido: incolla il link completo cifra://pair?host=…&port=…&code=…");
      return;
    }
    const host = parsed ? parsed.host : String(data.get("host") ?? "").trim();
    const port = parsed ? parsed.port : Math.round(parseAmount(String(data.get("port") ?? "")));
    const code = parsed ? parsed.code : String(data.get("code") ?? "").trim();
    const keyText = parsed ? parsed.key : String(data.get("key") ?? "").trim();
    qrLinkText = linkText;
    qrHost = host;
    qrPort = String(port);
    qrCode = code;
    qrKey = keyText;
    if (!host) {
      showErrorAtTop("Inquadra il QR del PC oppure inserisci l'indirizzo del PC.");
      return;
    }
    if (!Number.isInteger(port) || port < 1 || port > 65535) {
      showErrorAtTop("Porta di pairing non valida: rileggi il QR del PC.");
      return;
    }
    if (!/^\d{6}$/.test(code)) {
      showErrorAtTop("Il codice di pairing deve avere 6 cifre: rileggi il QR del PC.");
      return;
    }
    if (keyText !== "" && !/^[0-9a-f]{32}$/i.test(keyText)) {
      showErrorAtTop("Chiave di sessione non valida: rileggi il QR del PC.");
      return;
    }
    if (password.length < 8) {
      showErrorAtTop("Inserisci la password dell'archivio del PC (almeno 8 caratteri).");
      return;
    }
    setSubmitting(form, "Download…");
    void run(async () => {
      progressBar(`Connessione al PC ${host}:${port}…`, 10);
      await nextPaint();
      progressBar("Scarico il backup cifrato dal PC…", 35);
      await nextPaint();
      try {
        transferPending = await api.syncPrepare(
          host,
          port,
          code,
          keyText === "" ? null : keyText,
          password,
        );
      } catch (cause) {
        const detail = textOf(cause);
        const passwordIssue = /password|credenzial|decifr|autentic/i.test(detail);
        throw new Error(
          `Trasferimento non riuscito: ${detail}${
            passwordIssue
              ? " Controlla la password dell'archivio del PC. Il QR è già stato usato: premi di nuovo «Mostra il QR» sul PC e rileggilo."
              : " Verifica che PC e telefono siano sulla stessa Wi-Fi e riapri il pairing sul PC."
          }`,
        );
      }
      progressBar("Applico l'archivio ricevuto…", 88);
      await nextPaint();
      const pending = transferPending;
      if (!pending) throw new Error("Trasferimento non riuscito: nessun backup in attesa.");
      try {
        transferImportView = await api.transferConfirm(pending.token);
      } catch (cause) {
        throw new Error(`Importazione non riuscita: ${textOf(cause)}`);
      }
      transferPending = null;
      transferExportView = null;
      documents = [];
      accountFilter = "";
      search = "";
      searchResults = [];
      transferScrollTarget = null;
      progressBar("Aggiorno i dati…", 96);
      await nextPaint();
      status = await api.vaultStatus();
      await loadMonth();
      await loadPortfolio();
      screen = "portfolio";
      message = {
        kind: "ok",
        text: `Archivio ricevuto e aperto: ${transferImportView.accounts} conti e ${transferImportView.documents} documenti. I documenti sono in «Altro › Documenti».`,
      };
      render();
      window.scrollTo(0, 0);
    }, false, "Scarico e applico l'archivio…");
    return;
  }

  if (kind === "property") {
    const input: api.PropertyInput = {
      label: textField("label") || "Immobile",
      current_minor: moneyField("current"),
      purchase_minor: moneyField("purchase"),
      purchase_on: textField("purchase_on"),
      annual_rent_minor: moneyField("rent"),
      annual_expenses_minor: moneyField("expenses"),
      mortgage_minor: moneyField("mortgage"),
      net_worth_minor: moneyField("net_worth"),
      liquid_minor: moneyField("liquid"),
      years: Math.max(1, Math.round(numField("years"))),
      revaluation: numField("revaluation") / 100,
      inflation: numField("inflation") / 100,
    };
    setSubmitting(form, "Analisi…");
    void run(async () => {
      propertyResult = await api.analyticsProperty(input);
      succeed("Immobile analizzato.");
    });
    return;
  }

  if (kind === "vehicles") {
    const input: api.VehicleInput = {
      as_of: todayIso(),
      label: textField("label") || "Veicolo",
      purchase_on: textField("purchase_on"),
      purchase_minor: moneyField("purchase"),
      current_on: textField("current_on"),
      current_minor: moneyField("current"),
    };
    setSubmitting(form, "Calcolo…");
    void run(async () => {
      vehicleResult = await api.analyticsVehicles(input);
      succeed("Veicolo calcolato.");
    });
    return;
  }

  if (kind === "credits") {
    const input: api.CreditsInput = {
      as_of: textField("as_of"),
      rows: grid("rows").map((row) => ({
        label: row[0] ?? "Credito",
        valued_on: row[1] ?? todayIso(),
        value_minor: Math.round(parseAmount(row[2] ?? "") * 100),
      })),
    };
    setSubmitting(form, "Analisi…");
    void run(async () => {
      creditsResult = await api.analyticsCredits(input);
      succeed("Crediti analizzati.");
    });
    return;
  }

  if (kind === "portfolio") {
    const input: api.PortfolioInput = {
      holdings: grid("holdings").map((row) => ({
        label: row[0] ?? "Posizione",
        value_minor: Math.round(parseAmount(row[1] ?? "") * 100),
        target_pct: parseAmount(row[2] ?? "0"),
      })),
      contribution_minor: moneyField("contribution"),
    };
    setSubmitting(form, "Calcolo…");
    void run(async () => {
      portfolioResult = await api.analyticsPortfolio(input);
      succeed("Portafoglio calcolato.");
    });
    return;
  }

  if (kind === "returns") {
    const input: api.ReturnsInput = {
      flows: grid("flows").map((row) => ({
        on: row[0] ?? todayIso(),
        amount_minor: Math.round(parseAmount(row[1] ?? "") * 100),
      })),
      monthly_returns: textField("monthly")
        .split(";")
        .map((value) => parseAmount(value) / 100)
        .filter((value) => Number.isFinite(value)),
      risk_free: numField("risk_free") / 100,
      inflation: numField("inflation") / 100,
      nominal: numField("nominal") / 100,
    };
    setSubmitting(form, "Calcolo…");
    void run(async () => {
      returnsResult = await api.analyticsReturns(input);
      succeed("Rendimenti calcolati.");
    });
    return;
  }

  if (kind === "salary") {
    const input: api.SalaryInput = {
      gross_annual_minor: moneyField("gross"),
      inps_pct: numField("inps"),
      regional_pct: numField("regional"),
      municipal_pct: numField("municipal"),
      months: Math.round(numField("months")),
    };
    setSubmitting(form, "Calcolo…");
    void run(async () => {
      salaryResult = await api.analyticsSalary(input);
      succeed("Stipendio calcolato.");
    });
    return;
  }

  if (kind === "rentbuy") {
    const input: api.RentBuyInput = {
      price_minor: moneyField("price"),
      down_payment_minor: moneyField("down"),
      mortgage_rate_pct: numField("rate"),
      mortgage_years: Math.round(numField("years")),
      purchase_costs_pct: numField("costs"),
      maintenance_pct: numField("maintenance"),
      property_growth_pct: numField("growth"),
      rent_monthly_minor: moneyField("rent"),
      rent_growth_pct: numField("rent_growth"),
      invest_return_pct: numField("invest"),
      horizon_years: Math.round(numField("horizon")),
    };
    setSubmitting(form, "Confronto…");
    void run(async () => {
      rentbuyResult = await api.analyticsRentBuy(input);
      succeed("Confronto calcolato.");
    });
    return;
  }

  if (kind === "dti") {
    const input: api.DtiInput = {
      monthly_income_minor: moneyField("income"),
      installments_minor: textField("installments")
        .split(";")
        .filter((value) => value.trim() !== "")
        .map((value) => Math.round(parseAmount(value) * 100)),
      threshold_pct: numField("threshold"),
    };
    setSubmitting(form, "Calcolo…");
    void run(async () => {
      dtiResult = await api.analyticsDti(input);
      succeed("DTI calcolato.");
    });
    return;
  }

  if (kind === "payoff") {
    const input: api.PayoffInput = {
      debts: grid("debts").map((row) => ({
        name: row[0] ?? "Debito",
        balance_minor: Math.round(parseAmount(row[1] ?? "") * 100),
        rate_pct: parseAmount(row[2] ?? "0"),
        minimum_minor: Math.round(parseAmount(row[3] ?? "") * 100),
      })),
      extra_minor: moneyField("extra"),
    };
    setSubmitting(form, "Calcolo…");
    void run(async () => {
      payoffResult = await api.analyticsPayoff(input);
      succeed("Strategie confrontate.");
    });
    return;
  }

  if (kind === "coverage") {
    const input: api.CoverageInput = {
      as_of: todayIso(),
      essential_annual_minor: moneyField("essential"),
      debts_minor: moneyField("debts"),
      policies: grid("policies").map((row) => ({
        kind: row[0] ?? "life",
        insurer: "Polizza",
        capital_minor: Math.round(parseAmount(row[1] ?? "") * 100),
        premium_minor: Math.round(parseAmount(row[2] ?? "") * 100),
        starts_on: todayIso(),
      })),
    };
    setSubmitting(form, "Calcolo…");
    void run(async () => {
      coverageResult = await api.analyticsCoverage(input);
      succeed("Copertura calcolata.");
    });
    return;
  }

  if (kind === "mifid") {
    const knowledge = Math.round(numField("knowledge"));
    const input: api.MifidInput = {
      net_worth_minor: moneyField("net_worth"),
      income_minor: moneyField("income"),
      expenses_minor: moneyField("expenses"),
      liquidity_minor: moneyField("liquidity"),
      horizon_years: Math.round(numField("horizon")),
      risk_tolerance: Math.round(numField("tolerance")),
      loss_capacity_minor: moneyField("loss"),
      objective: textField("objective"),
      equity_knowledge: knowledge,
      bonds_knowledge: knowledge,
      funds_knowledge: knowledge,
      complex_knowledge: Math.min(1, knowledge),
      instrument_name: textField("instrument") || "Strumento",
      instrument_value_minor: moneyField("value"),
      instrument_risk: Math.round(numField("risk")),
    };
    setSubmitting(form, "Verifica…");
    void run(async () => {
      mifidResult = await api.analyticsMifid(input);
      succeed("Adeguatezza verificata.");
    });
    return;
  }

  if (kind === "backtest") {
    const input: api.BacktestInput = { equity_share_bp: Math.round(numField("equity") * 100) };
    setSubmitting(form, "Backtest…");
    void run(async () => {
      backtestResult = await api.analyticsBacktest(input);
      succeed("Backtest eseguito.");
    }, false, "Backtest in corso…");
    return;
  }

  if (kind === "currency") {
    const input: api.CurrencyInputDto = {
      as_of_year: Math.round(numField("year")),
      rows: grid("rows").map((row) => ({
        name: row[0] ?? "Posizione",
        kind: "titolo",
        currency: row[1] ?? "EUR",
        native_value_minor: Math.round(parseAmount(row[2] ?? "") * 100),
        native_cost_minor: row[3] ? Math.round(parseAmount(row[3]) * 100) : null,
      })),
    };
    setSubmitting(form, "Conversione…");
    void run(async () => {
      currencyResult = await api.analyticsCurrency(input);
      succeed("Cambi calcolati.");
    });
    return;
  }

  if (kind === "debt") {
    const input: api.DebtInputDto = {
      principal_minor: moneyField("principal"),
      annual_rate: numField("rate") / 100,
      months: Math.round(numField("months")),
      start: textField("start"),
      as_of: textField("as_of"),
      extra_minor: moneyField("extra"),
      extra_mode: textField("mode"),
      new_rate: numField("new_rate") / 100,
    };
    setSubmitting(form, "Calcolo…");
    void run(async () => {
      debtResult = await api.analyticsDebt(input);
      succeed("Debito calcolato.");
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

  if (target.matches("[data-transfer-file]")) {
    const chosen = target.files?.[0];
    if (chosen) {
      void chosen.text().then((text) => {
        transferImportText = text;
        transferFileName = chosen.name;
        renderView();
      });
    }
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

  if (target.matches("[data-qr-link]")) {
    // Copia indirizzo, porta, codice e chiave di sessione nel modulo senza
    // ridisegnare la pagina. Un link non valido non riempie nulla.
    qrLinkText = target.value;
    const form = target.closest("form");
    const hint = form?.querySelector<HTMLElement>("[data-qr-hint]");
    const link = target.value.trim();
    if (link === "") {
      qrHost = "";
      qrPort = "";
      qrCode = "";
      qrKey = "";
      if (hint) hint.textContent = "";
      return;
    }
    const parsed = parsePairingLink(link);
    if (!parsed) {
      if (hint) hint.textContent = "Link QR non valido: controlla di aver copiato tutto il link.";
      return;
    }
    qrHost = parsed.host;
    qrPort = String(parsed.port);
    qrCode = parsed.code;
    qrKey = parsed.key;
    const host = form?.querySelector<HTMLInputElement>('input[name="host"]');
    const port = form?.querySelector<HTMLInputElement>('input[name="port"]');
    const code = form?.querySelector<HTMLInputElement>('input[name="code"]');
    const key = form?.querySelector<HTMLInputElement>('input[name="key"]');
    if (host) host.value = parsed.host;
    if (port) port.value = String(parsed.port);
    if (code) code.value = parsed.code;
    if (key) key.value = parsed.key;
    if (hint) {
      hint.textContent = parsed.key
        ? "Link QR letto: chiave di sessione inclusa. Inserisci la password dell'archivio del PC."
        : "Link QR letto: codice a 6 cifre. Inserisci la password dell'archivio del PC.";
    }
    return;
  }

  if (target.form?.dataset.form === "sync-pull") {
    const name = target.getAttribute("name");
    if (name === "host") qrHost = target.value;
    else if (name === "port") qrPort = target.value;
    else if (name === "code") qrCode = target.value;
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

async function finishUnlock(password: string): Promise<void> {
  await api.unlockVault(password);
  status = await api.vaultStatus();
  month = currentMonth();
  screen = "portfolio";
  message = null;
  search = "";
  accountFilter = "";
  searchResults = [];
  visible = 80;
  loading = true;
  render();
  await loadMonth();
  await loadPortfolio();
  loading = false;
  scheduleWidgetRefresh();
}

if (!api.demoMode) {
  void listen<{ percent: number; label: string }>("sync-progress", (event) => {
    if (!busy) return;
    progressBar(event.payload.label, event.payload.percent);
  }).catch(() => undefined);
}

void (async () => {
  try {
    status = await api.vaultStatus();
    await refreshBiometric();
    if (status.unlocked) {
      loading = true;
      render();
      await loadMonth();
      if ((screen as Screen) === "portfolio") await loadPortfolio();
      loading = false;
      scheduleWidgetRefresh();
    }
    render();
  } catch (cause) {
    message = { kind: "err", text: textOf(cause) };
    render();
  }
})();

/* ---------- aggiornamento automatico dei widget ---------- */

const WIDGET_AUTO_MS = 60 * 60 * 1000;
let widgetTimer: number | null = null;

/// Riallinea lo snapshot e, solo con consenso, i prezzi Yahoo. Non mostra
/// errori: i widget restano sull'ultima copia buona.
async function refreshWidgetsQuietly(): Promise<void> {
  if (!status?.unlocked) return;
  try {
    if (await api.quotesConsent()) {
      await api.quotesRefresh(todayIso());
    }
    await api.widgetSnapshot(todayIso());
  } catch {
    // Nessun dato inventato: resta l'ultimo snapshot valido.
  }
}

/// Portafoglio ogni ora mentre l'app è viva; al ritorno in primo piano la
/// pagina riallinea subito (iOS e Android sospendono i timer in background).
function scheduleWidgetRefresh(): void {
  if (widgetTimer !== null) window.clearInterval(widgetTimer);
  widgetTimer = window.setInterval(() => {
    void refreshWidgetsQuietly();
  }, WIDGET_AUTO_MS);
}

document.addEventListener("visibilitychange", () => {
  if (document.visibilityState === "visible" && status?.unlocked) {
    void refreshWidgetsQuietly();
  }
});

/* ---------- widget di sistema e prezzi di mercato ---------- */

let widgetInfo: api.WidgetSnapshot | null = null;
let widgetChoices: api.WidgetAccount[] = [];
let widgetPicked: string[] = [];
let quotesAllowed = false;
let quotesReport: api.QuoteRefresh | null = null;

async function loadWidgets(): Promise<void> {
  const [choices, picked, snapshot] = await Promise.all([
    api.widgetAccounts(),
    api.widgetSelection(),
    api.widgetSnapshot(todayIso()),
  ]);
  widgetChoices = choices;
  widgetInfo = snapshot;
  widgetPicked = picked.length > 0 ? picked : snapshot.selected;
}

async function loadQuotes(): Promise<void> {
  quotesAllowed = await api.quotesConsent();
}

function widgetPreviewRows(): string {
  if (!widgetInfo) return "";
  return widgetInfo.accounts
    .slice(0, 3)
    .map(
      (account) => `<div class="wg-row">
        <span class="wg-name">${esc(account.name)}</span>
        <span class="wg-value">${esc(account.balance_text)}</span>
      </div>`,
    )
    .join("");
}

function widgetHoldingsRows(limit: number): string {
  if (!widgetInfo) return "";
  return widgetInfo.portfolio.holdings
    .slice(0, limit)
    .map((holding) => {
      const width = Math.max(2, Math.min(100, weightOf(holding.weight) * 100));
      return `<div class="wg-holding">
        <span class="wg-name">${esc(holding.name)}</span>
        <span class="wg-value">${numText(width, 0)}%</span>
        <i style="width:${width}%"></i>
      </div>`;
    })
    .join("");
}

function widgetsScreen(): string {
  const total = widgetInfo?.liquidity_total_text ?? "—";
  const value = widgetInfo?.portfolio.value_text ?? "—";
  const gain = widgetInfo?.portfolio.gain_text ?? "";
  const pct = widgetInfo?.portfolio.gain_pct ?? "";
  const rows = widgetChoices
    .map(
      (account) => `<button class="menu-row" data-widget-act="pick" data-id="${esc(account.id)}">
        <span class="grow"><strong>${esc(account.name)}</strong><span class="meta">${esc(account.balance_text)}</span></span>
        <span class="badge ${widgetPicked.includes(account.id) ? "on" : ""}">${widgetPicked.includes(account.id) ? "Sì" : "No"}</span>
      </button>`,
    )
    .join("");
  return `
    <section class="card">
      <h1>Widget</h1>
      <p class="muted">Il widget piccolo mostra i conti che scegli. Il totale somma sempre tutti i conti, anche quelli che non vedi.</p>
      <div class="wg-grid">
        <div class="wg wg-small">
          <span class="wg-label">Liquidità</span>
          <strong class="wg-total">${esc(total)}</strong>
          ${widgetPreviewRows()}
        </div>
        <div class="wg wg-medium">
          <span class="wg-label">Portafoglio</span>
          <strong class="wg-total">${esc(value)}</strong>
          <span class="wg-gain">${esc(gain)} · ${esc(pct)}</span>
          ${widgetHoldingsRows(2)}
        </div>
        <div class="wg wg-large">
          <span class="wg-label">Portafoglio · composizione</span>
          <strong class="wg-total">${esc(value)}</strong>
          <span class="wg-gain">${esc(gain)} · ${esc(pct)}</span>
          ${widgetHoldingsRows(5)}
        </div>
      </div>
      <button class="wide" data-widget-act="sync">Aggiorna i widget ora</button>
    </section>

    <section class="card">
      <h2>Conti nel widget piccolo</h2>
      <p class="muted">Fino a quattro conti. Se non scegli, mostro i tre più capienti.</p>
      ${rows || `<p class="muted">Nessun conto di liquidità nell'archivio.</p>`}
    </section>`;
}

/* ---------- dati per Scriptable (iOS) ---------- */

let scriptableView: api.ScriptableView | null = null;

function scriptableLevelLabel(level: api.ScriptableView["level"]): string {
  switch (level) {
    case "totali":
      return "Solo totali";
    case "saldi":
      return "Conti e saldi";
    case "completo":
      return "Completo";
    default:
      return "Spento";
  }
}

function scriptableLevelRow(
  level: api.ScriptableView["level"],
  title: string,
  meta: string,
): string {
  const current = scriptableView?.level === level;
  return `<button class="menu-row" data-scriptable-act="level" data-level="${level}">
    <span class="grow"><strong>${title}</strong><span class="meta">${meta}</span></span>
    <span class="badge ${current ? "on" : ""}">${current ? "Sì" : "No"}</span>
  </button>`;
}

function scriptableAccountRows(): string {
  return (
    widgetChoices
      .map(
        (account) => `<button class="menu-row" data-widget-act="pick" data-id="${esc(account.id)}">
        <span class="grow"><strong>${esc(account.name)}</strong><span class="meta">${esc(account.balance_text)}</span></span>
        <span class="badge ${widgetPicked.includes(account.id) ? "on" : ""}">${widgetPicked.includes(account.id) ? "Sì" : "No"}</span>
      </button>`,
      )
      .join("") || `<p class="muted">Nessun conto di liquidità nell'archivio.</p>`
  );
}

function scriptableScreen(): string {
  const enabled = scriptableView?.enabled ?? false;
  const running = scriptableView?.running ?? false;
  const url = scriptableView?.url || "http://127.0.0.1:47811/scriptable/v1/snapshot";
  const token = scriptableView?.token ?? "";
  const status = enabled
    ? running
      ? `Server attivo su 127.0.0.1:${scriptableView?.port} · richieste: ${scriptableView?.requests ?? 0}${
          scriptableView?.last_request ? ` · ultima: ${new Date(scriptableView.last_request).toLocaleTimeString()}` : ""
        }`
      : "Consenso salvato, ma il server non è partito. Chiudi e riapri l'archivio."
    : "Nessun dato esposto. Il server resta spento finché non scegli un livello.";

  const connection = enabled
    ? `<section class="card">
        <h2>Collegamento</h2>
        <p class="muted">Incolla questi due valori nelle prime righe dello script. Con i pulsanti «Copia» arrivano già inseriti.</p>
        <div class="copy-row"><code class="fingerprint">${esc(url)}</code><button data-scriptable-act="copy-url">Copia</button></div>
        <div class="copy-row"><code class="fingerprint">${esc(token)}</code><button data-scriptable-act="copy-token">Copia</button></div>
        <p class="hint">${esc(status)}</p>
        <button class="wide danger" data-scriptable-act="rotate">Nuovo token</button>
      </section>
      <section class="card">
        <h2>Script da copiare</h2>
        <p class="muted">Ogni copione è completo: URL e token sono già dentro. In Scriptable crea un nuovo script e incollalo.</p>
        <button class="menu-row" data-scriptable-act="copy-script" data-file="liquidita">
          <span class="grow"><strong>Liquidità</strong><span class="meta">2×2 o 2×4: totale di tutti i conti e conti preferiti</span></span>
          <span class="chev">Copia</span>
        </button>
        <button class="menu-row" data-scriptable-act="copy-script" data-file="portafoglio">
          <span class="grow"><strong>Portafoglio</strong><span class="meta">2×4, grande o intero: valore, composizione, andamento e prezzi Yahoo</span></span>
          <span class="chev">Copia</span>
        </button>
        <button class="menu-row" data-scriptable-act="copy-script" data-file="patrimonio">
          <span class="grow"><strong>Patrimonio</strong><span class="meta">Liquidità più portafoglio in un solo numero</span></span>
          <span class="chev">Copia</span>
        </button>
        <p class="hint">Parametro del widget (facoltativo): «tema=auto» oppure chiaro, scuro, vetro; per Liquidità anche «conti=Nome 1, Nome 2». Esempio: «tema=vetro; conti=Conto corrente, Risparmio».</p>
        <p class="hint">Poi: Home > tieni premuto > + > Scriptable > scegli lo script e la dimensione.</p>
      </section>
      <section class="card">
        <h2>Conti preferiti nei widget</h2>
        <p class="muted">Fino a quattro conti, usati da Liquidità e Patrimonio. Se non scegli, mostro i tre più capienti. Il totale somma sempre tutti i conti, anche quelli non selezionati.</p>
        ${scriptableView?.level === "totali" ? `<p class="hint">Con «Solo totali» i nomi dei conti non escono dall'app. La scelta resta salvata e vale appena passi a «Conti e saldi» o «Completo».</p>` : ""}
        ${scriptableAccountRows()}
      </section>`
    : `<section class="card">
        <h2>Collegamento</h2>
        <p class="muted">${esc(status)}</p>
        <p class="hint">URL e token compaiono qui appena accendi un livello.</p>
      </section>`;

  return `
    <section class="card">
      <h1>Dati per Scriptable</h1>
      <p class="muted">Su iPhone i widget si creano con Scriptable. Cifra espone solo i numeri che scegli, in sola lettura, e solo a questo telefono.</p>
      <div>${scriptableLevelRow("off", "Spento", "Niente dati, server fermo")}</div>
      <div>${scriptableLevelRow("totali", "Solo totali", "Liquidità totale e valore del portafoglio, senza nomi")}</div>
      <div>${scriptableLevelRow("saldi", "Conti e saldi", "Totali più nome e saldo dei soli conti scelti")}</div>
      <div>${scriptableLevelRow("completo", "Completo", "Aggiunge composizione del portafoglio e serie breve")}</div>
      <p class="hint">Non escono mai movimenti, note, categorie, password o chiavi. Il server ascolta solo su 127.0.0.1: nessun altro dispositivo della rete lo raggiunge.</p>
    </section>
    ${connection}
    <section class="card">
      <h2>Prima di iniziare</h2>
      <p class="muted">Installa Scriptable dall'App Store. Il token vale come una password: non incollarlo in chat o siti. «Nuovo token» scollega subito gli script vecchi.</p>
      <p class="hint">iOS sospende le app in secondo piano: il widget mostra i dati quando Cifra è aperta, altrimenti l'ultima risposta salvata con l'ora. Il widget Portafoglio chiede i prezzi a Yahoo Finance: esce solo il ticker, mai quantità o saldi; se Yahoo non risponde usa l'ultima quotazione in cache e poi il valore dell'archivio.</p>
    </section>`;
}

/// Copia testuale con ripiego per WKWebView, dove `navigator.clipboard`
/// può mancare.
async function copyPlain(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    const area = document.createElement("textarea");
    area.value = text;
    area.setAttribute("readonly", "");
    area.style.position = "fixed";
    area.style.opacity = "0";
    document.body.appendChild(area);
    area.select();
    const done = document.execCommand("copy");
    area.remove();
    return done;
  }
}

function scriptableCode(file: string): string {
  const raw =
    file === "liquidita"
      ? liquiditaScript
      : file === "portafoglio"
        ? portafoglioScript
        : patrimonioScript;
  const url = scriptableView?.url || "http://127.0.0.1:47811/scriptable/v1/snapshot";
  return raw
    .replaceAll("__CIFRA_URL__", url)
    .replaceAll("__CIFRA_TOKEN__", scriptableView?.token ?? "");
}

app.addEventListener("click", (event) => {
  const target = (event.target as HTMLElement).closest<HTMLElement>("[data-scriptable-act]");
  if (!target || busy) return;
  const act = target.dataset.scriptableAct;

  if (act === "level") {
    const level = target.dataset.level ?? "off";
    void run(async () => {
      scriptableView = await api.scriptableSetLevel(level);
      if (scriptableView.enabled) {
        await loadWidgets();
      }
      succeed(
        scriptableView.enabled
          ? `Consenso attivo: ${scriptableLevelLabel(scriptableView.level)}.`
          : "Consenso spento: nessun dato esposto.",
      );
    }, false, "Cambio il consenso…");
    return;
  }

  if (act === "rotate") {
    void run(async () => {
      scriptableView = await api.scriptableRotateToken();
      succeed("Nuovo token: copia di nuovo gli script.");
    }, false, "Rigenero il token…");
    return;
  }

  if (act === "copy-url" || act === "copy-token" || act === "copy-script") {
    if (!scriptableView?.enabled) return;
    const text =
      act === "copy-url"
        ? scriptableView.url
        : act === "copy-token"
          ? scriptableView.token
          : scriptableCode(target.dataset.file ?? "liquidita");
    void (async () => {
      const done = await copyPlain(text);
      message = done
        ? { kind: "ok", text: act === "copy-script" ? "Script copiato: incollalo in Scriptable." : "Copiato." }
        : { kind: "err", text: "Copia non riuscita: seleziona il testo a mano." };
      renderView();
    })();
  }
});

function quotesScreen(): string {
  const lines = quotesReport
    ? `<div class="card inner">
        <p class="muted">Aggiornati ${quotesReport.updated} · errori ${quotesReport.failed} · senza ticker ${quotesReport.skipped}</p>
        ${quotesReport.messages.map((line) => `<p class="fingerprint">${esc(line)}</p>`).join("")}
      </div>`
    : "";
  return `
    <section class="card">
      <h1>Prezzi di mercato</h1>
      <p class="muted">Spento, il telefono usa solo i prezzi che inserisci tu. Acceso, scarica l'ultima chiusura da Yahoo Finance e riscrive i widget. Nessun dato dell'archivio esce dal dispositivo: va solo il simbolo del titolo.</p>
      <button class="wide ${quotesAllowed ? "danger" : ""}" data-widget-act="quotes-toggle">
        ${quotesAllowed ? "Spegni la rete" : "Accendi la rete"}
      </button>
      <button class="wide" data-widget-act="quotes-refresh" ${quotesAllowed ? "" : "disabled"}>Aggiorna i prezzi ora</button>
      <p class="hint">${quotesAllowed ? "Rete accesa per questa sessione: ogni aggiornamento è una tua azione." : "Rete spenta: nessuna richiesta parte da sola."}</p>
      ${lines}
    </section>`;
}

app.addEventListener("click", (event) => {
  const target = (event.target as HTMLElement).closest<HTMLElement>("[data-widget-act]");
  if (!target || busy) return;
  const act = target.dataset.widgetAct;

  if (act === "pick") {
    const id = target.dataset.id ?? "";
    const next = widgetPicked.includes(id)
      ? widgetPicked.filter((item) => item !== id)
      : [...widgetPicked, id].slice(0, 4);
    void run(async () => {
      widgetPicked = await api.widgetSelectionSet(next);
      widgetInfo = await api.widgetSnapshot(todayIso());
      succeed("Conti del widget aggiornati.");
    }, false, "Salvo i conti del widget…");
    return;
  }

  if (act === "sync") {
    void run(async () => {
      widgetInfo = await api.widgetSnapshot(todayIso());
      succeed("Widget aggiornati con i dati di oggi.");
    }, false, "Aggiorno i widget…");
    return;
  }

  if (act === "quotes-toggle") {
    void run(async () => {
      quotesAllowed = await api.quotesConsentSet(!quotesAllowed, todayIso());
      quotesReport = null;
      succeed(quotesAllowed ? "Rete accesa per Yahoo Finance." : "Rete spenta.");
    }, false, "Cambio il consenso di rete…");
    return;
  }

  if (act === "quotes-refresh") {
    void run(async () => {
      quotesReport = await api.quotesRefresh(todayIso());
      widgetInfo = await api.widgetSnapshot(todayIso());
      succeed(
        quotesReport.updated > 0
          ? `Aggiornati ${quotesReport.updated} prezzi.`
          : "Nessun prezzo aggiornato: restano i prezzi salvati.",
      );
    }, false, "Scarico i prezzi da Yahoo…");
  }
});
