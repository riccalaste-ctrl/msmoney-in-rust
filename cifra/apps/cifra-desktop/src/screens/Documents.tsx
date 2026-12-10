import { useEffect, useMemo, useState } from "react";
import type { FormEvent } from "react";
import type { ScreenProps } from "../App";
import type { DemoBundle } from "../bindings.specta";
import type { DocumentOverviewDto } from "../bindings.specta";
import { Card, Stat } from "../components/Card";
import { Registro } from "../components/EditorialTemplates";
import { Icon } from "../components/Icons";
import { InvoiceTable } from "../components/InvoiceTable";
import { Money } from "../components/Money";
import { createInvoice, payInvoice, runDocumentsOverview } from "../lib/backend";
import { formatDate, parseLocalizedNumber } from "../lib/format";
import { it, tr } from "../lib/i18n";
import { DOCUMENTS_GOLDEN_A, DOCUMENTS_VUOTO } from "./DocumentsFixtures";

function todayIso(): string {
  const now = new Date();
  const month = String(now.getMonth() + 1).padStart(2, "0");
  const day = String(now.getDate()).padStart(2, "0");
  return `${now.getFullYear()}-${month}-${day}`;
}

type Tab = "issued" | "received" | "quotes";
type StatusFilter = "all" | "open" | "overdue" | "paid";

function statusOf(line: { status: string }): "open" | "overdue" | "paid" {
  return line.status === "paid" ? "paid" : line.status === "overdue" ? "overdue" : "open";
}

/**
 * Registro dei documenti (ATT-2, v1 minimo, template T2 `Registro`).
 *
 * Motore: `documents_overview` in Rust, sezione 15.2 di `docs/DOMAIN.md`.
 * In v1 il registro copre solo i documenti emessi sul dominio attuale
 * (fatture aperte/pagate, incasso intero): ricevute e preventivi sono
 * schede vuote con `missing`; annullate e pagamenti parziali restano
 * fuori ambito (decisioni E2/E3/E4/E5, da confermare).
 *
 * Nessun calcolo finanziario in TypeScript: i totali, le finestre e le
 * righe arrivano dal motore. I filtri sono solo presentazione. La
 * selezione conta le righe: le somme restano del motore (nessuna somma
 * client-side, regola della casa §2.4).
 */
export function DocumentsView({
  data,
  bundle,
  privacy,
  busy = false,
  ready = true,
  error = null,
  asOf,
  onRetry,
  onBundle,
  onRefresh,
}: {
  data: DocumentOverviewDto | null;
  bundle: DemoBundle | null;
  privacy: boolean;
  busy?: boolean;
  ready?: boolean;
  error?: string | null;
  asOf: string;
  onRetry?: () => void;
  onBundle?: (bundle: DemoBundle) => void;
  onRefresh?: () => void;
}) {
  const [tab, setTab] = useState<Tab>("issued");
  const [statusFilter, setStatusFilter] = useState<StatusFilter>("all");
  const [query, setQuery] = useState("");
  const [activityOnly, setActivityOnly] = useState(false);
  const [selected, setSelected] = useState<ReadonlySet<string>>(new Set());

  const [customer, setCustomer] = useState("");
  const [number, setNumber] = useState("");
  const [description, setDescription] = useState("");
  const [issuedOn, setIssuedOn] = useState(asOf);
  const [dueOn, setDueOn] = useState(asOf);
  const [amount, setAmount] = useState("");
  const [categoryId, setCategoryId] = useState("");
  const [accountId, setAccountId] = useState("");
  const [formError, setFormError] = useState<string | null>(null);
  const [formBusy, setFormBusy] = useState(false);

  const incomeCategories = bundle?.categories.filter((category) => category.kind === "income") ?? [];
  const assetAccounts = bundle?.accounts.filter((account) => account.kind === "asset") ?? [];

  // La shell parte dal demo statico e passa al bundle live quando
  // `/api/bundle` risponde: gli ID del demo non esistono nell'archivio, e
  // la categoria e il conto predefiniti vanno ripresi dal bundle corrente
  // quando quello precedente non ne fa più parte (stesso difetto latente
  // della vecchia Fatturazione, che non ri-sincronizzava mai la scelta).
  useEffect(() => {
    const first = incomeCategories[0];
    if (
      first &&
      !incomeCategories.some((category) => category.id === categoryId)
    ) {
      setCategoryId(first.id);
    }
  }, [incomeCategories, categoryId]);
  useEffect(() => {
    const first = assetAccounts[0];
    if (
      first &&
      !assetAccounts.some((account) => account.id === accountId)
    ) {
      setAccountId(first.id);
    }
  }, [assetAccounts, accountId]);

  const lines = data?.lines ?? [];
  const filtered = useMemo(() => {
    const needle = query.trim().toLowerCase();
    return lines.filter((line) => {
      if (statusFilter !== "all" && statusOf(line) !== statusFilter) return false;
      if (activityOnly && !line.activity) return false;
      if (needle !== "" && !`${line.customer} ${line.number} ${line.description}`.toLowerCase().includes(needle)) return false;
      return true;
    });
  }, [lines, statusFilter, activityOnly, query]);

  const filtersActive = statusFilter !== "all" || query.trim() !== "" || activityOnly;
  const clearFilters = () => {
    setStatusFilter("all");
    setQuery("");
    setActivityOnly(false);
  };

  const toggleSelect = (id: string) => {
    setSelected((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };

  const fail = (cause: unknown) => {
    setFormError(cause instanceof Error ? cause.message : tr("Operazione non riuscita."));
  };

  async function submit(event: FormEvent) {
    event.preventDefault();
    const parsed = parseLocalizedNumber(amount);
    const minor = parsed === null ? 0 : Math.round(parsed * 100);
    if (minor <= 0) {
      setFormError(tr("Inserisci un importo valido."));
      return;
    }
    if (!categoryId) {
      setFormError(tr("Seleziona una categoria di entrata."));
      return;
    }
    setFormBusy(true);
    setFormError(null);
    try {
      const updated = await createInvoice({
        customer,
        number,
        description,
        issued_on: issuedOn,
        due_on: dueOn,
        amount_minor: minor,
        category_id: categoryId,
      });
      onBundle?.(updated);
      onRefresh?.();
      setCustomer("");
      setNumber("");
      setDescription("");
      setAmount("");
      setDueOn(issuedOn);
    } catch (cause) {
      fail(cause);
    } finally {
      setFormBusy(false);
    }
  }

  async function pay(id: string) {
    if (!accountId) return;
    setFormBusy(true);
    setFormError(null);
    try {
      const updated = await payInvoice({ id, account_id: accountId, date: asOf });
      onBundle?.(updated);
      onRefresh?.();
    } catch (cause) {
      fail(cause);
    } finally {
      setFormBusy(false);
    }
  }

  const totals = data?.totals;
  const month = data?.month;
  const empty = data?.empty ?? true;

  return (
    <div
      data-documents-ready={ready ? "1" : undefined}
      data-documents-busy={busy ? "1" : undefined}
      data-documents-as-of={asOf}
      data-documents-empty={empty ? "1" : "0"}
      data-documents-total-issued-minor={totals ? String(totals.issued.minor) : ""}
      data-documents-total-paid-minor={totals ? String(totals.paid.minor) : ""}
      data-documents-total-outstanding-minor={totals ? String(totals.outstanding.minor) : ""}
      data-documents-total-overdue-minor={totals ? String(totals.overdue.minor) : ""}
      data-documents-total-due30-minor={totals ? String(totals.due_30.minor) : ""}
      data-documents-total-beyond-minor={totals ? String(totals.beyond_30.minor) : ""}
      data-documents-selected-count={String(selected.size)}
    >
      <Registro
        embedded
        title={it.documents.title}
        question={it.documents.question}
        period={formatDate(asOf)}
        filters={
          <div className="flex flex-wrap items-center gap-2" data-documents-tab={tab}>
            <div className="flex gap-1.5" role="group" aria-label={it.documents.title}>
              {(["issued", "received", "quotes"] as const).map((value) => (
                <button
                  key={value}
                  type="button"
                  className={`chip ${tab === value ? "chip-active" : ""}`}
                  onClick={() => setTab(value)}
                  aria-pressed={tab === value}
                >
                  {value === "issued"
                    ? it.documents.tabIssued
                    : value === "received"
                      ? it.documents.tabReceived
                      : it.documents.tabQuotes}
                </button>
              ))}
            </div>
            {tab === "issued" && (
              <>
                <label className="flex items-center gap-1.5 text-[12px] text-muted">
                  {it.documents.filterStatus}
                  <select
                    className="field h-8 text-[12px]"
                    value={statusFilter}
                    onChange={(event) => setStatusFilter(event.target.value as StatusFilter)}
                    data-documents-filter-status={statusFilter}
                    aria-label={it.documents.filterStatus}
                  >
                    <option value="all">{it.documents.filterAll}</option>
                    <option value="open">{it.documents.filterOpen}</option>
                    <option value="overdue">{it.documents.filterOverdue}</option>
                    <option value="paid">{it.documents.filterPaid}</option>
                  </select>
                </label>
                <input
                  className="field h-8 min-w-[180px] flex-1 text-[12px]"
                  placeholder={it.documents.filterCounterpartyPlaceholder}
                  value={query}
                  onChange={(event) => setQuery(event.target.value)}
                  data-documents-filter-query={query}
                  aria-label={it.documents.filterCounterparty}
                />
                <label className="flex items-center gap-1.5 text-[12px] text-muted">
                  <input
                    type="checkbox"
                    checked={activityOnly}
                    onChange={(event) => setActivityOnly(event.target.checked)}
                    data-documents-filter-activity={activityOnly ? "1" : "0"}
                  />
                  {it.documents.filterActivityOnly}
                </label>
                {filtersActive && (
                  <button type="button" className="btn btn-ghost h-8 text-[12px]" onClick={clearFilters}>
                    {it.documents.clearFilters}
                  </button>
                )}
              </>
            )}
          </div>
        }
        grid={
          <div>
            {error && (
              <p className="mb-3 text-[12px] text-neg" role="alert" data-documents-error={error}>
                {tr("Registro dei documenti non disponibile: {message}", { message: error })}{" "}
                {onRetry && (
                  <button type="button" className="btn btn-ghost h-7 px-2 text-[11px]" onClick={onRetry} data-documents-retry="1">
                    {it.documents.retry}
                  </button>
                )}
              </p>
            )}
            {busy && !data && (
              <p className="py-8 text-center text-[13px] text-muted" data-documents-loading="1">
                {it.documents.loading}
              </p>
            )}
            {tab === "issued" && data && (
              <>
                <div className="mb-4 grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-6">
                  <Stat
                    label={it.documents.issued}
                    value={<Money value={totals?.issued ?? { minor: 0, currency: "EUR", text: "" }} privacy={privacy} />}
                  />
                  <Stat
                    label={it.documents.paid}
                    value={<Money value={totals?.paid ?? { minor: 0, currency: "EUR", text: "" }} privacy={privacy} />}
                    tone="pos"
                  />
                  <Stat
                    label={it.documents.outstanding}
                    value={<Money value={totals?.outstanding ?? { minor: 0, currency: "EUR", text: "" }} privacy={privacy} />}
                  />
                  <Stat
                    label={it.documents.overdue}
                    value={<Money value={totals?.overdue ?? { minor: 0, currency: "EUR", text: "" }} privacy={privacy} />}
                    tone={totals && totals.overdue.minor > 0 ? "neg" : undefined}
                    note={tr("{n} scadute", { n: totals?.count_overdue ?? 0 })}
                  />
                  <Stat
                    label={it.documents.due30}
                    value={<Money value={totals?.due_30 ?? { minor: 0, currency: "EUR", text: "" }} privacy={privacy} />}
                  />
                  <Stat
                    label={it.documents.beyond30}
                    value={<Money value={totals?.beyond_30 ?? { minor: 0, currency: "EUR", text: "" }} privacy={privacy} />}
                  />
                </div>
                {lines.length === 0 ? (
                  <p className="py-8 text-center text-[13px] text-muted" data-documents-empty-note="1">
                    {it.documents.noDocumentsAtAll}
                  </p>
                ) : filtered.length === 0 ? (
                  <p className="py-8 text-center text-[13px] text-muted" data-documents-empty-note="1">
                    {it.documents.noDocuments}
                  </p>
                ) : (
                  <InvoiceTable
                    invoices={filtered}
                    privacy={privacy}
                    onPay={pay}
                    disabled={formBusy || !accountId}
                    showAmounts
                    showActivity
                    selected={selected}
                    onToggleSelect={toggleSelect}
                    rowAttributes={(line) => ({
                      "data-documents-line": line.number,
                      "data-documents-line-number": line.number,
                      "data-documents-line-counterparty": line.customer,
                      "data-documents-line-issued-on": line.issued_on,
                      "data-documents-line-due-on": line.due_on,
                      "data-documents-line-minor": String(line.amount.minor),
                      "data-documents-line-paid-minor": String(line.paid_amount?.minor ?? 0),
                      "data-documents-line-residual-minor": String(line.residual?.minor ?? line.amount.minor),
                      "data-documents-line-status": statusOf(line),
                      "data-documents-line-days-overdue": String(line.days_overdue),
                      "data-documents-line-activity": line.activity ? "1" : "0",
                    })}
                  />
                )}
                {month && (
                  <section className="mt-6" aria-label={it.documents.month}>
                    <h2 className="mb-2 text-[13px] font-560">{it.documents.month}</h2>
                    <div className="grid grid-cols-2 gap-3 sm:grid-cols-3">
                      <Stat
                        label={it.documents.monthIssued}
                        value={<Money value={month.issued} privacy={privacy} />}
                      />
                      <Stat
                        label={it.documents.monthCollected}
                        value={<Money value={month.collected} privacy={privacy} />}
                      />
                      <p className="text-[11px] leading-relaxed text-muted" data-documents-month-note="1">
                        {it.documents.monthNote}
                      </p>
                    </div>
                    <div
                      data-documents-month-issued-minor={String(month.issued.minor)}
                      data-documents-month-collected-minor={String(month.collected.minor)}
                    />
                  </section>
                )}
              </>
            )}
            {tab === "received" && (
              <p className="py-8 text-center text-[13px] text-muted" data-documents-missing="received">
                {it.documents.missing}: {it.documents.receivedNote}
              </p>
            )}
            {tab === "quotes" && (
              <p className="py-8 text-center text-[13px] text-muted" data-documents-missing="quotes">
                {it.documents.missing}: {it.documents.quotesNote}
              </p>
            )}
            <section className="mt-6" aria-label={it.documents.rule}>
              <h2 className="mb-2 text-[13px] font-560">{it.documents.rule}</h2>
              <p className="text-[12px] leading-relaxed text-muted" data-documents-rule="1">
                {tr(
                  "Emesso, incassato e residuo sono calcolati dal motore in euro; lo scaduto è il residuo con scadenza prima della data di riferimento, l'in scadenza 30 giorni include la data di riferimento.",
                )}
              </p>
              <p className="mt-2 flex items-start gap-2 text-[12px] leading-relaxed text-ink-2" data-documents-banner="1">
                <Icon name="alert" size={14} />
                <span>{it.documents.banner}</span>
              </p>
            </section>
          </div>
        }
        status={
          <div className="flex flex-wrap items-baseline gap-x-4 gap-y-1">
            <span data-documents-selected={selected.size}>
              {selected.size === 0
                ? it.documents.selectedNone
                : tr("{n} documenti selezionati", { n: selected.size })}
            </span>
            {totals && (
              <span className="text-muted">
                {it.documents.totals}: {it.documents.issued} {totals.issued.text} · {it.documents.paid}{" "}
                {totals.paid.text} · {it.documents.outstanding} {totals.outstanding.text}
              </span>
            )}
          </div>
        }
      />
      {bundle && (
        <Card className="mt-4" title={it.billing.newInvoice} hint={it.billing.title}>
          <form onSubmit={submit} className="grid grid-cols-2 gap-3 sm:grid-cols-4">
            <label className="flex flex-col gap-1 text-[12px] text-muted">
              {it.billing.customer}
              <input className="field" value={customer} onChange={(event) => setCustomer(event.target.value)} required />
            </label>
            <label className="flex flex-col gap-1 text-[12px] text-muted">
              {it.billing.number}
              <input
                className="field"
                value={number}
                onChange={(event) => setNumber(event.target.value)}
                placeholder={it.billing.numberHint}
              />
            </label>
            <label className="flex flex-col gap-1 text-[12px] text-muted">
              {it.billing.description}
              <input className="field" value={description} onChange={(event) => setDescription(event.target.value)} />
            </label>
            <label className="flex flex-col gap-1 text-[12px] text-muted">
              {it.billing.amount}
              <input
                className="field"
                value={amount}
                onChange={(event) => setAmount(event.target.value)}
                inputMode="decimal"
                required
              />
            </label>
            <label className="flex flex-col gap-1 text-[12px] text-muted">
              {it.billing.issuedOn}
              <input type="date" className="field" value={issuedOn} onChange={(event) => setIssuedOn(event.target.value)} required />
            </label>
            <label className="flex flex-col gap-1 text-[12px] text-muted">
              {it.billing.dueOn}
              <input type="date" className="field" value={dueOn} onChange={(event) => setDueOn(event.target.value)} required />
            </label>
            <label className="flex flex-col gap-1 text-[12px] text-muted">
              {it.billing.category}
              <select className="field" value={categoryId} onChange={(event) => setCategoryId(event.target.value)}>
                {incomeCategories.map((category) => (
                  <option key={category.id} value={category.id}>
                    {category.name}
                  </option>
                ))}
              </select>
            </label>
            <label className="flex flex-col gap-1 text-[12px] text-muted">
              {it.billing.collectAccount}
              <select className="field" value={accountId} onChange={(event) => setAccountId(event.target.value)}>
                {assetAccounts.map((account) => (
                  <option key={account.id} value={account.id}>
                    {account.name}
                  </option>
                ))}
              </select>
            </label>
            <div className="col-span-2 flex items-center gap-3 sm:col-span-4">
              <button type="submit" className="btn btn-primary h-9" disabled={formBusy || incomeCategories.length === 0}>
                {it.billing.create}
              </button>
              {formError && (
                <p className="text-[12px] text-neg" role="alert">
                  {formError}
                </p>
              )}
            </div>
          </form>
        </Card>
      )}
    </div>
  );
}

/** Pagina live: l'overview arriva dal motore via API/Tauri, `as_of` è il giorno corrente. */
export function Documents({ bundle, privacy, onBundle }: ScreenProps) {
  const asOf = todayIso();
  const [data, setData] = useState<DocumentOverviewDto | null>(null);
  const [busy, setBusy] = useState(true);
  const [ready, setReady] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    runDocumentsOverview({ as_of: asOf })
      .then((report) => {
        if (cancelled) return;
        setData(report);
        setError(null);
        setReady(true);
      })
      .catch((cause: unknown) => {
        if (cancelled) return;
        setError(cause instanceof Error ? cause.message : tr("Operazione non riuscita."));
        setReady(false);
      })
      .finally(() => {
        if (!cancelled) setBusy(false);
      });
    return () => {
      cancelled = true;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [attempt]);

  return (
    <DocumentsView
      data={data}
      bundle={bundle}
      privacy={privacy}
      busy={busy}
      ready={ready}
      error={error}
      asOf={asOf}
      onRetry={() => setAttempt((value) => value + 1)}
      onBundle={onBundle}
      onRefresh={() => setAttempt((value) => value + 1)}
    />
  );
}

/** Anteprima su fixture verificata (storie Ladle, test e2e): nessun caricamento. */
export function DocumentsPreview({
  data,
  privacy = false,
}: {
  data: DocumentOverviewDto;
  privacy?: boolean;
}) {
  return <DocumentsView data={data} bundle={null} privacy={privacy} ready asOf={data.as_of} />;
}

export { DOCUMENTS_GOLDEN_A, DOCUMENTS_VUOTO };
